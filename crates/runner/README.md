# soroban-gauge-runner (Module 3: Runner)

The only crate that runs contracts. For each scenario it creates a fresh
soroban-sdk test `Env`, registers the wasm with its constructor arguments,
runs the `setup` steps and then the measured call, and reads
`env.cost_estimate()`.

## Public surface

- `run(config, wasm, options) -> Report`
- `RunOptions { filter, no_network_limits }`
- `check_limits(limits, resources, fee)`
- `SDK_VERSION`: must match the pinned soroban-sdk in the workspace
  Cargo.toml (a test checks it).

Address literals (`@name`, `@self`, strkeys) are resolved in `accounts.rs`.

## Test

```sh
cargo test -p soroban-gauge-runner
```

Never assert exact instruction counts: they change with soroban-sdk. Assert
relationships (see `src/tests.rs`).
