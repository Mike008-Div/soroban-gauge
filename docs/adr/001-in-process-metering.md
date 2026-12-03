# 001: Measure in an in-process host, not by RPC simulation

- Status: Accepted
- Date: 2026-12-03

## Context

There are two ways to learn what a Soroban call costs: simulate a
transaction against an RPC node (`simulateTransaction`), or run the call in
the Soroban host in-process, as soroban-sdk's `testutils` do, and read the
metered resources (`env.cost_estimate()`).

## Decision

Run in-process with soroban-sdk's test host, one pinned SDK version per
soroban-gauge release.

## Consequences

- Deterministic: identical wasm + identical SDK gives identical instruction
  counts, so a baseline can be diffed exactly and a 0% budget is meaningful.
- Offline and free: no RPC, no funded account, no deployment. Works in any CI.
- Auth is mocked, so signature verification is not counted, and fees use a
  snapshot of mainnet settings (docs/accuracy.md).
- Results depend on the SDK version: reports record it, `diff` warns on a
  mismatch, and bumping the SDK means regenerating baselines.
- An optional RPC cross-check (simulate the same scenario against testnet) is
  a possible later addition and does not change this decision.
