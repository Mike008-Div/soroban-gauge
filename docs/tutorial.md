# Tutorial: measuring a token contract

This walkthrough goes from an empty Soroban token project to a CI cost budget
that fails a build when a change makes a function more expensive.

Prerequisites: Rust 1.91+, the `wasm32v1-none` target,
[`stellar-cli`](https://developers.stellar.org/docs/tools/cli),
[`soroban-forge`](https://github.com/soroban-forge-labs/soroban-forge), and
`soroban-gauge` (see [the README](../README.md#install)).

## 1. Create and build the token contract

Scaffold a SEP-41 token project with `soroban-forge` and build its wasm:

```sh
soroban-forge new my-token --template token -y
cd my-token
stellar contract build
```

```console
==> running new
created `my-token` from template `token` at ./my-token

next steps:
  cd my-token
  cargo test                      # run the template's unit tests
  stellar contract build          # build the deployable wasm
  soroban-forge test-init         # add a generated test harness
  soroban-forge ci-init           # add GitHub Actions workflows
```

## 2. Inspect the interface and generate `gauge.toml`

`soroban-gauge list` shows every function and parameter type from the wasm:

```console
$ soroban-gauge list target/wasm32v1-none/release/my_token.wasm
constructor(admin: Address, decimals: u32, name: String, symbol: String)
burn(from: Address, amount: i128)
mint(to: Address, amount: i128)
name() -> String
admin() -> Address
symbol() -> String
approve(from: Address, spender: Address, amount: i128, expiration_ledger: u32)
balance(id: Address) -> i128
decimals() -> u32
transfer(from: Address, to: MuxedAddress, amount: i128)
allowance(from: Address, spender: Address) -> i128
burn_from(spender: Address, from: Address, amount: i128)
transfer_from(spender: Address, from: Address, to: Address, amount: i128)
```

Generate a starting `gauge.toml`:

```console
$ soroban-gauge init target/wasm32v1-none/release/my_token.wasm
wrote gauge.toml with 12 scenario(s); edit the arguments, then run `soroban-gauge run -c gauge.toml`
```

## 3. Replace placeholder arguments and add `setup` steps

`init` fills placeholders (`"text"`, `1`, `"@from"`, and `"TODO"` for
unsupported types such as `MuxedAddress` on `transfer`). Edit `gauge.toml` so:

- `[contract]` passes realistic constructor arguments (`admin = "@admin"`,
  `decimals = 7`, `name = "My Token"`, `symbol = "MYT"`).
- `[budget]` sets a 2% ceiling and forbids unexpected storage growth
  (`write_bytes = 0.0`).
- Scenarios that spend or read balances or allowances run `mint` (and `approve`)
  first in `setup = [...]`, which executes unmeasured before the target call.
- `transfer` is left out for now because `MuxedAddress` arguments are not
  supported yet (see [gauge-toml.md](gauge-toml.md#arguments)).

```toml
[contract]
wasm = "target/wasm32v1-none/release/my_token.wasm"
constructor = { admin = "@admin", decimals = 7, name = "My Token", symbol = "MYT" }

[budget]
max_increase_pct = 2.0

[budget.metrics]
write_bytes = 0.0

[[scenario]]
name = "mint"
fn = "mint"
args = { to = "@alice", amount = "10000000" }

[[scenario]]
name = "approve"
fn = "approve"
args = { from = "@alice", spender = "@bob", amount = "5000000", expiration_ledger = 1000 }

[[scenario]]
name = "transfer_from"
fn = "transfer_from"
args = { spender = "@bob", from = "@alice", to = "@carol", amount = "2500000" }
setup = [
  { fn = "mint", args = { to = "@alice", amount = "10000000" } },
  { fn = "approve", args = { from = "@alice", spender = "@bob", amount = "5000000", expiration_ledger = 1000 } },
]

[[scenario]]
name = "burn"
fn = "burn"
args = { from = "@alice", amount = "1000000" }
setup = [
  { fn = "mint", args = { to = "@alice", amount = "10000000" } },
]

[[scenario]]
name = "burn_from"
fn = "burn_from"
args = { spender = "@bob", from = "@alice", amount = "1000000" }
setup = [
  { fn = "mint", args = { to = "@alice", amount = "10000000" } },
  { fn = "approve", args = { from = "@alice", spender = "@bob", amount = "5000000", expiration_ledger = 1000 } },
]

[[scenario]]
name = "balance"
fn = "balance"
args = { id = "@alice" }
setup = [
  { fn = "mint", args = { to = "@alice", amount = "10000000" } },
]

[[scenario]]
name = "allowance"
fn = "allowance"
args = { from = "@alice", spender = "@bob" }
setup = [
  { fn = "approve", args = { from = "@alice", spender = "@bob", amount = "5000000", expiration_ledger = 1000 } },
]
```

Validate the arguments without executing anything, then run and save a baseline:

```console
$ soroban-gauge check
gauge.toml: ok (7 scenario(s))

$ soroban-gauge run -o base.json
scenario       instructions  mem bytes  entries read  writes  write bytes  events bytes  fee (stroops)
mint                442,581  1,232,512             5       2          216           164      2,926,173
approve             431,758  1,233,655             5       2          364           188      2,207,817
transfer_from       607,135  1,246,450             7       4          652           168      2,934,807
burn                441,174  1,232,424             5       2          216           124      2,203,435
burn_from           547,952  1,241,361             6       3          508           124      2,207,823
balance             380,897  1,226,884             3       0            0             0            267
allowance           380,738  1,227,773             3       0            0             0            267

entries read = disk + in-memory ledger entries; only disk reads are charged
wasm 17,023 bytes, sha256 2d5beddc255c…, soroban-sdk 29.0.1
```

Commit `gauge.toml` and `base.json` (or measure the base branch in CI; see
[ci.md](ci.md)):

```sh
git add gauge.toml base.json
git commit -m "chore: add soroban-gauge config and baseline"
```

## 4. Break the budget on purpose

Suppose a change in `src/lib.rs` accidentally writes an extra temporary entry
inside `transfer_from`:

```rust
env.storage().temporary().set(&symbol_short!("last_from"), &from);
```

Rebuild, measure into `head.json`, and diff against `base.json`:

```console
$ stellar contract build
$ soroban-gauge run -o head.json -q
$ soroban-gauge diff base.json head.json -c gauge.toml
scenario                            metric         base         head    change  budget         result
transfer_from                    fee_total    2,934,807    2,941,527    +0.23%    2.0%  within budget
transfer_from                 instructions      607,135      619,764    +2.08%    2.0%    over budget
transfer_from                    mem_bytes    1,246,450    1,249,245    +0.22%    2.0%  within budget
transfer_from          memory_read_entries            7            8   +14.29%    2.0%    over budget
transfer_from                write_entries            4            5   +25.00%    2.0%    over budget
transfer_from                  write_bytes          652          768   +17.79%    0.0%    over budget
transfer_from  temporary_rent_ledger_bytes  454,463,928  454,465,668   +<0.01%    2.0%  within budget
transfer_from   temporary_entry_rent_bumps            1            2  +100.00%    2.0%    over budget

5 metric(s) over budget.
error: 5 budget violation(s)
```

`soroban-gauge diff` exits with code `1`, failing CI before the regression
merges. Revert the extra write and run the diff again to confirm `No changes.`
with exit code `0`.

## Next steps

- Put this check into CI: [ci.md](ci.md).
- Understand what the numbers mean: [metrics.md](metrics.md) and
  [accuracy.md](accuracy.md).
