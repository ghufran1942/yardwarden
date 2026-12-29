# Guardrails: my-feature

Tools: cargo, rustfmt, clippy, cargo-nextest, cargo-deny, cargo-llvm-cov, cargo-mutants, `tools/archtest` (Rust, `cargo metadata` and source scan), npm, tsc, eslint, prettier, Vitest, Playwright, Stryker, uv, ruff, mypy, pytest, mutmut, pip-audit, sccache, shellcheck, shfmt, actionlint, gitleaks.

`ci/check.sh` runs T0 and T1. T0 maps `$DEVTEAM_CHANGED` to crates, `web/` and `worker/`, adds the crates that depend on them, and always runs the archtest. A change of a root manifest, a lock file or `ci/` runs the full set.

"Required test" is an archtest over `tools/archtest/required-tests.toml`: when the named source file has code, the named test file must exist and must not be empty. The test itself is written in the chain that writes the source. A source in the list is a file that comes with its test: the first step of a service and W02 write an empty function in each module (D-42), so a module is not a correct source.

## Table

| ID | Invariant | Tier | Mechanism | Exists |
| --- | --- | --- | --- | --- |
| G-01 | No file is without a check; no conflict marker; settings files parse (CLAUDE.md) | T0 | `ci/check.sh files`. Archtest `check_files` (chain `check-scripts`) runs it in a small repository with fake programs: it refuses a file with no check, a file that does not parse, and a failure of shellcheck, shfmt, actionlint or the self-test of the release gate. Limit: no test finds a deleted call of the Rust checks in `ci/check.sh`; a review does | no |
| G-02 | ST-01, ST-02, ST-03, ST-04, ST-05, ST-06, ST-07, ST-08, ST-24, ST-25, ST-31, ST-58 for Rust | T0 | rustfmt; clippy with the workspace lint table and `clippy.toml`; archtest `lints` compares the copies of both, refuses a third `clippy.toml` or `.clippy.toml`, and finds each path of ST-17 in `crates/store/clippy.toml` | no |
| G-03 | ST-17 bound parameters | T0 | clippy `disallowed_macros`, `disallowed_methods`, `disallowed_types` in `crates/store/clippy.toml`; archtest `lints` finds each path of ST-17 there. Limit: clippy does not find text that another crate leaks and gives to the store | no |
| G-04 | ST-09, ST-10, ST-31, ST-43, ST-62 for Python | T0 | ruff, with `torch.load` and `PIL.ImageMath` in `banned-api` (`TID251`); mypy `--strict` | no |
| G-05 | ST-11, ST-12, ST-13, ST-31, ST-53, ST-54 for TypeScript | T0 | tsc for the pages and for `web/src/sw/`; eslint, which also refuses a `fetch` call in `web/src/sw/`; prettier | no |
| G-06 | ST-14 shell rules, ST-60 workflow files | T0 | shellcheck; shfmt; actionlint from `ci/tools.lock`, in `ci/check.sh files` | no |
| G-07 | ST-18, ST-20, ST-52 dependency directions (R-651) | T0 | archtest `deps` | no |
| G-08 | ST-21, ST-22, ST-41 pure modules | T0 | archtest `pure`; archtest `deps` finds no feature `std` of `jiff` in the resolved features | no |
| G-09 | ST-19, ST-38, ST-61 names, time types and SHA-1 | T0 | archtest `names` | no |
| G-10 | ST-29 secret types | T0 | archtest `secrets` | no |
| G-11 | ST-15, ST-46, ST-47, ST-56 repository files (R-652, R-653) | T0 | archtest `repo` | no |
| G-12 | ST-50, ST-51 outbound modules and sleeps | T0 | archtest `edges`, with the HTTP, mail and WebSocket client crates of ST-50 | no |
| G-13 | ST-16, ST-30, ST-32, ST-33, ST-34, ST-43, ST-49, ST-54, ST-57 have their tests; ST-51: each test runs in one tier | T0 | archtest `required-tests`. ST-30: twelve files `log_marker.rs`; the source is the other test file of the same step (G-B17). ST-33: the source is `docs/api/<group>.json`. ST-54: a line for each page. The test compares the list with the folders (chain `check-gaps`, Z48): a line must exist for each store module, each service (log marker), each `docs/api/*.json` and each page test in `web/src/pages/`. Limit: an absent line is found only when its file exists, and one removed line of ST-43 is not found. ST-51: archtest `tiers` (chain `check-gaps`) refuses an ignored Rust test whose function name does not start with `t3_`, because no tier runs it, and a `t3_` test with no `#[ignore]`, which would run at T0 | no |
| G-14 | One step, one commit, inside its Files, `STEP_MAX` changed lines at most (CLAUDE.md, D17) | T0 | `step.sh verify` of the devteam plugin applies `STEP_MAX` when a step is built. Review corrections go into the commit of their step, and no check measures it again, so a step can become larger. No step is planned above the limit | yes |
| G-15 | Tests of the changed units pass | T0 | `ci/check.sh t0` with cargo-nextest, Vitest, pytest | no |
| G-16 | All tests of the three languages, the pipeline test and all builds pass | T1 | `ci/check.sh t1` | no |
| G-17 | Test programs have fixed versions and SHA-256 values | T1 | `ci/tools.sh` and `ci/tools.lock` for FFmpeg, go2rtc, ONNX Runtime, Mosquitto, actionlint. `YW_TOOLS` in `BUILD_ENV` and `ci/tools.sh --env` in `ci/check.sh` give the paths. Each CI job that runs T0 or T1 runs `bash ci/tools.sh` first, with a cache keyed on the hash of `ci/tools.lock`. CI uses Node 22.16.0. All jobs name the runner image `ubuntu-24.04`; the integrator raises it in its own commit, after `actionlint` in `ci/tools.lock` knows the new label. The present correction of the workflows changes only `runs-on`. A later commit of the integrator changes the actions to `checkout` v7, `setup-node` v7, `cache` v6 and `upload-artifact` v7 (G-E17). No step does this, because the hook refuses `.github/workflows/` to a tester and an implementer | no |
| G-18 | Lock files and generated files do not count as changed lines | T0 | `.gitattributes` with `-diff` for lock files, `docs/api/*.json` and, from W02 on, `web/src/api/gen/*.ts`. The Proof of each step that writes a file of `web/src/api/gen/` compares it with the text generated from `docs/api/`. Limit: a review does not see the content of these files in a diff | no |
| G-19 | ST-42, ST-44, ST-45 dependencies and licences (R-650, R-656, R-657) | T2 | Archtest `audit` (chain `check-scripts`) tests the licence rules of `ci/audit.sh` with fake programs and no network. cargo-deny with `deny.toml`. Refused: `aes`, `aes-gcm`, `bcrypt`, `boring`, `boring-sys`, `k256`, `libsodium-sys`, `libsodium-sys-stable`, `mbedtls`, `md5`, `native-tls`, `openssl`, `openssl-sys`, `orion`, `ring`, `rsa`, `rust-crypto`, `sha-1`, `sha1_smol`, `sodiumoxide`. Permitted only below named crates (`wrappers`): `sha1` below `yw-stream`, `axum`, `tungstenite`, `sqlx-mysql`; `md-5` below `sqlx-postgres`; `blake2` below `argon2`; `p256` below `age`, `hpke`. Limit: the audit refuses the listed names only; another cryptography crate, for example `hmac`, passes. `ci/audit.sh` reads the JSON report of license-checker-rseidelsohn and checks each term (ST-44); npm audit; `ci/audit.sh` reads the licence file of each wheel in `worker/uv.lock`, with the extra `train`, and has the 16 permitted names and the one permitted advisory; pip-audit on the exported lock file | no |
| G-20 | No secret in the history | T2 | gitleaks | yes |
| G-21 | Each step commit passes T0 (CLAUDE.md) | T2 | job `steps` in `ci.yml` | yes |
| G-22 | ST-16 on PostgreSQL (R-151) | T2 | store tests with a PostgreSQL service container, whose address is in `YW_DB_URL`. Each test has its own schema (D-59). The job fails when the tests write no row to PostgreSQL | no |
| G-23 | Line coverage: 90% in each of `crates/types`, `crates/rules` and `crates/families`; 75% in all other code of each language | T2 | Archtest `limits` (chain `check-scripts`) tests the limits of the Rust part at the limit and just below it. `ci/coverage.sh` with cargo-llvm-cov; Vitest coverage; pytest-cov. The pure files in services, `web/src/logic/` and the worker count in the 75%; G-24 also tests each changed pure file. The CI job adds the component `llvm-tools`; `ci/coverage.sh` stops and prints `rustup component add llvm-tools` when it is absent | no |
| G-24 | Tests find changed code: 70% of the mutants in changed files are found | T2 | Archtest `limits` tests the limit of the Rust part, as for G-23. `ci/mutants.sh`: cargo-mutants `--in-diff`; Stryker, with its output in `web/dist/`; mutmut, with its output in `worker/mutants/`, which git ignores. Rust: only the tests of the changed crate count (ST-65). Web: `"vitest": { "related": false }` in `web/stryker.config.json` (chain `check-gaps`), so a change of types only passes with no mutant, and code with no test fails with 0%. Limit: mutmut does not mutate a function with a decorator other than `@staticmethod` or `@classmethod` (ST-64) | no |
| G-25 | The Compose stack starts, the pipeline works with containers, and other devices need a certificate (R-580, R-621, R-591, R-598) | T2 | job `stack` runs `tests/stack/run.sh`, `deploy/tests/devices.sh --run` and `deploy/tests/cluster.sh --run`, each when it exists | no |
| G-26 | The pages work in a browser (R-525) | T2 | Playwright with `web/playwright.config.ts`, when it exists, which starts its own server from the built pages (G-D4), in the job `stack`, which is the only job that installs Chromium | no |
| G-27 | Speed: R-411, R-453, R-632, R-633, R-634 | T3 | nextest profile `t3`; results kept as artifacts | no |
| G-28 | Restart and switch times: R-389, R-582 | T3 | nextest profile `t3`, device list for R-389 | no |
| G-29 | Scale, failure, health, disk, load, cluster: R-625 to R-630 | T3 | `tests/system/run.sh` by schedule on a self-hosted runner, if there is one; else by hand with a record. The repository is public (D14), so no job for pull requests runs on that runner | no |
| G-30 | Full mutation run | T3 | cargo-mutants, Stryker, mutmut on all files | no |
| G-31 | Accuracy on each device: R-114, R-636 | T3 | conformance suite with the device tag; record in `docs/devices.json` | no |
| G-32 | Private builds and release gate: R-654, R-655, R-636 | T2 | `release.yml`: tags `build-*` and `v*`; it runs T1 and calls `t2.yml`, which `ci.yml` calls too (D-57). `ci/release-check.sh` is the gate of a `v*` tag: name check, with exactly one line for each field of the record (Z49), and device records. With `--workflow` it refuses a step of `release.yml` or `t2.yml` that sends an image to a registry or keeps an artifact (D-56). Limit: this is a text search for the known commands and actions of G-C11; the main protection is `contents: read`, no secret and a fixed list of actions, which it also checks. `ci/check.sh files` runs its `--self-test` at T0 and T1; archtest `check_files` fails when this call is deleted. The self-test step in `release.yml` has no test, because T1 in the same job runs the self-test again | no |
| G-33 | Agents do not edit `REVIEW.md`, `docs/reference/`, `.devteam/config` or CI files (CLAUDE.md) | T0 | `guard-files.sh` of the devteam plugin; G-14 for `ci/` and `tools/archtest/`. `docs/release/name-check.md` (R-655) is in `.devteam/protected` and in `LAND_HOLD` (G-C10). Limit: a shell command can still write the file, and no check proves who signed it | yes |
| G-34 | `CLAUDE.md` names the commands and conventions | T0 | archtest `repo` finds no `TODO` in `CLAUDE.md` | no |
| G-35 | An exported model gives the output of the trained model: R-562 | T3 | `ci/scheduled.sh` installs the extra `train` and runs each `worker/tests/**/t3_*.py`; pytest does not collect these files in T0 and T1 | no |
| G-36 | Many chains build in the budget of T0 and T1 | T0 | `RUSTC_WRAPPER=sccache` and `CARGO_INCREMENTAL=0` in `BUILD_ENV` of `.devteam/config` | no |

## Rules with review enforcement

ST-23, ST-26, ST-27, ST-28, ST-35, ST-36, ST-37, ST-39, ST-40, ST-48, ST-55, ST-59, ST-63, ST-64, ST-65. The reviewer reads `standards.md`.

## CLAUDE.md invariants with no machine check

| Invariant | Where it is checked |
| --- | --- |
| Fix the code, not the check | `REVIEW.md` row "Test file changed" |
| Know why code exists before removing it | `REVIEW.md` row "Chesterton's Fence" |
| Keep observable behaviour | `REVIEW.md` row "Hyrum's Law"; ST-33 and ST-57 for the API and the messages |
| No abstraction with one caller | ST-26 |
| Formulas and constants cite digest items | `REVIEW.md` row "A formula, constant" |
