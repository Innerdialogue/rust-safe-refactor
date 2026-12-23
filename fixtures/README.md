# Fixtures

Minimal, zero-dependency Cargo crate pairs illustrating safe incremental Rust refactoring and real Rust refactor hazards caught by characterization/contract tests.

Every crate has a distinct `[package] name`, while each pair shares `[lib] name` so both sides compile and run against a **byte-for-byte identical** `tests/contract.rs` integration test suite.

| Fixture | Safe / Before Package | After / Broken Package | Scenario Illustrated |
|---|---|---|---|
| `a-module-extraction` | `extract_before` (`order_engine`) | `extract_after` (`order_engine`) | Extracting monolithic `src/lib.rs` into private submodules (`model`, `validation`, `pricing`) while preserving exact `pub use` paths, `Send + Sync`, error contracts, and behaviour. |
| `b-auto-trait-hazard` | `auto_trait_safe` (`session_store`) | `auto_trait_broken` (`session_store`) | Internal refactor swapping `Arc<Mutex<_>>` to `Rc<RefCell<_>>` silently strips `Send + Sync`; identical compile-time contract test catches the regression immediately. |
| `c-drop-order-hazard` | `drop_order_safe` (`scoped_audit`) | `drop_order_broken` (`scoped_audit`) | Reordering struct fields silently flips declaration-order `Drop` execution (`close` before `flush`); identical drop-order contract test catches the regression immediately. |

## Verification

Run the portable verification script (POSIX `sh` + `cargo` only):

```sh
sh fixtures/verify.sh
```

`verify.sh`:
- Isolates `CARGO_TARGET_DIR` per crate inside a private `mktemp -d` directory cleaned up via `trap`.
- Records pre-existing `Cargo.lock` files before running Cargo and deletes **only** newly generated `Cargo.lock` files on exit/interrupt/termination.
- Checks byte-for-byte parity of `tests/contract.rs` across every pair.
- Explicitly distinguishes expected-pass safe refactors from expected-fail hazard traps (`b-auto-trait-hazard/broken` and `c-drop-order-hazard/broken`).
- Runs `cargo clippy --all-targets -- -D warnings` on passing crates (`SKIP` if `clippy` is not installed) and `cargo fmt --check` on all crates (`SKIP` if `rustfmt` is not installed).
