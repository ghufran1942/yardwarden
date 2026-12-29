# Project guide for agents

Keep this file short. It is a map; details live in the files it points to.

## Commands

- Full check (t1): `CHECK_T1` in `.devteam/config`. `/devteam:check` runs it; `/devteam:check t0` runs the per-step check.
- Both tiers run `ci/check.sh`. A new file type needs a line in it.
- Test programs (once, needs a network; `ci/tools.lock`): `bash ci/tools.sh`.
- Run the app: no service does anything yet (each `main` is empty). Web pages, blank so far: `npm --prefix web run dev`.
- Run one test (install first with a full check):
  - Rust: `eval "$(bash ci/tools.sh --env)" && cargo nextest run -p <package> --test <file> --locked`
  - Web: `npm --prefix web test -- src/<file>`
  - Worker: `uv run --directory worker --no-sync pytest tests/<file>`

## Where things are

- `docs/reference/` - seed documents chosen by a human. Agents never edit them and, after the digest exists, never read them.
- `docs/reference/digest/` - the digest of those documents: `QUICKREF.md` (topic -> card), `cards/` (formulas, constants, required behaviours, with item IDs), `sources/` (every item with its locator). Cite item IDs (`S1-F03`). Only the digester edits it.
- `GLOSSARY.md`, `docs/adr/` - domain terms and settled decisions, if present.
- `docs/design/<slug>/` - `decisions.md`, `standards.md`, `architecture.md`, `requirements.md`, `guardrails.md`, `plan.md`. Read them before changing a component.
- `REVIEW.md` - review rules. Agents do not edit it.
- `.devteam/config`, `.github/workflows/` - checks and CI. Only the integrator edits them.
- `.devteam/worktrees/`, `.devteam/state/` - agent worktrees, logs, digests of landings, metrics. Not committed.

## Pipeline

`/devteam:run <slug> <goal>` runs every stage and repeats until everything has landed or a human is needed:

| # | Stage | Output |
| --- | --- | --- |
| 0 | Digest references | `docs/reference/digest/` |
| 1 | Questions | `decisions.md` |
| 2-6 | Standards, architecture, requirements, guardrails, plan | one commit each on `design/<slug>` |
| 7 | Guardrail chain | lint config, architecture tests, CI jobs |
| 8 | Build | `chain/<slug>/<chain>`, one commit per step: tests from a tester, code from an implementer |
| 9 | Review | structured git note per chain |
| 10 | Integrate | `integration/<slug>`, CI |
| 11 | Land | one merge per chain on the default branch |

Single stages: `/devteam:design`, `/devteam:build`, `/devteam:integrate`, `/devteam:land`, `/devteam:status`.

## Rules

- One step, one commit, inside the step's Files. Anything else is reported, not changed.
- Every commit passes the check, so it can be reverted alone.
- Fix the code, not the check. Never skip or weaken a test.
- Follow `docs/design/<slug>/standards.md`. Formulas and constants come from digest cards, cited by item ID.
- Know why code exists before removing it. Keep observable behaviour of public interfaces unless a requirement changes it. No abstraction with one caller. Plain code over clever code. Measure before optimizing.
- Knowledge goes in the repository (design docs, digest, this file), not in chat.
- Output: results, tables, commands and status. No narrative.
- Language: plain technical English for replies and documents written for people: ASD-STE100 and Orwell's six rules. The devteam plugin gives every session the full rule (`standards/language.md`); a copy is in `.claude/output-styles/engineering.md`.

## Conventions

Full rules: `docs/design/<slug>/standards.md` (items `ST-`).

| Topic | Rust | TypeScript (`web/`) | Python (`worker/`) |
| --- | --- | --- | --- |
| Version | 1.100.0, edition 2024 (`rust-toolchain.toml`) | TypeScript 5.9, Node 22.16 or later | 3.12 or 3.13 |
| Format | rustfmt | Prettier | ruff format |
| Lint and types | Clippy (`Cargo.toml`, `clippy.toml`) | ESLint, `tsc` strict | ruff, `mypy --strict` |

- Shell: `shellcheck`, `shfmt -i 2`.
- Naming: packages are `yw-<folder>`; adapters are `yw-adapter-<folder>`. A name or a type gives the unit (ST-23). Slow, networked or timing tests start with `t3_` and have `#[ignore]`.
- Errors: values, not panics; no `unwrap` or `expect` outside tests; no ignored `Result` (ST-03, ST-04). Error types use `thiserror`. HTTP errors are `application/problem+json` (ST-34).
- Logs: `tracing` with fields; no print statements (ST-31).
