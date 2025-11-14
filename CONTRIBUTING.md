# Contributing to TUIimer

Thanks for your interest in contributing to TUIimer! This guide explains the minimal steps to get your changes accepted quickly.

## Getting started

1. Fork the repository and create a topic branch for your change.
2. Keep changes atomic and focused; open separate PRs for unrelated work.

## Development workflow

- Build: `cargo build`
- Run: `cargo run -- [OPTIONS]`
- Tests: `cargo test`
- Format: `cargo fmt --all`
- Lints: `cargo clippy --all-targets --all-features -- -D warnings`

Run the format and lints locally before opening a PR.

## Commit messages

- Use concise, imperative-style subject lines (e.g. "Fix panic on empty state").
- Include a short body if necessary to explain why the change was made.

## Pull requests

1. Rebase on top of `main` (or the default branch) to keep PRs clean.
2. Ensure `cargo test` passes and formatting/lints are clean.
3. Describe the change, link related issues, and include screenshots or examples when helpful.

## Adding tests

Please add tests for bug fixes and new features where practical. Small, well-scoped tests are preferred.

## Code style

We follow Rust community conventions and use `rustfmt`. Configure your editor to run `cargo fmt` on save if possible.

## Reporting security issues

If you discover a security vulnerability, please do not open a public issue. Instead, contact the maintainers directly (add contact info in `CODE_OF_CONDUCT.md`).

Thanks — maintainers
