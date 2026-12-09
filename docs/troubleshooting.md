# Troubleshooting

Every error message `soroban-gauge` can print, what it means, and how to fix it.
Exit codes are summarised in [exit-codes.md](exit-codes.md).

---

## File I/O and CLI

### `reading <path>: No such file or directory` / `build it first with stellar contract build, or pass --wasm`

The wasm or config file at `<path>` does not exist.

- If it is the contract wasm, build it first (`stellar contract build`) or point
  `run` / `check` at another build with `--wasm <path>`.
- Remember that `wasm` in `gauge.toml` is resolved relative to `gauge.toml`'s
  directory, not the current working directory.

### `writing <path>: ...`

Writing the output file passed to `-o` / `--out` or `init -o` failed (missing
parent directory, read-only filesystem, or permission denied). Create the parent
directory first or write to stdout with `-o -`.

### `invalid config <path>: already exists (use --force to overwrite)`

`soroban-gauge init` refuses to overwrite an existing `gauge.toml`. Pass
`--force` to replace it or `-o <other-path>` to write elsewhere.

### `no gauge.toml here or in any parent directory up to the repository root (pass one with --config)`

`run` without `-c` walks upward from the working directory until it hits the
filesystem root or a directory containing `.git`, and found no `gauge.toml`.
Generate one with `soroban-gauge init <wasm>` or pass `-c <path>`.

### `<config> has <N> contracts; --wasm only works with one`

`--wasm` overrides the single `[contract]` entry's path, so it is ambiguous
when the config defines multiple `[[contract]]` entries. Set each contract's
`wasm` in `gauge.toml` (using `${VAR:-default}` if needed) and drop `--wasm`.

### `unknown format <name> (table, markdown, json)`

`-f` / `--format` received an unsupported format name. Use `table`, `markdown`,
or `json`.

---

## Config (`gauge.toml`) and validation

### `unknown field <name>, expected ...` / `did you mean <key>?`

`gauge.toml` rejects unknown keys (`deny_unknown_fields`) so typos fail loudly.
Check the spelling against [gauge-toml.md](gauge-toml.md) or use the suggested
key from `did you mean`.

### `no [contract] entry` / `no [[scenario]] entries`

`gauge.toml` is missing its `[contract]` (or `[[contract]]`) block or has zero
`[[scenario]]` entries. Add at least one contract and one scenario, or
regenerate a starting file with `soroban-gauge init <wasm>`.

### `a scenario has an empty name` / `duplicate scenario name <name>`

Every `[[scenario]]` must have a non-empty, unique `name`, because `diff`
matches scenarios across reports by name. Give each scenario a distinct label.

### `scenario <name> has an empty fn` / `scenario <name>: setup step <N> has an empty fn`

A scenario or setup step has `fn = ""` (or whitespace only). Set `fn` to an
exported function name from `soroban-gauge list <wasm>`.

### `contract <N> has an empty name` / `duplicate contract name <name>` / `contract <N> needs a name because the file has <M> contracts`

When using multiple `[[contract]]` blocks, every contract must have a non-empty,
unique `name`. Add `name = "..."` to each `[[contract]]`.

### `scenario <name> needs contract = "..." because the file has <N> contracts (...)` / `scenario <name> calls contract <c>, which is not defined`

With multiple `[[contract]]` entries, each `[[scenario]]` must specify
`contract = "<name>"` matching one of the defined contracts.

### `unknown budget metric <metric>`

`[budget.metrics]` contains a key that is not a valid metric name. Use
`fee_total` or one of the metric names listed in [metrics.md](metrics.md).

### `<what> must be a finite number, got <pct>` / `<what> must not be negative`

`max_increase_pct`, `[budget.metrics]` overrides, or `--max-increase` was set to
`nan`, `inf`, or a negative number. Use a non-negative finite number such as
`2.0` or `0.0`.

### `unclosed ${ in <value>` / `${...} is not a valid variable reference` / `environment variable <VAR> is not set`

Environment variable substitution in `gauge.toml` failed:

- Close every `${...}` brace (or write `$${` for a literal `${`).
- Variable names must start with a letter or `_` and contain only ASCII
  alphanumerics and `_`.
