# gauge.toml reference

`soroban-gauge run` reads `gauge.toml` from the current directory, or the file
given with `-c`. Unknown keys are an error, so typos fail instead of being
ignored.

## Editor support

[gauge.schema.json](gauge.schema.json) is a JSON Schema for this file. It's
generated from the config types, and a test fails if it falls out of date. With
[Taplo](https://taplo.tamasfe.dev/) or the Even Better TOML extension for VS
Code, put this on the first line of gauge.toml for completion, hover docs and
validation:

```toml
#:schema https://raw.githubusercontent.com/soroban-forge-labs/soroban-gauge/main/docs/gauge.schema.json
```

Or associate it for the whole repository in `.taplo.toml`:

```toml
[[rule]]
include = ["**/gauge.toml"]
schema.path = "https://raw.githubusercontent.com/soroban-forge-labs/soroban-gauge/main/docs/gauge.schema.json"
```

After changing a config type, regenerate it with
`UPDATE_SCHEMA=1 cargo test -p soroban-gauge-core schema`.

## `[contract]`

| Key | Required | Meaning |
|---|---|---|
| `wasm` | yes | Path to the contract wasm. Relative paths are relative to the config file, not the working directory. `run --wasm <path>` overrides it. |
| `constructor` | if the contract has a constructor with parameters | Constructor arguments, in the same forms as `args` below. |

## `[budget]`

Used by `soroban-gauge diff -c gauge.toml`.

| Key | Default | Meaning |
|---|---|---|
| `max_increase_pct` | `5.0` | How much any metric may grow, in percent of the baseline value. |
| `[budget.metrics]` | empty | Per-metric overrides, e.g. `write_bytes = 0.0`. Keys are the metric names in [metrics.md](metrics.md), plus `fee_total`. |

`--max-increase <pct>` on the command line overrides `max_increase_pct`.

## `[[scenario]]`

One entry per measured call. Each scenario runs in a fresh host, so scenarios
never share state and their order does not matter.

| Key | Required | Meaning |
|---|---|---|
| `name` | yes | Unique. `diff` matches scenarios by name, so renaming one makes it "new" in the next diff. |
| `fn` | yes | Function to call. `soroban-gauge list <wasm>` shows them. |
| `args` | if the function has parameters | See below. |
| `setup` | no | Array of `{ fn = "...", args = ... }` calls made first, in order, and not measured. Use them to create the state the measured call needs. |
| `[scenario.limits]` | no | Absolute ceilings checked by `run`: `instructions`, `mem_bytes`, `write_bytes`, `fee_total`. Exceeding one makes `run` exit 1. |

## Arguments

`args` (and `constructor`, and `args` inside `setup`) can be:

- a **table keyed by parameter name**: `args = { user = "@alice", by = 1 }`.
  Order does not matter. A parameter of type `Option<T>` may be left out to
  pass `None`.
- an **array in parameter order**: `args = ["@alice", 1]`.
- a **bare value** for a function with exactly one parameter.

Values are converted using the parameter types in the contract spec:

| Spec type | Write it as |
|---|---|
| `u32`, `i32`, `u64`, `i64`, `Timepoint`, `Duration` | integer, or a string such as `"1_000"` |
| `u128`, `i128` | integer, or a **string** for values beyond `i64` (`"1000000000000000000000"`) |
| `bool` | `true` / `false` |
| `Symbol`, `String` | string |
| `Bytes`, `BytesN<N>` | hex string, `0x` optional; `BytesN` checks the length |
| `Address` | `"@name"` (an account generated for this scenario; the same name is the same address), `"@self"` (the contract under test, not allowed in constructor arguments), or a `G...`/`C...` strkey |
| `Option<T>` | a `T`, or `"@none"` (needed inside arrays, where you cannot leave a key out) |
| `Vec<T>` | array |
| `Map<K, V>` | table; keys are parsed as `K` |
| tuple | array with one item per element |
| struct | table with every field; tuple structs as an array |
| enum (`#[contracttype] enum` with integer values) | case name as a string, or the integer |
| union | `"Case"` for a case without values, `["Case", v1, ...]` for one with values |

Not supported yet: `U256`, `I256`, `MuxedAddress`, `Val`, `Error`, `Result`
arguments. Using one gives an error that names the type.

## Auth

Every scenario runs with all auth mocked (`mock_all_auths`): any
`require_auth` succeeds, and signature verification is not counted. See
[accuracy.md](accuracy.md).
