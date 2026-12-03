# Running soroban-gauge in CI

The goal: every pull request shows how it changed the cost of each scenario,
and fails when a change goes over budget.

## The pattern

1. Build the contract on the PR's commit and on the base branch.
2. `soroban-gauge run -o head.json` and `-o base.json` with the same
   gauge.toml (from the PR, so new scenarios show up as "new").
3. `soroban-gauge diff base.json head.json -c gauge.toml -f markdown`,
   appended to `$GITHUB_STEP_SUMMARY`.
4. The diff's exit code (1 on regression) fails the job.

Measuring the base in the same job, instead of committing a baseline file,
means the baseline is never stale and never needs a follow-up commit.

## Example

This repository's [`.github/workflows/gauge.yml`](../.github/workflows/gauge.yml)
does exactly this for `examples/counter`. To use it for your contract, change
`CONTRACT_DIR` and keep the rest.

## Committed baselines

If building the base branch in CI is too slow, commit a baseline instead:

```sh
soroban-gauge run -o gauge-baseline.json
git add gauge-baseline.json
```

and diff against it in CI. Regenerate it in any PR that intentionally changes
costs, so the reviewer sees the new numbers in the diff.
