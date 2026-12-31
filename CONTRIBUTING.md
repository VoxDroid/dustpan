# Contributing

1. Open an issue first for anything larger than a small fix.
2. Run what CI runs: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`,
   `pnpm check`, `pnpm test`.
3. A new rule needs a case that shows what proves the thing can go, and a case where it must stay.

Tests must never remove anything outside the temporary folder they made. Use `--demo` when trying the window.