- Export `<VAR>` in the shell, or provide a default with `${VAR:-default}`.

### `<N> problem(s): ...` (`soroban-gauge check`)

`soroban-gauge check` validated every constructor, setup step, and scenario
against the contract spec and found `<N>` issues. Fix each listed item using the
argument rules below, then re-run `soroban-gauge check`.

---

## Reports and `diff`

### `invalid report <path>: format_version <N> is not supported (this build reads <M>)`

The JSON file passed to `diff` was written by an incompatible `soroban-gauge`
version (or is not a valid report JSON). Regenerate both reports with the same
`soroban-gauge` version.

### `warning: reports were measured on different soroban-sdk versions (<A> vs <B>); instruction counts may differ for that reason alone`

The base and head reports were produced with different `soroban-sdk` cost
models. Re-measure the base on the updated `soroban-sdk` and update the
committed baseline in the same PR.

### `<N> budget violation(s)`

Exit code 1 from `diff` (one or more metrics grew past `[budget]` /
`--max-increase`, or a previously passing scenario now fails) or from `run` (a
scenario exceeded `[scenario.limits]`). Inspect the output table to see which
scenario and metric went over, then either optimize the contract or intentionally
raise the budget.

---

## Contract spec

### `contract spec: reading contract spec from wasm: ...`

The wasm file could not be parsed as a Soroban contract with a `contractspecv0`
custom section. Make sure the file was compiled with `stellar contract build`
(not a host debug artifact or an empty/corrupt file).

### `contract has no function <fn> (it has: ...)`

The `fn` in `gauge.toml` does not match any exported function in the contract
spec (note that `__`-prefixed functions like `__constructor` and `__check_auth`
are excluded from `functions()`). Pick one of the names printed in parentheses
or run `soroban-gauge list <wasm>`.

### `type <name> is not defined in the contract spec`

A parameter references a user-defined type (`Udt`) not present in the wasm's
spec section. Rebuild the contract wasm so its spec is up to date.

---

## Arguments and addresses

### `` `@self` is not available in constructor arguments ``

The contract does not have an address until `env.register` finishes, and
`__constructor` runs inside `register`. Read the contract's own address inside
the constructor with `env.current_contract_address()`, or pass `@self` in a
`setup` step after deployment.

### `` `@` must be followed by a name `` / `` <literal> is not an address: use `@name`, `@self` or a G.../C... strkey ``

An `Address` parameter received `@` with no name, or a plain string like
`"alice"` instead of `"@alice"`. Use `"@alice"` for a generated test account,
`"@self"` for the contract under test (in setup/scenarios), or a 56-character
`G...`/`C...` strkey.

### `invalid strkey <s>: bad character <c>` / `wrong length` / `bad version byte` / `bad checksum`

A literal `G...` or `C...` strkey failed validation before reaching the Soroban
host. Check for typos, verify all 56 base32 characters (`A–Z`, `2–7`), and make
sure the checksum and `G`/`C` prefix are valid.

### `<fn> takes <N> argument(s) but none were given` / `<fn> takes <N> argument(s), got <M>` / `args must be a table (by name) or an array (in order)`

The shape or count of `args` (or `constructor`) does not match `<fn>`'s
parameters. Provide `args = { param = value, ... }` or `args = [v1, v2, ...]`,
and omit `args` when the function takes no parameters.

### `<fn> has no parameter <extra> (parameters: ...)` / `missing argument <name>`

A named-argument table has a misspelled/extra key or omits a required parameter.
Run `soroban-gauge list <wasm>` to see exact parameter names (only `Option<T>`
parameters may be omitted).

### `arguments of type <Type> are not supported yet`

The function takes `U256`, `I256`, `MuxedAddress`, `Val`, `Error`, or `Result`,
which `soroban-gauge` does not convert from TOML yet. Wrap or test through a
helper entrypoint using supported types (`u128`/`i128`, `Address`, etc.).

### `expected an integer, got ...` / `<i64> is out of range` / `<s> is not a valid integer for this type`

