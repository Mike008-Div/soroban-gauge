# Using soroban-gauge with soroban-forge projects

[soroban-forge](https://github.com/soroban-forge-labs/soroban-forge) scaffolds
new Soroban contract projects and generates GitHub Actions workflows with
`soroban-forge ci-init`. The two tools are completely independent and share no
code — you can add `soroban-gauge` resource budgets alongside your existing
workflows in a few minutes.

## 1. Build the contract and generate `gauge.toml`

Inside a project created with `soroban-forge new` (for example `my-token`):

```sh
cd my-token
cargo test
cargo build --target wasm32v1-none --release
```

`soroban-forge` templates name the compiled wasm after the crate in
`target/wasm32v1-none/release/<crate_name>.wasm` (underscores in place of
hyphens, so `my-token` produces `my_token.wasm`).

Generate a starting `gauge.toml`:

```sh
soroban-gauge init target/wasm32v1-none/release/my_token.wasm
```

Fill in the generated placeholder arguments in `gauge.toml` (and add any `setup`
steps your calls need), then verify the config without executing anything and
take a first measurement:

```sh
soroban-gauge check
soroban-gauge run
```

## 2. Add the `gauge.yml` workflow next to `ci-init`

`soroban-forge ci-init --provider github` writes:

- `.github/workflows/build-test.yml` (`cargo test`, `cargo build --target wasm32v1-none --release`, `cargo fmt`, `cargo clippy`)
- `.github/workflows/contract-size.yml` (byte-size cap against `main`)

Because `build-test.yml` already runs tests and lints, and `contract-size.yml`
checks the raw wasm size, add a separate `.github/workflows/gauge.yml` right next
to them so you can track per-function CPU, memory, reads/writes, rent, and fees
without editing the forge-generated workflows (keeping `soroban-forge ci-init --remove`
and upgrades clean):

```yaml
name: gauge

on:
  pull_request:
  push:
    branches: [main]

permissions:
  contents: read

concurrency:
  group: gauge-${{ github.ref }}
  cancel-in-progress: true

jobs:
  measure:
    name: "soroban-gauge: measure and diff"
    runs-on: ubuntu-latest
    timeout-minutes: 30
    env:
      CONFIG: gauge.toml
      WASM: target/wasm32v1-none/release/my_token.wasm
    steps:
      - uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
        with:
          fetch-depth: 0
          persist-credentials: false

      - name: Install Rust
        uses: dtolnay/rust-toolchain@4cda84d5c5c54efe2404f9d843567869ab1699d4 # stable
        with:
          targets: wasm32v1-none

      - uses: Swatinem/rust-cache@e18b497796c12c097a38f9edb9d0641fb99eee32 # v2

      - name: Install soroban-gauge
        run: cargo install --git https://github.com/soroban-forge-labs/soroban-gauge --locked

      - name: Build contract (PR branch)
        run: cargo build --target wasm32v1-none --release --locked

      - name: Measure this commit
        run: soroban-gauge run -c "$CONFIG" --wasm "$WASM" -o head.json -f markdown >> "$GITHUB_STEP_SUMMARY"

      - name: Build and measure base
        if: github.event_name == 'pull_request'
        env:
          BASE_SHA: ${{ github.event.pull_request.base.sha }}
        run: |
          git worktree add --detach /tmp/base "$BASE_SHA"
          (cd /tmp/base && cargo build --target wasm32v1-none --release --locked)
          # Measure base with the PR's gauge.toml so new scenarios show up as new.
          soroban-gauge run -c "$CONFIG" --wasm "/tmp/base/$WASM" -o base.json -f json > /dev/null || true
          git worktree remove /tmp/base

      - name: Diff against base
        if: github.event_name == 'pull_request'
        run: |
          if [ ! -f base.json ]; then
            echo "No base measurement." >> "$GITHUB_STEP_SUMMARY"
            exit 0
          fi
          set +e
          soroban-gauge diff base.json head.json -c "$CONFIG" -f markdown > diff.md
          code=$?
          cat diff.md >> "$GITHUB_STEP_SUMMARY"
          cat diff.md
          exit "$code"
```

## 3. Workspace projects

If you scaffolded a multi-contract workspace with `soroban-forge new --workspace`,
list each contract as a `[[contract]]` block in a single root `gauge.toml`
(see [gauge-toml.md](gauge-toml.md#several-contracts)) and build the workspace
before running `soroban-gauge run` without `--wasm`:

```sh
cargo build --target wasm32v1-none --release --workspace --locked
soroban-gauge run
```

See [ci.md](ci.md) for committed-baseline options, GitLab CI, and CircleCI.
