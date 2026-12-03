# soroban-gauge-core (Module 1: Core & CLI)

Shared types. Every crate depends on this one; this one depends on no other
workspace crate. Owner: Module 1, which also owns `src/main.rs`.

## Public surface

- `GaugeConfig`, `ContractConfig`, `Scenario`, `Step`, `Limits`, `Budget`:
  `gauge.toml` (`config.rs`). Reference: `docs/gauge-toml.md`.
- `Report`, `ScenarioResult`, `Resources`, `Fee`, `Status`,
  `REPORT_FORMAT_VERSION`: the JSON report (`report.rs`). Reference:
  `docs/report-format.md`.
- `GaugeError` and its exit codes (`error.rs`). Reference: `docs/exit-codes.md`.

Both formats are public contracts. See CONTRIBUTING.md, "The interfaces",
before changing a field.

## Test

```sh
cargo test -p soroban-gauge-core
```
