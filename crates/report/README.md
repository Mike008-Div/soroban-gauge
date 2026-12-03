# soroban-gauge-report (Module 4: Report)

Turns a finished `Report` into text: an aligned terminal table, a GitHub
Markdown table for PR comments and job summaries, or JSON. Rendering never
changes numbers.

## Public surface

- `render(report, Format) -> String`
- `Format` (`table`, `markdown`/`md`, `json`), parsed from `--format`
- `Table`: the dependency-free table used here and by the diff crate
- `group(n)`: thousands separators

## Test

```sh
cargo test -p soroban-gauge-report
```
