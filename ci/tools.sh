#!/usr/bin/env bash
# The programs that the tests need, at the versions of ci/tools.lock (G-17).
# Usage: bash ci/tools.sh            download or build what is missing, then verify
#        bash ci/tools.sh --verify   compare the files with the lock; no network
#        bash ci/tools.sh --env      print the variables that select the programs
# Directory: $YW_TOOLS, else .devteam/cache/tools of the main checkout, so that
# all worktrees use one copy. It has bin/ and lib/.
set -euo pipefail

cd "$(dirname "$0")/.."
lock=ci/tools.lock

case "$(uname -s)-$(uname -m)" in
Darwin-arm64) platform=darwin-arm64 ext=dylib ;;
Linux-x86_64) platform=linux-x86_64 ext=so ;;
Linux-aarch64 | Linux-arm64) platform=linux-aarch64 ext=so ;;
*)
  echo "FAIL: ci/tools.lock has no programs for $(uname -s) $(uname -m)" >&2
  exit 1
  ;;
esac

if [ -n "${YW_TOOLS:-}" ]; then
  dir=$YW_TOOLS
elif common=$(git rev-parse --git-common-dir 2>/dev/null); then
  dir=$(cd "$common/.." && pwd)/.devteam/cache/tools
else
  dir=$PWD/.devteam/cache/tools
fi

sha() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1"
  else
    shasum -a 256 "$1"
  fi | cut -d ' ' -f 1
}

target() { # <name>
  case "$1" in
  onnxruntime) echo "$dir/lib/libonnxruntime.$ext" ;;
  *) echo "$dir/bin/$1" ;;
  esac
}

# The lines of the lock for this machine.
rows() {
  awk -v p="$platform" '!/^#/ && NF && ($2 == p || $2 == "source")' "$lock"
}

# Says why a program is not correct; prints nothing when it is.
problem() { # <name> <platform> <download sha> <file sha>
  local file want=$4 built
  file=$(target "$1")
  if [ ! -f "$file" ]; then
    echo "$file is not there"
    return
  fi
  if [ "$2" = source ]; then
    # The stamp holds the SHA-256 of the source and of the built file.
    built=$(cat "$dir/stamp/$1" 2>/dev/null || true)
    if [ "${built% *}" != "$3" ]; then
      echo "$file was not built from the source in $lock"
      return
    fi
    want=${built#* }
  fi
  if [ "$(sha "$file")" != "$want" ]; then
    echo "$file does not have the SHA-256 $want"
  elif [ ! -x "$file" ]; then
    echo "$file is not executable"
  fi
}

build_mosquitto() { # <source archive> <work directory>
  tar -xzf "$1" -C "$2" --strip-components=1
  # Without TLS, websockets and cJSON it needs a C compiler and make only.
  if ! make -C "$2/src" WITH_TLS=no WITH_TLS_PSK=no WITH_CJSON=no \
    WITH_WEBSOCKETS=no WITH_DOCS=no >"$2/build.log" 2>&1; then
    tail -n 20 "$2/build.log" >&2
    return 1
  fi
}

install_one() { # <name> <platform> <url> <download sha> <member>
  local name=$1 url=$3 want=$4 member=$5 file new
  file=$(target "$name")
  rm -rf "$work/one"
  mkdir -p "$work/one" "$(dirname "$file")" "$dir/stamp"
  new=$work/one/download
  echo "tools: get $name from $url"
  curl -fsSL --retry 3 -o "$new" "$url"
  if [ "$(sha "$new")" != "$want" ]; then
    echo "FAIL: $url does not have the SHA-256 $want" >&2
    return 1
  fi
  if [ "$2" = source ]; then
    build_mosquitto "$new" "$work/one"
    new=$work/one/src/mosquitto
    echo "$want $(sha "$new")" >"$dir/stamp/$name"
  elif [ "$member" != - ]; then
    case "$url" in
    *.zip) unzip -p "$new" "$member" >"$work/one/file" ;;
    *) tar -xzOf "$new" "$member" >"$work/one/file" ;;
    esac
    new=$work/one/file
  fi
  chmod 755 "$new"
  # A rename, so that a test in another worktree never sees a partial file.
  mv -f "$new" "$file"
}

fetch() {
  local name plat version url download member file
  mkdir -p "$dir"
  work=$(mktemp -d "$dir/.work.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  while read -r name plat version url download member file; do
    [ -z "$(problem "$name" "$plat" "$download" "$file")" ] && continue
    install_one "$name" "$plat" "$url" "$download" "$member"
  done < <(rows)
}

verify() {
  local name plat version url download member file why rc=0 count=0
  while read -r name plat version url download member file; do
    count=$((count + 1))
    why=$(problem "$name" "$plat" "$download" "$file")
    if [ -n "$why" ]; then
      echo "FAIL: $name $version: $why"
      rc=1
    fi
  done < <(rows)
  if [ "$count" -eq 0 ]; then
    echo "FAIL: $lock has no line for $platform"
    rc=1
  fi
  if [ "$rc" -ne 0 ]; then
    echo "tools: run 'bash ci/tools.sh' with a network connection" >&2
    return 1
  fi
  echo "tools: PASS ($count programs in $dir)"
}

case "${1:-}" in
"")
  fetch
  verify
  ;;
--verify) verify ;;
--env)
  printf 'export YW_TOOLS=%q\n' "$dir"
  # shellcheck disable=SC2016 # $PATH expands where the line is evaluated.
  printf 'export PATH=%q:"$PATH"\n' "$dir/bin"
  printf 'export ORT_DYLIB_PATH=%q\n' "$(target onnxruntime)"
  ;;
*)
  echo "usage: bash ci/tools.sh [--verify|--env]" >&2
  exit 2
  ;;
esac
