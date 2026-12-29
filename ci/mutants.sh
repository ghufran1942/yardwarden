#!/usr/bin/env bash
# Mutation testing (G-24): the tests find 70% of the mutants in the changes
# against origin/dev. A language with no change or no test says so and passes.
# Usage: bash ci/mutants.sh          the changes against origin/dev (t2.yml)
#        bash ci/mutants.sh --all    all files (G-30)
set -euo pipefail

cd "$(dirname "$0")/.."
base=origin/dev
least=70
all=0
case "${1:-}" in
"") ;;
--all) all=1 ;;
*)
  echo "usage: bash ci/mutants.sh [--all]" >&2
  exit 2
  ;;
esac

# An untracked file is in no diff and in no list of tracked files.
new=$(git ls-files --others --exclude-standard -- '*.rs' web/src worker/src worker/tests)
if [ -n "$new" ]; then
  echo "FAIL: mutants: add these files to git first:"
  echo "$new"
  exit 1
fi

if [ "$all" -eq 0 ]; then
  git rev-parse --verify --quiet "$base^{commit}" >/dev/null || {
    echo "FAIL: $base does not exist"
    exit 1
  }
  status=0
  git diff --quiet --merge-base "$base" || status=$?
  case "$status" in
  0)
    echo "mutants: no changed file against $base; PASS"
    exit 0
    ;;
  1) ;;
  *)
    echo "FAIL: mutants: git cannot compare with $base"
    exit 1
    ;;
  esac
fi

# changed <path>...: the files to mutate that are there. A renamed file is a new
# file. Do not use ':(exclude)' here: with it, "git ls-files" of git 2.50.1
# (Apple) prints no file.
changed() {
  if [ "$all" -eq 1 ]; then
    git -c core.quotePath=false ls-files -- "$@"
  else
    git -c core.quotePath=false diff --no-renames --name-only --diff-filter=d \
      --merge-base "$base" -- "$@"
  fi
}

# score <language> <found> <total>
score() {
  if [ "$3" -eq 0 ]; then
    echo "mutants: $1: no mutant in these files"
  elif [ "$(($2 * 100))" -ge "$((least * $3))" ]; then
    echo "PASS: mutants: $1: the tests find $2 of $3, least $least%"
  else
    echo "FAIL: mutants: $1: the tests find $2 of $3, least $least%"
    return 1
  fi
}

rust_mutants() {
  local listed
  listed=$(changed '*.rs') || return 1
  if [ -z "$listed" ]; then
    echo "mutants: rust: no changed source file"
    return 0
  fi
  local tools_env out=target/mutants status=0 counts
  local select=(--workspace)
  tools_env=$(bash ci/tools.sh --env)
  eval "$tools_env"
  rm -rf "$out"
  mkdir -p "$out"
  if [ "$all" -eq 0 ]; then
    git -c core.quotePath=false diff --no-renames --no-ext-diff --src-prefix=a/ \
      --dst-prefix=b/ --merge-base "$base" -- '*.rs' >"$out/changes.diff" || return 1
    select=(--in-diff "$out/changes.diff")
  fi
  # The copy of the tree has .git, because the archtest asks git for the files.
  # 2 and 3 say that a mutant was missed or ran too long; the score decides.
  # --no-tests=pass: else nextest fails in a crate that has no test, and
  # cargo-mutants counts that as a mutant that the tests found.
  cargo mutants "${select[@]}" --test-tool nextest --cargo-arg=--locked \
    --cargo-test-arg=--no-tests=pass --copy-vcs=true --output "$out" || status=$?
  case "$status" in
  0 | 2 | 3) ;;
  *)
    echo "FAIL: mutants: rust: cargo mutants stopped with status $status"
    return 1
    ;;
  esac
  # There is no result file when the changes have no mutant.
  if [ ! -f "$out/mutants.out/outcomes.json" ]; then
    [ "$status" -eq 0 ] || return 1
    score rust 0 0
    return
  fi
  counts=$(python3 -I -c '
import json, sys

with open(sys.argv[1], "rb") as f:
    r = json.load(f)
found = r["caught"] + r["timeout"]
print(found, found + r["missed"])
' "$out/mutants.out/outcomes.json") || return 1
  # shellcheck disable=SC2086 # Two numbers.
  score rust $counts
}

