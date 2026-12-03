# Changelog

All notable changes to soroban-gauge will be documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/)
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Entries are generated from Conventional Commit titles with
[git-cliff](https://git-cliff.org) (`cliff.toml`).

## [Unreleased]

### Added

- `soroban-gauge run`: measure every scenario in `gauge.toml` (instructions,
  memory, reads, writes, bytes, events, rent, fee) in an in-process host.
- `soroban-gauge diff`: compare two JSON reports against a percentage budget,
  globally or per metric, and exit 1 on a regression.
- `soroban-gauge list` and `soroban-gauge init`: read the contract interface
  from the wasm and generate a starting `gauge.toml`.
- Arguments by parameter name, converted with the contract spec: integers up
  to 128 bits, bool, Symbol, String, Bytes, BytesN, Address (`@name`,
  `@self`, strkeys), Option, Vec, Map, tuples, structs, unions and enums.
- Per-scenario absolute limits, setup steps, `--filter`, `--no-network-limits`.
- Table, Markdown and JSON output.
