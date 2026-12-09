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

## GitHub Actions

This repository's [`.github/workflows/gauge.yml`](../.github/workflows/gauge.yml)
does exactly this for `examples/counter`. To use it for your contract, change
`CONTRACT_DIR` (or `CONFIG` and `WASM`) and keep the rest.

## GitLab CI

Add a job to `.gitlab-ci.yml` that builds the merge request and its target branch
in a detached worktree, measures both with the PR's `gauge.toml`, and exits with
the `diff` exit code:

```yaml
stages:
  - gauge

soroban-gauge:
  stage: gauge
  image: rust:1.91
  rules:
    - if: $CI_PIPELINE_SOURCE == "merge_request_event"
  variables:
    CONFIG: gauge.toml
    WASM: target/wasm32v1-none/release/my_contract.wasm
    CARGO_HOME: $CI_PROJECT_DIR/.cargo
  cache:
    key: gauge-${CI_COMMIT_REF_SLUG}
    paths:
      - .cargo/bin/
      - .cargo/registry/
      - target/
  before_script:
    - rustup target add wasm32v1-none
    - command -v soroban-gauge >/dev/null 2>&1 || cargo install --git https://github.com/soroban-forge-labs/soroban-gauge --locked
  script:
    - cargo build --target wasm32v1-none --release --locked
    - soroban-gauge run -c "$CONFIG" --wasm "$WASM" -o head.json -f json > /dev/null
    - git fetch origin "$CI_MERGE_REQUEST_TARGET_BRANCH_NAME"
    - git worktree add --detach /tmp/base "origin/$CI_MERGE_REQUEST_TARGET_BRANCH_NAME"
    - (cd /tmp/base && cargo build --target wasm32v1-none --release --locked)
    - soroban-gauge run -c "$CONFIG" --wasm "/tmp/base/$WASM" -o base.json -f json > /dev/null || true
    - git worktree remove /tmp/base
    - set +e
    - soroban-gauge diff base.json head.json -c "$CONFIG" -f markdown > diff.md
    - code=$?
    - cat diff.md
    - exit "$code"
  artifacts:
    when: always
    paths:
      - base.json
      - head.json
      - diff.md
```

## CircleCI

Add a `gauge` job to `.circleci/config.yml` using the same pattern:

```yaml
version: 2.1

jobs:
  gauge:
    docker:
      - image: rust:1.91
    environment:
      CONFIG: gauge.toml
      WASM: target/wasm32v1-none/release/my_contract.wasm
    steps:
      - checkout
      - restore_cache:
          keys:
            - gauge-v1-{{ checksum "Cargo.lock" }}
            - gauge-v1-
      - run:
          name: Install wasm target and soroban-gauge
          command: |
            rustup target add wasm32v1-none
            command -v soroban-gauge >/dev/null 2>&1 || cargo install --git https://github.com/soroban-forge-labs/soroban-gauge --locked
      - run:
          name: Build and measure head
          command: |
            cargo build --target wasm32v1-none --release --locked
            soroban-gauge run -c "$CONFIG" --wasm "$WASM" -o head.json -f json > /dev/null
      - run:
          name: Build and measure base
          command: |
            base_branch="${CIRCLE_PR_TARGET_BRANCH:-main}"
            git fetch origin "$base_branch"
            git worktree add --detach /tmp/base "origin/$base_branch"
            (cd /tmp/base && cargo build --target wasm32v1-none --release --locked)
            soroban-gauge run -c "$CONFIG" --wasm "/tmp/base/$WASM" -o base.json -f json > /dev/null || true
            git worktree remove /tmp/base
      - run:
          name: Diff against base
          command: |
            set +e
            soroban-gauge diff base.json head.json -c "$CONFIG" -f markdown > diff.md
            code=$?
            cat diff.md
            exit "$code"
      - save_cache:
          key: gauge-v1-{{ checksum "Cargo.lock" }}
          paths:
            - ~/.cargo/bin
            - ~/.cargo/registry
            - target
      - store_artifacts:
          path: diff.md
      - store_artifacts:
          path: base.json
      - store_artifacts:
          path: head.json

workflows:
  gauge:
    jobs:
      - gauge
```

## Committed baselines

If building the base branch in CI is too slow, commit a baseline instead:

```sh
soroban-gauge run -o gauge-baseline.json
git add gauge-baseline.json
```

and diff against it in CI. Regenerate it in any PR that intentionally changes
costs, so the reviewer sees the new numbers in the diff.
