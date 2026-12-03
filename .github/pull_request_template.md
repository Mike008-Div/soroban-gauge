## Summary

<!-- What does this PR do, and why? -->

Closes #<!-- issue number; one "Closes" line per issue -->

## Module

<!-- core / spec / runner / report / diff / dx. See CONTRIBUTING.md. -->

## Checklist

- [ ] I was assigned the issue(s) above before starting
- [ ] Tests added or updated (`cargo test --workspace` passes)
- [ ] `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` are clean
- [ ] The crate's `README.md` and `docs/` are updated if behaviour or public surface changed
- [ ] `CHANGELOG.md` has an entry under `[Unreleased]` for user-facing changes
- [ ] The report format and gauge.toml stay compatible, or the title says `breaking(...)`
- [ ] Touches only the files the issue needs (no editor config, build scripts or unrelated files)
- [ ] No invented Soroban/Stellar APIs; anything unverified is marked `// TODO(verify)`
