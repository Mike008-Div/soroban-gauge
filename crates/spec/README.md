# soroban-gauge-spec (Module 2: Spec & arguments)

Reads a contract's interface from the `contractspecv0` section of its wasm,
and converts gauge.toml argument values into `ScVal`. Never runs the contract
and does not depend on soroban-sdk.

## Public surface

- `ContractSpec::from_wasm`, `.functions()`, `.constructor()`: used by
  `soroban-gauge list`.
- `ContractSpec::args(function, toml_value, resolver)`: the argument
  conversion. Supported types are listed in `docs/gauge-toml.md`.
- `AddressResolver`: implemented by the runner, which owns what `@name` means.
- `skeleton_config`: the gauge.toml `soroban-gauge init` writes.

## Test

```sh
cargo test -p soroban-gauge-spec
```

Tests read `fixtures/counter.wasm`. Conversion tests call `value()` directly
with a spec type, so a new type can be tested without a new fixture.
