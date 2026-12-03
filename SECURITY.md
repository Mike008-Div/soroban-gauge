# Security policy

## Reporting a vulnerability

Please report security problems privately through
[GitHub private vulnerability reporting](https://github.com/soroban-forge-labs/soroban-gauge/security/advisories/new)
rather than in a public issue. You should get a reply within 72 hours.

soroban-gauge runs contract wasm inside the Soroban host's sandbox on your
machine. A way for a contract or a gauge.toml to escape that sandbox, read
or write files other than the ones named on the command line, or make
network requests is a vulnerability: please report it.

## Supply-chain safety for contributors

In October 2026 malware reached `main` in our sibling repository soroban-lens
through a pull request
([write-up](https://github.com/soroban-forge-labs/soroban-lens/blob/main/docs/security/2026-10-22-polinrider.md)).
This repository has the same defences from day one:

- **Every PR runs the malware guard** (`.github/workflows/malware-guard.yml`).
  It fails a PR that adds `.vscode/tasks.json` or auto-run editor settings, a
  new `build.rs`, `.cargo/config.toml`, files named like fonts that contain
  text, symlinks out of the repository, or code hidden behind long runs of
  whitespace.
- **Keep PRs to the files the issue needs.** A PR that touches unrelated
  files, especially editor config, build scripts, `Cargo.toml` dependency
  sources, or binary files other than a rebuilt fixture, will be closed.
- **New dependencies come from crates.io** under their usual names. A PR that
  adds a `git =` or `path =` dependency outside this repository is closed.
- **Fixtures are rebuilt, not trusted.** CI rebuilds `fixtures/*.wasm` from
  `examples/` and checks that the committed file exports the same interface.
- **Protect yourself.** Do not open any repository in VS Code or Cursor with
  automatic tasks allowed until you trust it: set
  `"task.allowAutomaticTasks": "off"`. Read `build.rs` files and proc-macro
  crates before you run `cargo build` on code you did not write.