The value does not match the target integer type (`u32`, `i32`, `u64`, `i64`,
`u128`, `i128`, `Timepoint`, `Duration`). For `u128` or `i128` values larger
than `i64::MAX`, write them as quoted decimal strings (for example
`"1000000000000000000"`).

### `expected a string, got ...` / `expected a bool, got ...` / `expected an array, got ...` / `expected a table, got ...`

The TOML value type does not match the parameter's Soroban type (for example
passing a number where a `String` or `Symbol` is expected, or a table instead of
an array for `Vec<T>`). See the type mapping in
[gauge-toml.md](gauge-toml.md#arguments).

### `<s> is not a valid Symbol` / `string too long` / `bytes too long`

- `Symbol` values must be valid Soroban symbols (up to 32 characters from
  `a-zA-Z0-9_`).
- `String` or `Bytes` exceeded the XDR size limit.

### `bad hex <s>: ...` / `expected <N> bytes, got <M>`

A `Bytes` or `BytesN<N>` argument is not valid hex (even length, `0-9a-fA-F`,
optional `0x` prefix) or has the wrong byte length for `BytesN<N>`.

### `expected a <N>-tuple, got <M> item(s)` / `duplicate map key`

- A tuple argument needs an array with the exact number of elements `<N>`.
- A `Map<K, V>` table resolved two keys to the same `ScVal` key (for example
  two aliases or integer keys that collide).

### Struct errors: `<name> is a struct: expected a table` / `<name>: missing field <field>` / `<name> has no field <extra>` / `<name> is a tuple struct: expected an array` / `<name> has <N> field(s)`

Named structs expect a TOML table with every field (`{ a = 1, b = 2 }`), while
tuple structs expect an array (`[1, 2]`) with exact field count.

### Enum and union errors: `<name> has no case <case>` / `<n> is not a case of <name> (cases: ...)` / `<name> is a union: expected "Case" or ["Case", ...]` / `<name>::<case> takes no values` / `<name>::<case> takes <N> value(s)`

- Integer enums (`#[contracttype] enum`) accept a case name string or one of the
  listed integer discriminants.
- Unions accept `"Case"` for unit variants and `["Case", val1, ...]` for tuple
  variants with the exact arity.

---

## Scenario execution and limits

### `gauge.toml sets constructor args but the contract has no constructor`

`[contract]` defines `constructor = ...`, but the wasm has no `__constructor`.
Remove the `constructor` line from `gauge.toml`.

### `<fn> is not a valid function name`

The function name could not be converted to a Soroban `Symbol` (length or
character restrictions).

### `<fn> returned an error: Error(Contract, #N)` (or `Error(Auth, ...)`, `Error(Budget, ...)`)

The contract call failed inside the Soroban host (reported with exit code 3):

- **`Error(Contract, #N)`:** The contract panicked or returned contract error
  `#N`. Make sure `setup` steps create the state the measured call expects (for
  example calling `initialize` or `mint` first).
- **`Error(Budget, ExceededLimit)`:** The call exceeded Soroban mainnet
  per-transaction CPU or memory limits. Optimize the contract or pass
  `--no-network-limits` to `soroban-gauge run` to measure anyway.
- **`setup step <N> (<fn>): ...` / `constructor: ...`:** The failure occurred
  before the measured call, during deployment or setup step `<N>`.

### `<fn> failed: ...` / `host panicked: ...`

The Soroban host aborted (for example an unchecked `unwrap()`, out-of-bounds
panic, or SDK panic). Note that `soroban-gauge` keeps the first line in `error`
and puts any remaining diagnostic lines into `error_details` in the JSON report.

### `converting <ScVal>: ...` / `converting address: ...`

The converted `ScVal` could not be turned into a host `Val` for the Soroban
test environment. Verify the argument matches the contract's `soroban-sdk`
representation.

### `<failed> of <total> scenario(s) failed`

Exit code 3 from `soroban-gauge run`: at least one scenario failed during
constructor, setup, or execution. Check the failure lines printed below the
table (or `error` / `error_details` in JSON).

### `over limit: <scenario>: <metric>: <actual> > limit <limit>`

A scenario's `[scenario.limits]` ceiling was exceeded (`run` exits 1). Either
reduce resource usage or adjust the scenario's limit in `gauge.toml`.
