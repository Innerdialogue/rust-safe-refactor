# rust-safe-refactor

[![CI](https://github.com/Innerdialogue/rust-safe-refactor/actions/workflows/ci.yml/badge.svg)](https://github.com/Innerdialogue/rust-safe-refactor/actions/workflows/ci.yml)

A portable AI agent skill (`SKILL.md`) for restructuring working Rust crates and workspaces (extracting modules, consolidating code, moving ownership boundaries, reorganising internal types) while **preserving observable behaviour and public compatibility**. It defines the preservation boundary first, adds characterization and contract tests before moving code, plans small reversible steps, audits Rust-specific refactor hazards (public API/semver, trait coherence, lifetimes, `Send`/`Sync` auto-traits, `#[non_exhaustive]`, visibility, `Drop` order, `unsafe` invariants, feature gates and macros), and brackets every step with fresh Cargo verification.

## When to use this skill

Use this skill when you need to safely move code across modules or crates, extract cohesive submodules, consolidate duplicated logic, or reshape internal ownership or types without changing behaviour or breaking callers. It helps with cases such as:

- **Module extraction:** splitting a monolithic `src/lib.rs` into private submodules while keeping the exact `pub use` paths, `Send + Sync` bounds, error contracts, and behaviour.
- **Silent auto-trait loss:** an internal change such as `Arc<Mutex<_>>` to `Rc<RefCell<_>>` that strips `Send`/`Sync` from a public type without changing its method signatures.
- **Drop-order changes:** reordering struct fields or extracting scoped blocks, which can reverse flush-before-close, lock release, or cleanup side effects.
- **Compatibility drift:** moved public items, changed lifetimes or `&self`/`&mut self` receivers, toggled `#[non_exhaustive]`, widened visibility, or moved `#[cfg(feature = ...)]` items and `$crate::` macro paths.

It is not for fixing bugs, panics, or failing tests (use `rust-systematic-debugging` first; keep bug fixes out of refactors), purely local readability cleanups with no structural moves (use `rust-code-simplification`), discovering high-churn architectural friction across a whole repo and generating an HTML deepening report (use `rust-codebase-architecture`), or final pre-merge verification alone (use `rust-verification-before-completion`).

## What's inside

| Path | Purpose |
| --- | --- |
| [`SKILL.md`](SKILL.md) | Core agent workflow: define the preservation boundary, add characterization/contract tests, plan small reversible steps, audit Rust hazards, execute incrementally with rollback triggers, and deliver a final bracketed proof |
| [`references/rust-refactor-hazards.md`](references/rust-refactor-hazards.md) | Catalogue of nine Rust-specific refactor hazards (semver, orphan rules, lifetimes, `Send`/`Sync`, `#[non_exhaustive]`, visibility, `Drop` order, `unsafe`, features/macros) |
| [`references/characterization-and-contracts.md`](references/characterization-and-contracts.md) | Zero-dependency patterns for characterization tests, compile-time trait assertions, and drop-order contracts |
| [`references/rollback-and-step-checklist.md`](references/rollback-and-step-checklist.md) | Atomic step discipline and explicit stop/rollback triggers |
| [`fixtures/verify.sh`](fixtures/verify.sh) | Verification runner for the fixture crate pairs, including contract-test parity, expected-fail checks, Clippy, and rustfmt checks |
| [`fixtures/README.md`](fixtures/README.md) | Individual fixture crates and the refactor scenario or hazard each pair illustrates |
| [`.github/workflows/ci.yml`](.github/workflows/ci.yml) | Read-only CI (`contents: read`) validating `SKILL.md` frontmatter and running `fixtures/verify.sh` |
| [`NOTICE`](NOTICE) | Apache-2.0 attribution notice, including the upstream Caveman attribution |

## Quick install

Clone or copy this repository as `rust-safe-refactor` into your coding agent's skills directory (keeping `SKILL.md`, `references/`, and `fixtures/` together):

```sh
# Generic / shared agents directory
git clone https://github.com/Innerdialogue/rust-safe-refactor.git .agents/skills/rust-safe-refactor

# Claude Code
git clone https://github.com/Innerdialogue/rust-safe-refactor.git .claude/skills/rust-safe-refactor

# Cursor
git clone https://github.com/Innerdialogue/rust-safe-refactor.git .cursor/skills/rust-safe-refactor
```

Or point your agent directly at [`SKILL.md`](SKILL.md) before it restructures working Rust code.

## Repository layout

```
rust-safe-refactor/
├── SKILL.md                                # the skill instructions
├── references/
│   ├── rust-refactor-hazards.md
│   ├── characterization-and-contracts.md
│   └── rollback-and-step-checklist.md
├── fixtures/                               # before/after and safe/broken Cargo crates
│   ├── README.md
│   ├── verify.sh
│   ├── a-module-extraction/                # before/ and after/
│   ├── b-auto-trait-hazard/                # safe/ and broken/
│   └── c-drop-order-hazard/                # safe/ and broken/
├── .github/
│   └── workflows/
│       └── ci.yml                          # read-only CI: metadata check + fixtures/verify.sh
├── README.md
├── LICENSE                                 # Apache License, Version 2.0
├── NOTICE                                  # attribution notice
└── .gitignore
```

## Prerequisites

- `cargo` (ships with a standard Rust toolchain), needed to run the verification gates and the fixture crates.
- A POSIX shell (`sh`) to run the fixture verification script.
- Code that the user has authorised the agent to execute. When execution is not authorised, the skill inspects statically and reports the relevant Cargo commands as `Not run`.

Optional tools:

- `cargo-clippy` (`clippy`), for lint checks (`cargo clippy --all-targets -- -D warnings`).
- `rustfmt` (`cargo fmt`), for formatting checks (`cargo fmt --check`).
- `cargo-semver-checks`, for optional public API compatibility checks.

The fixtures were tested with `rustc 1.85.1` / `cargo 1.85.1`.

## Running the fixture tests

From the repository root:

```sh
sh fixtures/verify.sh
```

The script gives each crate its own target directory inside a private `mktemp -d` root, so an inherited or shared `CARGO_TARGET_DIR` is never used, modified, or cleaned, and it removes that temporary root afterwards. It allows zero compiler warnings on the checks that are expected to pass.

Every crate has a distinct `[package] name`, while each pair shares `[lib] name` so both sides compile and run against a byte-for-byte identical `tests/contract.rs` integration test suite. The script first checks that parity with `cmp`.

- **A, `a-module-extraction`:** `extract_before` (monolithic `src/lib.rs`) and `extract_after` (private `model`, `validation`, and `pricing` submodules with `pub use` re-exports) must both pass the identical contract test (exit 0, `3 passed`), showing the external contract survives the extraction.
- **B, `b-auto-trait-hazard`:** `auto_trait_safe` (`Arc<Mutex<_>>`) must pass (exit 0, `2 passed`). `auto_trait_broken` (`Rc<RefCell<_>>`) must fail to compile (exit 101, `cannot be sent between threads safely`) because the identical `Send + Sync` contract test catches the silent auto-trait loss.
- **C, `c-drop-order-hazard`:** `drop_order_safe` (fields declared `_flusher`, `_closer`) must pass (exit 0, `1 passed`). `drop_order_broken` (fields reordered to `_closer`, `_flusher`) must fail (exit 101, `flushes_before_closing_on_drop`) because the identical drop-order contract test catches the reversed `Drop` sequence.

The script treats each `broken` fixture's failure as an **expected fail** and only succeeds when the exit code and the expected output both match, so an unexpected failure is still reported as a problem.

When `cargo clippy` is installed, the script runs `cargo clippy --all-targets -- -D warnings` on the four crates that are expected to pass (`extract_before`, `extract_after`, `auto_trait_safe`, `drop_order_safe`). The two `broken` crates are deliberately flawed hazard examples, so they are not held to the lint gate. When `cargo fmt` is installed, it runs `cargo fmt --check` on all six crates. If either tool is missing, the script prints `SKIP` for those checks.

Running `cargo` in the fixtures generates `Cargo.lock` files. `verify.sh` records any lockfiles that already existed and removes only newly created ones when it exits or is interrupted. `**/Cargo.lock` is also listed in `.gitignore`.

Individual fixtures are described in [`fixtures/README.md`](fixtures/README.md).

## Continuous integration

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) runs on pushes and pull requests to `main` with read-only repository permissions (`contents: read`). It checks that `SKILL.md` has valid frontmatter with non-empty `name` and `description` fields, prints the Rust toolchain, rustdoc, Clippy, and rustfmt versions, runs `sh fixtures/verify.sh`, and confirms that no `Cargo.lock` or `target/` directory is left behind. Because `verify.sh` runs the Clippy and `cargo fmt --check` checks itself whenever those tools are installed, they are covered by that same run on runners that have Clippy and rustfmt.

## Tested Hosts

Cross-host assistant testing: **Not yet tested**.

| Host | Status |
| --- | --- |
| Claude Code | Not yet tested |
| Cursor | Not yet tested |
| Codex | Not yet tested |
| Other `SKILL.md`-compatible agents | Not yet tested |

The fixtures were verified locally with `rustc 1.85.1` / `cargo 1.85.1`. `cargo clippy`, `cargo fmt`, and `cargo-semver-checks` were not installed locally, so the Clippy and rustfmt checks in `verify.sh` were skipped there. No assistant-level evaluation or A/B benchmark of the skill has been run.

## Attribution

Adapted for Rust crates and workspaces from [`skills/safe-refactor/SKILL.md`](https://github.com/JuliusBrussee/caveman/blob/main/skills/safe-refactor/SKILL.md) in [JuliusBrussee/caveman](https://github.com/JuliusBrussee/caveman) (Apache-2.0 licence, `Copyright 2026 Julius Brussee`). The safe-refactor framing, the behaviour-preservation focus, and the small reversible step approach come from that skill. All Rust hazard guidance, characterization test patterns, checklists, and Cargo fixtures were written for this repository. The upstream attribution is preserved in [`NOTICE`](NOTICE).

## Licence

Licensed under the [Apache License, Version 2.0](LICENSE). See [`NOTICE`](NOTICE) for attribution notices.
