#!/usr/bin/env bash
# Line coverage (G-23): 90% in each pure crate, 75% in all other code of each
# language. A language with no test says so and passes. t2.yml runs it.
# Usage: bash ci/coverage.sh
set -euo pipefail

cd "$(dirname "$0")/.."
root=$PWD
rc=0

# The crates C, R and F of architecture.md.
pure='crates/types/ crates/rules/ crates/families/'

rust_coverage() {
  local sources tests
  sources=$(git ls-files --cached --others --exclude-standard -- \
    'crates/*.rs' 'services/*.rs' 'tools/*.rs' 'tests/*.rs') || return 1
  # Each form of a test attribute: #[test], #[tokio::test(...)], #[rstest].
  tests=$(tr '\n' '\0' <<<"$sources" |
    xargs -0 grep -lE '#\[([a-z_]+::)*(test|rstest|test_case)[](]|proptest!' || true)
  if [ -z "$tests" ]; then
    echo "coverage: rust: no tests yet"
    return 0
  fi
  if ! rustup component list --installed | grep -q '^llvm-tools'; then
    echo "FAIL: the component llvm-tools is absent; run: rustup component add llvm-tools"
    return 1
  fi
  local tools_env report=$root/target/coverage/rust.json
  tools_env=$(bash ci/tools.sh --env)
  eval "$tools_env"
  mkdir -p "$(dirname "$report")"
  cargo llvm-cov nextest --workspace --locked --no-tests=pass \
    --json --summary-only --output-path "$report" || return 1
  python3 -I -c '
import json, os, sys

report, root, pure = sys.argv[1], sys.argv[2], sys.argv[3].split()
units = {name: [0, 0, 90] for name in pure}
units["all other code"] = [0, 0, 75]
with open(report, "rb") as f:
    files = json.load(f)["data"][0]["files"]
if not files:
    sys.exit("FAIL: coverage: rust: the report has no file")
for item in files:
    path = os.path.relpath(os.path.realpath(item["filename"]), os.path.realpath(root))
    unit = units[next((name for name in pure if path.startswith(name)), "all other code")]
    unit[0] += item["summary"]["lines"]["covered"]
    unit[1] += item["summary"]["lines"]["count"]
low = 0
for name, (covered, count, least) in units.items():
    if count == 0:
        print(f"coverage: rust: {name}: no code yet")
        continue
    ok = covered * 100 >= least * count
    low |= not ok
    state = "PASS" if ok else "FAIL"
    print(f"{state}: coverage: rust: {name}: {100 * covered / count:.1f}% of {count} lines, least {least}%")
sys.exit(low)
' "$report" "$root" "$pure"
}

web_coverage() {
  local tests
  tests=$(git ls-files --cached --others --exclude-standard -- \
    'web/src/*.test.ts' 'web/src/*.test.tsx') || return 1
  if [ -z "$tests" ]; then
    echo "coverage: web: no tests yet"
    return 0
  fi
  if ! cmp -s web/package-lock.json web/node_modules/.yw-lock; then
    npm ci --prefix web --prefer-offline --no-audit --no-fund || return 1
    cp web/package-lock.json web/node_modules/.yw-lock
  fi
  (cd web && npm exec --no -- vitest run --coverage --coverage.thresholds.lines=75)
}

worker_coverage() {
  # The file names that pytest collects, also in subfolders and not yet added.
  local tests
  tests=$(git ls-files --cached --others --exclude-standard -- \
    ':(glob)worker/tests/**/test_*.py' ':(glob)worker/tests/**/*_test.py') || return 1
  if [ -z "$tests" ]; then
    echo "coverage: worker: no tests yet"
    return 0
  fi
  uv sync --project worker --frozen || return 1
  # The data file goes below target/, which git ignores.
  mkdir -p target/coverage
  # All of src/, also a file that no test imports. coverage else leaves out a
  # folder that has no __init__.py.
  printf '[report]\ninclude_namespace_packages = true\n' >target/coverage/worker.ini
  (cd worker && COVERAGE_FILE="$root/target/coverage/worker" uv run --no-sync pytest \
    --cov=src --cov-config="$root/target/coverage/worker.ini" --cov-report=term \
    --cov-fail-under=75)
}

rust_coverage || rc=1
web_coverage || rc=1
worker_coverage || rc=1
[ "$rc" -eq 0 ] || exit 1
echo "coverage: PASS"