# web/stryker.config.json has the limit of 70%.
web_mutants() {
  local listed files tests
  listed=$(changed 'web/src/*.ts' 'web/src/*.tsx') || return 1
  # --mutate takes glob patterns, split at each comma. A pattern that matches no
  # file gives a warning only, so "?" stands for each special character.
  files=$(printf '%s\n' "$listed" | sed -E '/^$/d; /\.test\.tsx?$/d; /\.d\.ts$/d; s|^web/||' |
    sed 's/[][(){}*?!+@|,:\^$]/?/g' | paste -sd, -)
  if [ -z "$files" ]; then
    echo "mutants: web: no changed source file"
    return 0
  fi
  tests=$(git ls-files 'web/src/*.test.ts' 'web/src/*.test.tsx') || return 1
  if [ -z "$tests" ]; then
    echo "mutants: web: no tests yet"
    return 0
  fi
  if ! cmp -s web/package-lock.json web/node_modules/.yw-lock; then
    npm ci --prefix web --prefer-offline --no-audit --no-fund || return 1
    cp web/package-lock.json web/node_modules/.yw-lock
  fi
  local select=()
  [ "$all" -eq 1 ] || select=(--mutate "$files")
  (cd web && npm exec --no -- stryker run ${select[@]+"${select[@]}"})
}

worker_mutants() {
  local listed tests modules results counts
  listed=$(changed 'worker/src/*.py') || return 1
  # src/yw_worker/a.py is the module yw_worker.a.
  modules=$(printf '%s\n' "$listed" |
    sed -e '/^$/d' -e 's|^worker/src/||' -e 's|\.py$||' -e 's|/__init__$||' -e 's|/|.|g')
  if [ -z "$modules" ]; then
    echo "mutants: worker: no changed source file"
    return 0
  fi
  # The file names that pytest collects, also in subfolders.
  tests=$(git ls-files -- ':(glob)worker/tests/**/test_*.py' ':(glob)worker/tests/**/*_test.py') ||
    return 1
  if [ -z "$tests" ]; then
    echo "mutants: worker: no tests yet"
    return 0
  fi
  uv sync --project worker --frozen || return 1
  rm -rf worker/mutants
  # mutmut runs a copy of the tests in worker/mutants/. A test reads Cargo.toml
  # two folders up, which is worker/ there. The copy goes after the run.
  cp Cargo.toml worker/Cargo.toml
  results=$(
    cd worker
    trap 'rm -f Cargo.toml' EXIT
    if uv run --no-sync mutmut run >&2; then
      uv run --no-sync mutmut results --all true
    else
      # mutmut also stops with an error when there is no mutant at all. The
      # tests must pass also then.
      uv run --no-sync pytest >&2 && python3 -I -c '
import json, pathlib, sys

metas = [json.loads(p.read_text()) for p in pathlib.Path("mutants").rglob("*.meta")]
sys.exit(not metas or any(m["exit_code_by_key"] for m in metas))'
    fi
  ) || {
    echo "FAIL: mutants: worker: mutmut stopped with an error"
    return 1
  }
  # A result line is "<module>.x<name>__mutmut_<n>: <state>".
  counts=$(MODULES=$modules python3 -I -c '
import os, sys

modules = set(os.environ["MODULES"].split())
found = total = 0
for line in sys.stdin:
    name, sep, state = line.strip().partition(": ")
    if not sep or name.rsplit(".", 1)[0] not in modules or state == "skipped":
        continue
    if state in ("not checked", "check was interrupted by user"):
        sys.exit(f"FAIL: mutants: worker: {name} is {state}")
    total += 1
    found += state in ("killed", "timeout", "caught by type check")
print(found, total)
' <<<"$results") || return 1
  # shellcheck disable=SC2086 # Two numbers.
  score worker $counts || {
    grep -vE ': (killed|timeout|skipped)$' <<<"$results"
    return 1
  }
}

rc=0
rust_mutants || rc=1
web_mutants || rc=1
worker_mutants || rc=1
[ "$rc" -eq 0 ] || exit 1
echo "mutants: PASS"
