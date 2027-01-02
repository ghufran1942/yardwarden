# Standards: my-feature

## Selection

| Area | Standard | Source |
| --- | --- | --- |
| Product rules | S1 rules for the core, adapters, security, licence, tests | digest S1-X01, S1-X07, S1-X21, S1-X22, S1-I32, S1-X39 to S1-X46, S1-X50 |
| Rust (services, adapters, tools) | Rust API Guidelines; Rust Style Guide; Clippy `pedantic` subset | registry, language Rust; decision D2 |
| Python (training worker) | PEP 8; PEP 257; PEP 484 | registry, language Python; decision D2 |
| TypeScript (web pages) | TypeScript `strict`; typescript-eslint `strict-type-checked` | registry, language TypeScript; decision D2 |
| Shell (checks, installers) | Google Shell Style Guide | registry, language Shell |
| SQL (SQLite and PostgreSQL) | Forward-only migrations; one SQL text for both dialects | registry, language SQL; decision A4 |
| Security | OWASP ASVS level 2; CWE Top 25 | registry, domain security-sensitive services |
| Web Push | RFC 8188; RFC 8291; RFC 8292 | `decisions.md` G-B4; D-24 of `architecture.md` |
| HTTP API | OpenAPI contract; RFC 9110; RFC 9457 | registry, domain web APIs; decision A7 |
| Recording and event pipeline | Idempotent, restartable stages; validated schema at boundaries; no silent row loss | registry, domain data pipelines |
| Model and geometry code | Stated tolerances; fixed seeds; units in names or types | registry, domain numerical |
| Style | Default style rules | registry, default style |

Domain: home video platform with network services, personal video data and machine-learning inference. No safety integrity level applies.

## Rules

