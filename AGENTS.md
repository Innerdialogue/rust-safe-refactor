# rust-safe-refactor: agent instructions

## Purpose

This repository packages the `rust-safe-refactor` agent skill: it restructures working Rust crates and workspaces while preserving observable behaviour and public compatibility, using characterization tests, small reversible steps, a Rust hazard audit, and fresh Cargo gates around every step.

## Repository layout

```
rust-safe-refactor/
├── SKILL.md                  # the skill instructions (YAML frontmatter + workflow)
├── README.md                 # usage, install, prerequisites, fixture commands, attribution
├── AGENTS.md                 # this file
├── llms.txt                  # machine-readable index of the skill and reference files
├── references/               # supporting guides loaded by SKILL.md
│   ├── rust-refactor-hazards.md
│   ├── characterization-and-contracts.md
│   └── rollback-and-step-checklist.md
├── fixtures/                 # before/after and safe/broken Cargo crates
│   ├── README.md             # what each fixture models
│   ├── verify.sh             # verification runner
│   ├── a-module-extraction/        # before/ and after/
│   ├── b-auto-trait-hazard/        # safe/ and broken/
│   └── c-drop-order-hazard/        # safe/ and broken/
├── .github/workflows/ci.yml  # read-only CI: SKILL.md frontmatter check + fixtures/verify.sh
├── LICENSE                   # Apache License, Version 2.0
├── NOTICE                    # Apache-2.0 attribution notice
└── .gitignore
```

## Verifying changes

```sh
sh fixtures/verify.sh
```

The script gives every Cargo invocation its own isolated temporary `CARGO_TARGET_DIR` inside a private `mktemp -d` root, so an inherited or shared `CARGO_TARGET_DIR` is never used, and removes that temporary directory afterwards. Cargo may generate `Cargo.lock` files; the script removes only the lockfiles newly created by the run and leaves pre-existing ones alone. Do not commit `target/` or `Cargo.lock`. Some fixtures are designed to fail, and the script passes only when those expected failures happen exactly as designed (see [`fixtures/README.md`](fixtures/README.md)).

## Rules for agents editing this repository

- Keep the `SKILL.md` YAML frontmatter valid: `name` must stay `rust-safe-refactor` (matching the folder and repository), and `description` must stay non-empty and trigger-focused (when an agent should use the skill).
- Preserve expected-fail versus expected-pass fixture semantics:
  - Fixture A (`a-module-extraction`): `before` and `after` are expected to pass; fixtures B and C: the `safe/` crates are expected to pass.
  - The `broken/` crates in B (`Send`/`Sync` auto-trait loss) and C (reversed `Drop` order) are expected fails caught by the identical contract tests; they must keep failing for the expected reason.
- Do not weaken `fixtures/verify.sh` checks to make a run pass; fix the cause instead.
- Keep CI read-only: [`.github/workflows/ci.yml`](.github/workflows/ci.yml) must keep `permissions: contents: read`, with no deploy steps or secrets.
- Preserve the licence and attribution notices in `LICENSE`, `NOTICE`, and the README Attribution section.
- Use `Innerdialogue` / `innerdialogue` only for the owner or author; never add personal names, emails, or private URLs.
