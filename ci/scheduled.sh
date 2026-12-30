#!/usr/bin/env bash
# The scheduled checks (T3). The job t3 of .github/workflows/ci.yml runs it.
#   speed     the tests named t3_ (G-27, G-28), with their output
#   export    each worker/tests/t3_*.py, with the extra "train" (G-35)
#   mutation  the full mutation run (G-30): bash ci/mutants.sh --all
# A part with no test yet says so and passes. A part that fails does not stop
# the next one. The logs are in target/t3/.
# Not here, because it needs a device or a cluster: tests/system/run.sh (G-29)
# and the tests of each device (G-31).
# Usage: bash ci/scheduled.sh
set -euo pipefail

cd "$(dirname "$0")/.."
out=target/t3
# The test binaries of tests/system that need the cluster (G-29, R-389).
cluster='t3_(scale|failure|faults|cluster)'

# The functions return at the first error themselves: part() calls them where
# "set -e" has no effect.
speed() {
  local tools_env files
  local select=()
  # nextest refuses a filter for a test binary that is not there.
  files=$(git ls-files tests/system/tests) || return 1
  if grep -qE "/$cluster\.rs$" <<<"$files"; then
    select=(-E "not binary(/^$cluster\$/)")
  fi
  tools_env=$(bash ci/tools.sh --env) || return 1
  eval "$tools_env"
  # One test at a time, and an optimized build: the tests measure times.
  cargo nextest run --locked --workspace --release --profile t3 \
    --run-ignored only --test-threads=1 --no-tests=pass \
    --success-output final ${select[@]+"${select[@]}"}
}

export_tests() {
  local files file failed=0
  # Also in subfolders, which the pattern without "**" leaves out.
  files=$(git ls-files --cached --others --exclude-standard -- \
    ':(glob)worker/tests/**/t3_*.py') || return 1
  if [ -z "$files" ]; then
    echo "scheduled: export: no tests yet"
    return 0
  fi
  uv sync --project worker --frozen --extra train || return 1
  # pytest collects a file that is named, but not one of this prefix by itself.
  while IFS= read -r file; do
    (cd worker && uv run --no-sync pytest "${file#worker/}") </dev/null || failed=1
  done <<<"$files"
  return "$failed"
}

mutation() {
  bash ci/mutants.sh --all
}

# part <name> <function>
part() {
  echo "scheduled: $1"
  if "$2" 2>&1 | tee "$out/$1.log"; then
    echo "PASS: scheduled: $1"
  else
    echo "FAIL: scheduled: $1"
    rc=1
  fi
}

if [ "$#" -ne 0 ]; then
  echo "usage: bash ci/scheduled.sh" >&2
  exit 2
fi
rm -rf "$out"
mkdir -p "$out"
rc=0
part speed speed
part export export_tests
part mutation mutation
[ "$rc" -eq 0 ] || exit 1
echo "scheduled: PASS"