| ID | Rule | From | Enforcement |
| --- | --- | --- | --- |
| ST-01 | Rust code is formatted with `rustfmt` defaults, edition 2024. | Rust Style Guide | lint: rustfmt `--check` |
| ST-02 | Rust code has no Clippy warning. | Clippy `pedantic` subset | lint: clippy `all` and `pedantic` with `-D warnings`; allow-list `module_name_repetitions`, `must_use_candidate`, `missing_errors_doc` |
| ST-03 | Rust code outside tests has no `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!` and no unchecked index or slice. In a test file, only a `#[test]` function calls `unwrap`, `expect` or `panic!`; a helper function returns `Result` or `Option`. | Errors as values; `decisions.md` G-E14 | lint: clippy `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `indexing_slicing` |
| ST-04 | Rust code ignores no `Result` and no `Future`. | Errors as values | lint: rustc `unused_must_use`, clippy `let_underscore_must_use`, `let_underscore_future` |
| ST-05 | `unsafe` occurs only in `crates/adapters/` and `crates/framebus/`. | A41; CWE-119 | lint: rustc `unsafe_code = "forbid"` in every other crate |
| ST-06 | Each `unsafe` block has a `SAFETY:` comment. | Rust API Guidelines C-FAILURE | lint: clippy `undocumented_unsafe_blocks` |
| ST-07 | Integer casts that can lose data use `try_from` or a named rounding function. | CWE-190 | lint: clippy `cast_possible_truncation`, `cast_sign_loss`, `cast_possible_wrap`, `cast_precision_loss` |
| ST-08 | Each public Rust item has a doc comment. | Rust API Guidelines C-EXAMPLE | lint: rustc `missing_docs` |
| ST-09 | Python code is formatted and linted. | PEP 8; PEP 257 | lint: ruff `format --check`; ruff rules `E,F,W,I,N,D,B,UP,S,ANN,BLE,TRY` |
| ST-10 | Python code has full type annotations. | PEP 484 | lint: `mypy --strict` |
| ST-11 | TypeScript compiles in strict mode with no `any`. | TypeScript `strict` | lint: `tsc --noEmit` with `strict`, `noUncheckedIndexedAccess`; eslint `@typescript-eslint/no-explicit-any` |
| ST-12 | TypeScript has no lint warning and no floating promise. | typescript-eslint `strict-type-checked` | lint: eslint `strict-type-checked`, `--max-warnings 0`; `@typescript-eslint/no-floating-promises` |
| ST-13 | TypeScript is formatted. | Prettier defaults | lint: `prettier --check` |
| ST-14 | Shell scripts start with `set -euo pipefail` and have no warning. | Google Shell Style Guide | lint: shellcheck; shfmt `-d -i 2` |
| ST-15 | Migrations are forward-only. A landed migration file never changes. | registry SQL | archtest: the SHA-256 of each file in `crates/store/migrations/` equals the content of its `.sha256` file |
| ST-16 | Each SQL statement runs on SQLite and PostgreSQL. A migration or a query names no schema. Exception: the statements of `crates/store/tests/common/mod.rs` that make and drop the PostgreSQL schema of a test. | A4; `decisions.md` G-D3 | archtest: the store test suite runs against both databases at T2, and against SQLite at T0 and T1 |
| ST-17 | SQL uses bound parameters only, also in the tests of the store. The test helper gives the schema name as a bound parameter to `set_config`. | CWE-89; ASVS V1; `decisions.md` G-D3 | lint: clippy with `crates/store/clippy.toml`: `disallowed_macros` for `format!`; `disallowed_methods` for `sqlx::raw_sql`, `sqlx::AssertSqlSafe`, `sqlx::QueryBuilder::{new,push,with_arguments,separated,push_values}`, `sqlx::query_builder::Separated::{push,push_unseparated}`, `String::leak`, `Box::leak`, `Vec::leak`, `OsString::leak`, `PathBuf::leak`; `disallowed_types` for `sqlx::AssertSqlSafe`, `sqlx::QueryBuilder`, `std::sync::LazyLock`, `std::sync::OnceLock`, `tokio::sync::OnceCell` |
| ST-18 | Only `crates/adapters/*` imports or links a vendor library (CUDA, TensorRT, OpenVINO, Core ML, ROCm, Edge TPU, HailoRT, RKNN). | S1-X01, S1-X07, S1-X21 | archtest: in `cargo metadata` only a crate in `crates/adapters/` has a direct dependency on a vendor crate; no other source file has a vendor symbol from the deny list |
| ST-19 | Core code asks an adapter for its abilities and never compares a device or vendor name. | S1-X22 | archtest: no string literal from the vendor name list occurs in `crates/` and `services/` outside `crates/adapters/`, `crates/types/src/model.rs` and tests |
| ST-20 | Each adapter crate builds with no vendor SDK installed. The vendor library loads at run time. | D-4 of `architecture.md` | archtest: `cargo build --workspace` passes on the CI runner, which has no vendor SDK |
| ST-21 | Pure modules import no I/O, clock, environment, randomness, async runtime or network crate. | Pure core, effects at the edge | archtest: the crates and modules in "Pure modules" have none of `std::{fs,net,env,process,time::SystemTime,time::Instant,thread}`, `tokio`, `rand`, `sqlx`, `rumqttc`, `reqwest`, `axum`; the resolved features of `jiff` in `cargo metadata` do not have `std` |
| ST-22 | Pure modules have no `static mut`, `Cell`, `RefCell`, `Mutex`, `RwLock`, `Atomic*`, `OnceLock`, `LazyLock`. | No shared mutable state | archtest: token scan of the pure modules |
| ST-23 | Module boundaries use distinct types for IDs, scores, normalized coordinates, durations, instants, frame rates and percentages. | Illegal states unrepresentable; units in types | review: a public function in a diff takes or returns a bare `String`, `f32`, `f64`, `i64`, `u32` for one of these |
| ST-24 | A public function has no boolean parameter. | Illegal states unrepresentable | lint: clippy `fn_params_excessive_bools` with `max-fn-params-bools = 0`, `struct_excessive_bools` |
| ST-25 | A loop that only maps, filters or folds is an iterator chain. | Transformations over mutation | lint: clippy `manual_filter_map`, `manual_find`, `needless_collect`, `needless_range_loop`; eslint `prefer-const`; ruff `PERF` |
| ST-26 | A new trait, interface, base class, generic helper or factory has two callers, or a requirement asks for it. | Rule of Three | review: a diff adds one of these |
| ST-27 | No proc-macro crate of this project, no reflection, no dense one-line expression where plain code does the same. | Plain over clever | review: a diff adds `macro_rules!`, `proc-macro = true`, `getattr`, `eval` or a chain of more than 6 calls |
| ST-28 | A change made for performance has a before and after measurement in its commit message. | Measure before optimizing | review: a commit subject or body names speed, latency, memory or cache |
| ST-29 | Secrets (camera passwords, tokens, keys, backup password) use the type `Secret<T>`. Its `Debug`, `Display` and JSON output is `[redacted]`, so its JSON is one-way. Code that stores or sends a secret calls `expose()` and writes the encrypted, hashed or necessary value. A type with a `Secret` field is never stored as JSON. | S1-X39; ASVS V14; `decisions.md` G-E7 | archtest: no field with a name that contains `password`, `token`, `secret` or `private_key` in `crates/` and `services/` has a type other than `Secret<_>` or a hash type; review: a diff serializes a type with a `Secret` field |
| ST-30 | A log line has no camera URL with user information. | S1-X39 | archtest: `tests/log_marker.rs` of each service crate and of `crates/agent/` starts the service with the marker `yw-canary-7f3a` as each password and token, and finds no marker in its log text; the required test list names the twelve files |
| ST-31 | Logs use `tracing` with fields. No `println!`, `eprintln!`, `dbg!`, `print()` or `console.log` in product code. | ASVS V16 | lint: clippy `print_stdout`, `print_stderr`, `dbg_macro`; ruff `T20`; eslint `no-console` |
| ST-32 | Each HTTP route declares its permission. A route with no declaration refuses each request. | S1-R284; ASVS V8 | archtest: each route in the generated OpenAPI document has `x-permission`; a table test calls each route with each role |
| ST-33 | The HTTP API matches its OpenAPI document. A type of `yw-types` that the API shows derives `utoipa::ToSchema`; the API has no copy of it. | registry web APIs; `decisions.md` G-B5 | archtest: the generated document of each route group equals `docs/api/<group>.json`; the web client types are generated from these files |
| ST-34 | HTTP errors use `application/problem+json`. | RFC 9457 | archtest: each 4xx and 5xx response of the route table test has `type`, `title`, `status`, `detail` |
| ST-35 | Data from another process (HTTP, MQTT, frame bus, files, adapters) is parsed into a typed value before use. Unknown fields are ignored. | registry data pipelines; S1-R179 | review: a diff adds `serde_json::Value`, `as` cast or `JSON.parse` outside a parser module |
| ST-36 | Each stage that writes rows is idempotent: the same input twice gives the same rows. | registry data pipelines; S1-X48 | review: a diff adds an `INSERT` with no `ON CONFLICT` clause |
| ST-37 | A rejected or dropped row, message or file is counted and logged with its reason. | registry data pipelines | review: a diff adds a branch that skips an input |
| ST-38 | Instants are UTC microseconds in the type `Instant` of `yw-types`. Local time exists only in schedules and in the web pages. | registry; S1-C13 | archtest: `jiff` occurs only in `crates/rules/src/schedule.rs`, `crates/types/src/time.rs` and `services/playback/src/burnin.rs` |
| ST-39 | Rules measure seconds and never count frames. | S1-R210 | review: a diff in `crates/rules/` compares a frame count or a frame rate |
| ST-40 | Each float comparison in a test states its tolerance and its source. | registry numerical | review: a test compares floats with no named tolerance |
| ST-41 | Code that uses random numbers takes the seed as an argument. | registry numerical | archtest: `thread_rng`, `rand::rng()`, `random.random` and `Math.random` do not occur; key generation uses `getrandom` in `crates/kit/src/crypto.rs` only. Exceptions: `aws-lc-rs` makes its own random numbers for the signature in `services/alert/src/push.rs`; the crate `uuid` makes the random part of a version 7 ID in `crates/kit/src/ids.rs` |
| ST-42 | Cryptography uses the named crates only: `argon2`, `chacha20poly1305`, `ed25519-dalek`, `sha2`, `age`, `rustls`, `rcgen` in `crates/kit` for certificates, `aws-lc-rs` in `services/alert/src/push.rs` for Web Push, and `sha1` in `services/stream` for the ONVIF sign-in. | ASVS V11 | lint: cargo-deny `bans`; `deny.toml` is the list of the refused crates and of the crates permitted only below a named crate (G-19) |
| ST-43 | Model input is ONNX. The code reads no `.pt`, `.pth`, `.pkl` or pickle data from an upload. | S1-X40; CWE-502 | lint: ruff `S301`, and `TID251` with `torch.load` in `banned-api` (G-C12); archtest: the model upload test sends each forbidden type |
| ST-44 | Each dependency has a licence that AGPL-3.0 permits. Exception: the NVIDIA packages that `ci/audit.sh` names, only in the extra `train` of the worker. | S1-X43; D13 | lint: cargo-deny `licenses`; `ci/audit.sh` reads the JSON report of `license-checker-rseidelsohn` and fails when a term of a licence expression is not in its list, also in an `OR` expression; `ci/audit.sh` reads the licence of each wheel in `worker/uv.lock` and fails for a name that is not in its exception list |
| ST-45 | Dependencies have no known vulnerability and no yanked version. Exception: GHSA-rr9w-vmjp-9cg9 (Pillow), by ID, until a fixed release exists. | ASVS V15 | lint: cargo-deny `advisories`; `npm audit --audit-level=high`; `pip-audit` on the exported `worker/uv.lock` |
| ST-46 | Versions are fixed: `Cargo.lock`, `web/package-lock.json`, `worker/uv.lock`, and image digests in `deploy/`. | ASVS V15 | archtest: builds use `--locked`, `npm ci`, `uv sync --frozen`; each `image:` in `deploy/` has `@sha256:` or is built from this repository |
| ST-47 | The repository has no model weights, video clips or Frigate+ models. | S1-X46, D8 | archtest: no tracked file has the suffix `.onnx`, `.pt`, `.mp4`, `.mkv`, `.h264` or `.h265` outside `tests/fixtures/`, and each file there is below 256 KiB |
| ST-48 | A file copied from Frigate has the MIT notice in its header and a line in `THIRD-PARTY-NOTICES.md`. | S1-X45 | review: a diff names Frigate as the origin of code |
| ST-49 | Training frames of one clip are in one split only. | S1-X50 | archtest: the split test asserts an empty intersection of clip IDs |
| ST-50 | The platform binds no port on a public address and sends no image to an outside address that the user did not configure. | S1-X38, S1-X41, S1-X42 | archtest: the Compose test finds published ports only on the address `YW_BIND`; the client crates `reqwest`, `hyper`, `hyper_util`, `ureq`, `lettre`, `web_push`, `tungstenite` and `tokio_tungstenite` occur only in `crates/kit/src/http.rs` and in the modules in "Outbound modules" |
| ST-51 | A test has no sleep, retry or wall-clock limit. Time enters through the `Clock` argument. A Rust test has `#[ignore]` only when its function name starts with `t3_`, and each `t3_` test has it. | Guardrail tiers; `decisions.md` G-D11 | archtest: no `sleep` in `tests/` directories below `crates/` and `services/`, except in a `t3_` function; `tiers` finds no ignored test with another name and no `t3_` test without `#[ignore]` |
| ST-52 | Services talk through the messages and routes in `architecture.md`. A service crate never depends on another service crate. | S1-R98, S1-I05 | archtest: the dependency graph has no edge between two crates in `services/` |
| ST-53 | Web pages import data access from `web/src/api/` only. The service worker does not call `fetch`. | S1-I05 | lint: eslint `no-restricted-globals` for `fetch`, `WebSocket`, `EventSource` outside `web/src/api/` |
| ST-54 | Each page has labels, roles and contrast that pass the automatic check. A state shown by colour has a second sign. | S1-R236 | lint: eslint `jsx-a11y/recommended`; archtest: `axe` finds no violation on each page test; the required test list has a line for each page |
| ST-55 | The text that a person reads in a page, an alert or a push message is plain English and is in text files only. The `detail` and the `title` of a `Problem`, and the text of an error type, are for a developer: the code that finds the fault writes them, and no page, alert or push message shows them. | S1-R42, S1-R255; `decisions.md` G-G5, G-Q5 | review: a diff adds text for a page, an alert or a push message outside `web/src/text/` and `crates/rules/src/reason.rs`, or a diff in `web/src/` shows the `detail` or the `title` of a `Problem` |
| ST-56 | One version number applies to all crates, the web pages, the worker and the images. | S1-R295 | archtest: the versions in `Cargo.toml`, `web/package.json` and `worker/pyproject.toml` are equal |
| ST-57 | A message type changes only by an added optional field. | S1-R179 | archtest: each JSON sample in `crates/types/tests/samples/` still parses |
| ST-58 | Each crate uses the workspace lint tables. `crates/framebus` and `crates/adapters/*` have a copy that differs only in `unsafe_code`. `crates/store/clippy.toml` repeats each key of the root `clippy.toml`. No other `clippy.toml` or `.clippy.toml` exists. | `decisions.md` G-A5, G-C4; ST-02, ST-05, ST-17, ST-24 | archtest: `lints` finds `[lints] workspace = true` in each other member, equal copies, equal `clippy.toml` keys, no third file `clippy.toml` or `.clippy.toml`, and each path of ST-17 in the correct list of `crates/store/clippy.toml` |
| ST-59 | A test that needs a program of `ci/tools.lock` fails when the program is absent, and names `bash ci/tools.sh`. It never skips. | `decisions.md` G-A6 | review: a diff adds a test that starts a program or loads a library |
| ST-60 | GitHub workflow files have no warning. | `decisions.md` G-A7 | lint: actionlint on `.github/workflows/*.yml` |
| ST-61 | SHA-1 occurs only in the ONVIF sign-in. It never protects a file, a stored password or a message of the platform. | `decisions.md` G-A11; CWE-328 | archtest: `sha1` occurs in no source file other than `services/stream/src/discover.rs` and its test `services/stream/tests/onvif_sign_in.rs`, where the fake camera computes the digest |
| ST-62 | Worker code does not use `PIL.ImageMath`. | `decisions.md` G-B16; GHSA-rr9w-vmjp-9cg9 | lint: ruff `TID251` with `banned-api` |
| ST-63 | A worker test reads only files in `worker/` and the root `Cargo.toml`. Tracked test data is JSON or TOML in `worker/tests/data/`; the test makes each other file, for example an image or an ONNX model, in a temporary folder. `worker/pyproject.toml` has no `also_copy`. | `decisions.md` G-D5; `ci/check.sh` files; ST-47 | review: a diff in `worker/tests/` builds a path above `worker/` or adds a data file, or a diff adds `also_copy` |
| ST-64 | A Python function with a decorator other than `@staticmethod` or `@classmethod` has no condition and no calculation. It calls a function with no decorator that has them. | `decisions.md` G-D8; G-24 | review: a diff in `worker/src/` adds or changes a function with such a decorator |
| ST-65 | A step that changes Rust code in a crate has its tests in the same crate. A test in another crate comes in addition. | `decisions.md` G-D10; G-24 | review: a diff changes `src/` of a crate and no test of that crate |
| ST-66 | Each checkout builds in its own folder `target/`. No two checkouts share a build folder, because Cargo compares file times only. | `decisions.md` G-F6 | lint: `ci/check.sh files` fails when `CARGO_TARGET_DIR` is a folder outside the checkout |
| ST-67 | JSON input is read with `yw_types::problem::read_json`, which gives each fault its code. | `decisions.md` G-G1, G-G5; R-015 | review: a diff adds `serde_json::from_` outside `crates/types/src/problem.rs` and tests |

## Pure modules

| Path | Content |
| --- | --- |
| `crates/types/` | Shared types, message schemas, topics |
| `crates/rules/` | Tracker, zones, rules, reasons, levels, routines, schedules, rule test |
| `crates/families/` | Model input scaling, output decoding, NMS, filters |
| `services/recorder/src/plan.rs`, `services/recorder/src/space.rs` | Retention and free-space plans |
| `services/motion/src/level.rs`, `services/motion/src/regions.rs`, `services/motion/src/rate.rs`, `services/motion/src/tamper.rs` | Motion level, regions, rate, camera check |
| `services/detection/src/group.rs`, `services/detection/src/share.rs` | Frame groups, accelerator choice |
| `services/coordinator/src/balance.rs`, `services/coordinator/src/survive.rs`, `services/coordinator/src/estimate.rs` | Load balance, loss check, load estimate |
| `services/alert/src/decide.rs` | Path choice |
| `services/playback/src/bars.rs` | Timeline bars |
| `services/models/src/score.rs` | Comparison figures |
| `web/src/logic/` | Motion focus layout, timeline scale, mask cover, box overlay, time text |
| `worker/src/yw_worker/split.py`, `worker/src/yw_worker/coco.py` | Data split, label format |

## Outbound modules

| Path | Destination |
| --- | --- |
| `services/alert/src/push.rs`, `services/alert/src/email.rs` | Push service of the browser; the mail server of the user |
| `services/alert/src/respond.rs` | Local devices of the user |
| `services/alert/src/second_check.rs`, `services/enrichment/src/summary.rs` | Vision-language endpoint that the user configured |
| `services/coordinator/src/outside.rs` | Outside watch address that the user configured |
| `services/models/src/fetch.rs` | Model files of the catalog |
| `crates/agent/src/update.rs` | Release images |

## Precedence

Order: digest > domain safety standard > language standard > default style.

| Conflict | Winner | Result |
| --- | --- | --- |
| S1-X21 (no vendor library in the core) against the use of one crate with optional vendor features | digest | One crate for each adapter (ST-18) |
| A41 (vendor C and C++ libraries) against `unsafe_code = "forbid"` | digest and decisions | `unsafe` permitted in the adapter crates and the frame bus only (ST-05) |
| S1-R217 (keep each frame in memory from decode to detection) against distinct copies at each boundary | digest | The frame bus lends frames by handle |
| `indexing_slicing` against image and tensor kernels | language standard with a named exception | See Exceptions |
| S1-R09, S1-R257 (ONVIF cameras with a password) against ASVS V11 (no SHA-1) | digest | SHA-1 permitted in one function (ST-42, ST-61) |
| D13 (NVIDIA training libraries) against S1-X43 (compatible licences) | decisions | Permitted by name in the extra `train`; the project does not distribute them (ST-44) |
| No release of Pillow without GHSA-rr9w-vmjp-9cg9 against ASVS V15 | decisions | One advisory permitted by ID; the affected module is banned (ST-45, ST-62) |
| ES256 signatures of `aws-lc-rs` against the seed rule | RFC 8292 | The library makes the random numbers of the signature (ST-41) |
| `pedantic` `missing_errors_doc` against STEP_MAX | default | The lint is off; error types have doc comments (ST-08) |
| One workspace lint table against `unsafe` in the adapter crates and the frame bus | digest and decisions | Those crates have a checked copy of the table (ST-58) |
| `module_name_repetitions` against glossary names | glossary | The lint is off |

## Exceptions

Local mutation and direct index access behind a pure function signature are permitted in these measured hot paths. Each has a bounds check at its entry and a benchmark at T3 (step X17).

| Path | Function |
| --- | --- |
| `services/motion/src/level.rs` | Pixel difference and blur loops |
| `crates/families/src/letterbox.rs` | Resize and pad |
| `crates/families/src/nms.rs` | Overlap suppression |
| `crates/rules/src/tracker/assign.rs` | Assignment matrix |
| `crates/framebus/src/ring.rs` | Shared memory ring |
