#!/usr/bin/env bash
# Audit of the dependencies (G-19; R-656, R-657). The CI job t2 runs it.
# Usage: bash ci/audit.sh [licences|advisories]    without an argument: both
#   licences    Rust (deny.toml, also bans and sources), npm and the worker.
#               The worker part reads the metadata file of each wheel of
#               worker/uv.lock and installs nothing.
#   advisories  known vulnerabilities of the three lock files
# Needs cargo-deny, npm, uv, python3 (3.11 or later) and a network connection.
set -euo pipefail

cd "$(dirname "$0")/.."

# The callers test the result: "set -e" is off below "||".
export_worker() { # <argument of uv export>...
  uv export --quiet --frozen --project worker --no-hashes --no-emit-project "$@" |
    sed -E 's/ *;.*//; /^ *#/d'
}

# policy <npm|worker>: fails for a licence that is not permitted (ST-44).
policy() {
  python3 -I -c '
import json, re, sys, tomllib, urllib.request
from concurrent.futures import ThreadPoolExecutor
from email.parser import Parser

# SPDX identifiers that AGPL-3.0 permits.
NPM = {"0BSD", "Apache-2.0", "BlueOak-1.0.0", "BSD-2-Clause", "BSD-3-Clause",
       "CC-BY-3.0", "CC-BY-4.0", "CC0-1.0", "ISC", "MIT", "MIT-0", "MPL-2.0",
       "Python-2.0"}
WORKER = {"0BSD", "AGPL-3.0-only", "AGPL-3.0-or-later", "Apache-2.0",
          "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause",
          "BSL-1.0", "CC0-1.0", "CNRI-Python", "ISC", "MIT", "MIT-CMU",
          "MPL-2.0", "PSF-2.0", "Zlib"}
# Other spellings in the metadata of the wheels.
WORKER |= {"AGPL-3.0", "Apache", "Apache 2.0", "Apache 2.0 License",
           "Apache License 2.0", "BSD", "FreeBSD", "ISC License",
           "MIT License", "PSFL"}
WORKER |= {"OSI Approved :: " + name for name in (
    "Apache Software License", "BSD License", "ISC License (ISCL)",
    "GNU Affero General Public License v3 or later (AGPLv3+)", "MIT License",
    "Mozilla Public License 2.0 (MPL 2.0)",
    "Python Software Foundation License")}
# No licence field in the wheel; the repository has Apache-2.0 (G-B10).
DECLARED = {"faster-coco-eval": "Apache-2.0", "torch-hungarian": "Apache-2.0"}
# Proprietary (cuda-toolkit states no licence). Permitted by name, only in the
# extra "train" (R-657, D13).
NAMED = set("""cuda-toolkit nvidia-cublas nvidia-cuda-cccl nvidia-cuda-cupti
nvidia-cuda-nvrtc nvidia-cuda-runtime nvidia-cudnn-cu13 nvidia-cufft
nvidia-cufile nvidia-cusolver nvidia-cusparse nvidia-cusparselt-cu13
nvidia-nccl-cu13 nvidia-nvjitlink nvidia-nvshmem-cu13 nvidia-nvtx""".split())

def permitted(value, allowed):
    parts = re.split(r" +(?:AND|OR) +", value.replace("(", "").replace(")", ""))
    return value in allowed or all(part in allowed for part in parts)

def npm():
    report = json.load(sys.stdin)
    found = {name: str(info.get("licenses")) for name, info in report.items()}
    bad = [f"{name}: {value}" for name, value in found.items()
           if not permitted(value, NPM)]
    return len(report), bad

def stated(url):
    with urllib.request.urlopen(url + ".metadata", timeout=60) as reply:
        meta = Parser().parsestr(reply.read().decode())
    if meta["License-Expression"]:
        return [meta["License-Expression"]]
    field = (meta["License"] or "").strip()
    values = [field] if field and "\n" not in field else []
    return values + [c.removeprefix("License :: ")
                     for c in meta.get_all("Classifier", [])
                     if c.startswith("License :: ")]

def worker():
    with open("worker/uv.lock", "rb") as f:
        packages = tomllib.load(f)["package"]
    bad, wheels = [], []
    for package in packages:
        name, source = package["name"], package["source"]
        if "editable" in source:
            continue
        if source.get("registry") != "https://pypi.org/simple":
            bad.append(f"{name}: not from PyPI")
        elif not package.get("wheels"):
            bad.append(f"{name}: no wheel, so no metadata file")
        elif name not in NAMED:
            wheels += [(name, wheel["url"]) for wheel in package["wheels"]]
    with ThreadPoolExecutor(16) as pool:
        for (name, url), values in zip(wheels, pool.map(stated, [u for _, u in wheels])):
            values = values or [v for v in [DECLARED.get(name)] if v]
            if not values or not all(permitted(v, WORKER) for v in values):
                wheel = url.rsplit("/", 1)[1]
                bad.append(f"{name}: {values or str()} in {wheel}")
    return len(wheels), bad

kind = sys.argv[1]
count, bad = npm() if kind == "npm" else worker()
for line in sorted(set(bad)):
    print(f"FAIL: {kind} licence: {line}")
print(f"{kind} licences: {count} checked, {len(set(bad))} refused")
sys.exit(1 if bad or not count else 0)
' "$1"
}

