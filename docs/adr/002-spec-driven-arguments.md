# 002: Arguments by name, converted with the contract spec

- Status: Accepted
- Date: 2026-12-03

## Context

Scenarios need argument values. Options: make users write XDR or typed
literals (`"u32:5"`), or read the parameter types from the wasm's
`contractspecv0` section and convert plain TOML values.

## Decision

Read the spec (`soroban-spec`) and convert TOML values to `ScVal` according to
each parameter's type, by parameter name or position. Addresses are symbolic
(`@alice`), resolved by the runner.

## Consequences

- gauge.toml reads like the function signature, and `init` can generate it.
- A renamed parameter breaks the config loudly, which is the right failure.
- The spec crate needs a case for every spec type. Unsupported ones (U256,
  I256, MuxedAddress, Val) return an error naming the type until added.
- The spec crate uses `stellar-xdr` at exactly the version soroban-sdk uses,
  so the values pass to the host without conversion. Bumping the SDK bumps
  both.
