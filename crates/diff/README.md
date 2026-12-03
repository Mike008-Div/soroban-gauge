# soroban-gauge-diff (Module 5: Diff & budgets)

Compares a baseline report with a new one and decides whether each change
fits the budget. Pure data: it never runs a contract.

## Public surface

- `compare(base, head, budget) -> Diff`
- `Diff { changes, added, removed, not_compared, warnings }`, `.regressions()`
- `render(diff, Format)`
- `compared_metrics()`

Rules: scenarios match by name; a metric is over budget when it grows by more
than `budget.allowed_pct(metric)` percent, or grows from zero; decreases are
reported as improvements; different `sdk_version`s produce a warning.

## Test

```sh
cargo test -p soroban-gauge-diff
```
