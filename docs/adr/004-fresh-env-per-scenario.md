# 004: A fresh host per scenario

- Status: Accepted
- Date: 2026-12-03

## Context

Scenarios could share one host (cheaper, and state flows from one to the
next) or each get their own.

## Decision

Each scenario creates its own `Env`, registers the contract and runs its own
`setup` steps.

## Consequences

- Scenarios are independent: reordering, filtering (`--filter`) or deleting
  one never changes another's numbers.
- The state a measured call depends on is written next to it in `setup`,
  so the config documents it.
- Setup is repeated per scenario. Measuring stays fast (the example's five
  scenarios run in well under a second), but a scenario needing a lot of state
  repeats that work. Shared named fixtures are a possible later addition.