# A name of the list in policy() must not come without the extra "train".
train_only() {
  local listed found file install rc=0
  # The shell form (--extra train) and the exec form ("--extra", "train").
  install='--all-extras|--extra([[:space:]=,"\-]|'\'')+train|\[train\]'
  # The extra in a list, as in ".[dev,train]".
  install+='|[^[:space:]]\[([^]]*,)?[[:space:]]*train[[:space:]]*(,[^]]*)?\]'
  listed=$(export_worker --all-groups --all-extras --no-extra train) || return 1
  found=$(grep -E '^(nvidia-(cu|nccl|nvjitlink|nvshmem|nvtx)|cuda-toolkit)' <<<"$listed" || true)
  if [ -n "$found" ]; then
    echo "FAIL: permitted only in the extra train: $found"
    rc=1
  fi
  # G-C13: no image file installs the extra. deploy/worker/install.sh may.
  git ls-files -z --cached --others --exclude-standard -- deploy >"$work/deploy" || return 1
  while IFS= read -r -d "" file; do
    case "${file##*/}" in
    *[Dd]ockerfile* | *[Cc]ontainerfile*) ;;
    # Compose and bake files. A compose file can have any name.
    *.yml | *.yaml | *.hcl | *compose*.json | *bake*.json) ;;
    *) [ "$file" = deploy/images.sh ] || continue ;;
    esac
    [ -f "$file" ] || continue
    # All lines are one text, so that a split over lines does not hide one.
    found=$(grep -vE '^[[:space:]]*#' "$file" | tr '\n' ' ' | grep -oE -e "$install" || true)
    if [ -n "$found" ]; then
      echo "FAIL: $file must not install the extra train: $found"
      rc=1
    fi
  done <"$work/deploy"
  return "$rc"
}

licences() {
  local rc=0
  cargo deny --locked check licenses bans sources || rc=1
  # license-checker reads the installed packages (ST-46).
  if ! cmp -s web/package-lock.json web/node_modules/.yw-lock; then
    npm ci --prefix web --prefer-offline --no-audit --no-fund || return 1
    cp web/package-lock.json web/node_modules/.yw-lock
  fi
  # Its --onlyAllow accepts a part of a text, so policy() reads the report.
  (cd web && npm exec --no -- license-checker-rseidelsohn --json --excludePrivatePackages) |
    policy npm || rc=1
  policy worker || rc=1
  train_only || rc=1
  return "$rc"
}

advisories() {
  local rc=0
  cargo deny --locked check advisories || rc=1
  npm audit --prefix web --audit-level=high || rc=1
  # All packages of the lock, without markers: also those of other platforms.
  export_worker --all-extras --all-groups >"$work/requirements.txt" || return 1
  uv sync --quiet --project worker --frozen || return 1
  # ST-45: one Pillow advisory, until a fixed release exists (G-B16, ST-62).
  uv run --project worker --no-sync pip-audit --strict --disable-pip --no-deps \
    --ignore-vuln GHSA-rr9w-vmjp-9cg9 -r "$work/requirements.txt" || rc=1
  return "$rc"
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

rc=0
case "${1:-}" in
licences) licences || rc=1 ;;
advisories) advisories || rc=1 ;;
"")
  licences || rc=1
  advisories || rc=1
  ;;
*)
  echo "usage: bash ci/audit.sh [licences|advisories]" >&2
  exit 2
  ;;
esac
if [ "$rc" -ne 0 ]; then
  echo "audit: FAIL"
  exit 1
fi
echo "audit: PASS"
