# Architecture decision records

Short records of decisions that shape the module graph or the two shared
contracts (gauge.toml and the JSON report). To revisit one, add a new ADR that
supersedes it; do not edit history. Copy [000-template.md](000-template.md).

| # | Decision | Status |
|---|---|---|
| [001](001-in-process-metering.md) | Measure in an in-process host, not by RPC simulation | Accepted |
| [002](002-spec-driven-arguments.md) | Arguments by name, converted with the contract spec | Accepted |
| [003](003-json-report-contract.md) | The JSON report is the only contract between `run` and `diff` | Accepted |
| [004](004-fresh-env-per-scenario.md) | A fresh host per scenario | Accepted |
