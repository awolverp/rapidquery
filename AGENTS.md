# AGENTS.md

## Overview

RapidQuery is a Python SQL query builder backed by a Rust/PyO3 extension (`rapidquery._core`) built with `maturin` and `uv`.

## Architecture & Conventions

- **Crate layering (`src/lib.rs`)**: `error` -> `ast` -> `dialects` -> `traits/{serialize,write_sql,python_repr}` -> `python`. Keep dependencies directional.
- **Dialects (`CONTRIBUTING.md`)**: Prefer Standard SQL or features supported by >=3 dialects (DuckDB, MsSQL, MySQL, Oracle, PostgreSQL, SQLite). Keep dialect-specific behavior opt-in and cover all affected dialects in `tests/`.
- **Macros & Internals**: Reuse `rapidquery-macros` (`#[pyclass]`, `pyclass_dispatch!`, `cust_protocol!`, `#[define_options]`) and `rapidquery-internal` helpers rather than duplicating PyO3/formatting boilerplate.
- **Docs & Stubs**:
  - Rust items need rustdoc; fence code blocks with `ignore` (no Rust doctests).
  - PyO3 items need only a one-line summary in Rust; write full Google-style docstrings and signatures in hand-written `rapidquery/_core/*.pyi` stubs and update `rapidquery/*.py` re-exports.
- **Safety / FFI**: Be careful with `unsafe` blocks, `src/typeref.rs`, CPython vs PyPy (`#[cfg(PyPy)]`), and free-threaded Python (`gil_used = false`).

## Commands & Verification

- Build extension after any Rust change: `make build-dev` (and verify `maturin develop` without `--features nightly` when touching gated code).
- Lint & format: `make lint` (`ruff` + `cargo fmt --check` + `cargo clippy --tests -- -D warnings`); `make format` to auto-format.
- Tests: `make test` (`make test-rust` + `make test-python`). Ensure tests pass after meaningful edits.

## Guardrails

- Keep diffs small, focused, and matching existing patterns; do not introduce new stacks/dependencies without approval.
- Do not touch generated artifacts (`target/`, `rapidquery/*.so`, `__pycache__/`, caches), `backup/` (reference only), secrets, or `.env` files.
- Never leave `dbg!`, `println!`, or `eprintln!` in `src/` (triggers Clippy `-D warnings`).
