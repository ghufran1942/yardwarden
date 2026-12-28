#!/usr/bin/env bash
# Checks of the repository. Usage: bash ci/check.sh <files|t0|t1>
#   files  each file has a check, no conflict markers, settings files parse,
#          shell scripts pass shellcheck and shfmt
#   t0     files, then the Rust crates of $DEVTEAM_CHANGED, the crates that
#          depend on them and the archtest. Without $DEVTEAM_CHANGED: all crates.
#   t1     files, the test programs, then all crates, with a build
# A new file type needs a line in check_files() and, for code, a check below.
set -euo pipefail

# Images for the tools that the machine does not have.
shellcheck_image=koalaman/shellcheck@sha256:61862eba1fcf09a484ebcc6feea46f1782532571a34ed51fedf90dd25f925a8d
shfmt_image=mvdan/shfmt@sha256:307d265ffd25ce832899ae17c93ed5062fc3375c514bba8f52cbf52792735c4d

fail() {
  echo "FAIL: $*"
  rc=1
}

# tool <command> <image> <argument>...
tool() {
  local name=$1 image=$2
  shift 2
  if command -v "$name" >/dev/null 2>&1; then
    "$name" "$@"
  elif command -v docker >/dev/null 2>&1; then
    docker run --rm --network none -v "$PWD:/mnt:ro" -w /mnt "$image" "$@"
  else
    echo "$name is not installed and there is no docker" >&2
    return 1
  fi
}

parse_data() { # <path>...: JSON, TOML and property lists
  python3 -I -c '
import json, plistlib, sys, tomllib

bad = 0
for path in sys.argv[1:]:
    try:
        with open(path, "rb") as f:
            if path.endswith(".json"):
                json.load(f)
            elif path.endswith(".plist"):
                plistlib.load(f)
            else:
                tomllib.load(f)
    except Exception as e:
        print(f"FAIL: {path} does not parse: {e}")
        bad = 1
sys.exit(bad)
' "$@"
}

check_files() {
  local f
  local shell=() data=() yaml=()
  rc=0
  git ls-files >/dev/null
  while IFS= read -r -d "" f; do
    [ -e "$f" ] || [ -L "$f" ] || continue
    case "$f" in
    LICENSE | *.md | .gitignore | .gitattributes | .DS_Store | */.DS_Store | .devteam/protected) ;;
    .devteam/config) bash -n "$f" || fail "$f has a syntax error" ;;
    web/* | worker/*) fail "no check covers $f; add one to ci/check.sh" ;;
    *.sh) shell+=("$f") ;;
    *.json | *.toml | *.plist | Cargo.lock) data+=("$f") ;;
    *.yml | *.yaml) yaml+=("$f") ;;
    crates/*.rs | services/*.rs | tools/*.rs | tests/*.rs)
      [ -f Cargo.toml ] || fail "no check covers $f without a Cargo.toml"
      ;;
    # Verified by ci/tools.sh and by the archtest (ST-15, ST-47).
    ci/tools.lock | crates/store/migrations/*.sql | crates/store/migrations/*.sha256 | tests/fixtures/*) ;;
    .dockerignore | deploy/Dockerfile | deploy/*.conf) ;;
    docs/* | .claude/*) ;;
    *) fail "no check covers $f; add one to ci/check.sh" ;;
    esac
  done < <(git ls-files -z --cached --others --exclude-standard)

  if git grep --untracked -InE '^(<{7}|>{7}|[|]{7})( |$)'; then
    fail "merge conflict markers"
  elif [ "$?" -ne 1 ]; then
    fail "conflict marker search"
  fi
  if [ "${#data[@]}" -gt 0 ]; then
    parse_data "${data[@]}" || rc=1
  fi
  if [ "${#yaml[@]}" -gt 0 ]; then
    ruby -ryaml -e 'ARGV.each { |p| YAML.parse_stream(File.read(p), filename: p) }' "${yaml[@]}" ||
      fail "YAML does not parse"
  fi
  if [ "${#shell[@]}" -gt 0 ]; then
    for f in "${shell[@]}"; do
      bash -n "$f" || fail "$f has a syntax error"
    done
    tool shellcheck "$shellcheck_image" "${shell[@]}" || fail "shellcheck"
    tool shfmt "$shfmt_image" -d -i 2 "${shell[@]}" || fail "shfmt"
  fi
  [ "$rc" -eq 0 ] || exit 1
  echo "files: PASS"
}

# Prints "<test|doc> <package>" lines for the crates to check.
# $1 is t0 or t1. A changed path outside every crate selects all crates, except
# documents and the files of web/ and worker/.
select_crates() {
  local metadata
  metadata=$(cargo metadata --format-version 1 --no-deps --locked)
  printf '%s' "$metadata" | python3 -I -c '
import json, os, sys

meta = json.load(sys.stdin)
root = meta["workspace_root"]
packages = {p["name"]: p for p in meta["packages"]}
dirs = {
    name: os.path.relpath(os.path.dirname(p["manifest_path"]), root) + "/"
    for name, p in packages.items()
}
changed = os.environ.get("DEVTEAM_CHANGED")
everything = sys.argv[1] == "t1" or changed is None
selected = set()
for path in (changed or "").splitlines():
    owners = [n for n, d in dirs.items() if d != "./" and path.startswith(d)]
    if owners:
        selected.add(max(owners, key=lambda n: len(dirs[n])))
    elif path.startswith("docs/api/"):
        everything = True
    elif not (path.endswith(".md") or path.startswith(("docs/", ".claude/", ".github/", "web/", "worker/"))):
        everything = True
if everything:
    selected = set(packages)
else:
    grew = True
    while grew:
        users = {
            n for n, p in packages.items()
            if any(d["name"] in selected for d in p["dependencies"])
        }
        grew = not users <= selected
        selected |= users
    selected |= {"yw-archtest"} & set(packages)
for name in sorted(selected):
    print("test", name)
    if any("lib" in t["kind"] for t in packages[name]["targets"]):
        print("doc", name)
' "$1"
}

check_rust() { # <t0|t1>
  [ -f Cargo.toml ] || return 0
  local selection kind name tools_env
  local tests=() docs=()
  # The paths of the test programs (G-17). CI does not apply BUILD_ENV.
  if [ -f ci/tools.sh ]; then
    tools_env=$(bash ci/tools.sh --env)
    eval "$tools_env"
  fi
  cargo fmt --all --check
  selection=$(select_crates "$1")
  while read -r kind name; do
    case "$kind" in
    test) tests+=(-p "$name") ;;
    doc) docs+=(-p "$name") ;;
    esac
  done <<<"$selection"
  [ "${#tests[@]}" -gt 0 ] || return 0
  cargo clippy --locked --all-targets "${tests[@]}" -- -D warnings
  # Tests with #[ignore] (t3_) do not run here.
  cargo nextest run --locked --no-tests=pass "${tests[@]}"
  if [ "${#docs[@]}" -gt 0 ]; then
    cargo test --doc --locked "${docs[@]}"
  fi
  if [ "$1" = t1 ]; then
    cargo build --workspace --locked
  fi
}

cd "$(dirname "$0")/.."
case "${1:-}" in
files) check_files ;;
t0)
  check_files
  check_rust t0
  ;;
t1)
  check_files
  if [ -f ci/tools.sh ]; then
    bash ci/tools.sh --verify
  fi
  check_rust t1
  ;;
*)
  echo "usage: bash ci/check.sh <files|t0|t1>" >&2
  exit 2
  ;;
esac
