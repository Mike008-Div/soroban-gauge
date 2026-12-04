# Issues

165 scoped issues (round one #7–#71, round two #73–#172), grouped by module and tagged **trivial** / **medium** /
**high** by implementation effort, not by importance.

Every issue says what is true today, what to change, and how you know it is
done. They are grounded in code that exists: where an issue names a function or
a file, it is a real one in this repository.

**All of them are filed as [GitHub issues](https://github.com/soroban-forge-labs/soroban-gauge/issues), and the numbers
match.** Issue #10 here is issue #10 on GitHub. This file is the readable index;
GitHub is where claiming, assignment and discussion happen. Labels there mirror
this file: `module:core` … `module:dx` and `trivial` / `medium` / `high`.

## Where to start

New here? These need one file each and have an obvious finished state: [#7](https://github.com/soroban-forge-labs/soroban-gauge/issues/7), [#15](https://github.com/soroban-forge-labs/soroban-gauge/issues/15), [#23](https://github.com/soroban-forge-labs/soroban-gauge/issues/23), [#24](https://github.com/soroban-forge-labs/soroban-gauge/issues/24), [#30](https://github.com/soroban-forge-labs/soroban-gauge/issues/30), [#44](https://github.com/soroban-forge-labs/soroban-gauge/issues/44), [#48](https://github.com/soroban-forge-labs/soroban-gauge/issues/48), [#53](https://github.com/soroban-forge-labs/soroban-gauge/issues/53), [#57](https://github.com/soroban-forge-labs/soroban-gauge/issues/57), [#70](https://github.com/soroban-forge-labs/soroban-gauge/issues/70). The [`good first issue`](https://github.com/soroban-forge-labs/soroban-gauge/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) label has the rest.

Want to move the needle most? **#31** (real signatures instead of mocked auth) and
**#33** (dependency contracts) are the two real ceilings on what soroban-gauge can
measure. **#62** (an example with richer argument types) is the biggest test gap.

| Module | Issues | trivial | medium | high |
|---|---|---|---|---|
| Module 1 — Core & CLI (`crates/core, src/main.rs`) | 7–18 | 4 | 6 | 2 |
| Module 2 — Spec & arguments (`crates/spec`) | 19–30 | 7 | 4 | 1 |
| Module 3 — Runner (`crates/runner`) | 31–42 | 1 | 7 | 4 |
| Module 4 — Report (`crates/report`) | 43–52 | 7 | 3 | 0 |
| Module 5 — Diff & budgets (`crates/diff`) | 53–61 | 4 | 4 | 1 |
| Module 6 — DX, CI & docs (`docs/, examples/, fixtures/, .github/`) | 62–71 | 4 | 6 | 0 |
| **Total** | **65** | **27** | **30** | **8** |

**Claim before you start.** Comment on the GitHub issue and wait to be assigned:
several issues overlap, and each one says so where it does.

---

## Module 1 — Core & CLI (`crates/core, src/main.rs`)

### 7. Print the soroban-sdk version in `--version` — `trivial`

`soroban-gauge --version` prints only the gauge version (clap's `version` attribute in `src/main.rs`). The numbers it produces depend just as much on the soroban-sdk cost model, recorded as `SDK_VERSION` in `crates/runner/src/lib.rs`.

Add a `long_version` that prints both, e.g. `0.1.0 (soroban-sdk 29.0.1, report format 1)`. Take the values from `SDK_VERSION` and `REPORT_FORMAT_VERSION` rather than repeating them.

**Done when:** `soroban-gauge --version` shows both versions and a CLI test in `tests/cli.rs` asserts it.

[GitHub issue #7](https://github.com/soroban-forge-labs/soroban-gauge/issues/7)

### 8. Find gauge.toml in parent directories — `medium`

`run` reads `gauge.toml` from the current directory only (`DEFAULT_CONFIG_FILE` in `crates/core/src/config.rs`), so running from `src/` or a subdirectory fails with a file-not-found error.

When `--config` is not given, search upward from the working directory, stopping at the filesystem root or at a directory containing `.git`. Relative `wasm` paths already resolve against the config file's directory (`GaugeConfig::wasm_path`), so they keep working.

**Done when:** `cd examples/counter/src && soroban-gauge run` finds `../gauge.toml`. Tested in `tests/cli.rs` with a temp directory tree.

[GitHub issue #8](https://github.com/soroban-forge-labs/soroban-gauge/issues/8)

### 9. Suggest the closest key for unknown gauge.toml keys — `medium`

Every config struct uses `deny_unknown_fields`, so `wsam = ...` fails. That is intended, but the message is the raw TOML error (`unknown field wsam, expected one of ...`) with no hint.

Catch the unknown-field error in `GaugeConfig::parse` and add `did you mean \`wasm\`?` using edit distance against the expected fields. No new dependency: a small Levenshtein function is enough.

**Done when:** A config with `wsam` fails with a message containing `did you mean \`wasm\``. Unit test in `config.rs`.

[GitHub issue #9](https://github.com/soroban-forge-labs/soroban-gauge/issues/9)

### 10. Measure several contracts from one gauge.toml — `high`

`GaugeConfig` has exactly one `[contract]`. A repository with three contracts needs three config files and three reports.

Allow `[[contract]]` entries with a `name`, and a `contract = "name"` key on each scenario (optional when there is only one contract). Keep the single-`[contract]` form valid. Scenario names stay unique across the file so `diff` keeps matching by name.

**Done when:** One file measures two contracts, existing configs still parse, and docs/gauge-toml.md documents both forms. Overlaps #33 (dependency contracts): agree on the shape there first.

[GitHub issue #10](https://github.com/soroban-forge-labs/soroban-gauge/issues/10)

### 11. Add `soroban-gauge check` to validate a config without running it — `medium`

The only way to find a wrong argument name or type is `run`, which also executes every scenario.

Add `check [-c gauge.toml]`: load the config, read the spec from the wasm, and convert every constructor, setup and scenario argument with `ContractSpec::args` using a resolver that accepts any `@name`. Report every problem, not just the first.

**Done when:** `check` exits 0 on `examples/counter/gauge.toml` and exits 2 listing all errors on a config with two bad scenarios. Tests in `tests/cli.rs`.

[GitHub issue #11](https://github.com/soroban-forge-labs/soroban-gauge/issues/11)

### 12. Add a `--quiet` flag to `run` and `diff` — `trivial`

`run` always prints the full table, and `diff` always prints every change. In CI, often only the exit code and the final summary line matter.

Add a global `-q/--quiet` flag that suppresses the table and prints only errors and the summary line. Output written with `-o` is unaffected.

**Done when:** `run -q` prints nothing on success; `diff -q` prints only `N metric(s) over budget.`. Tests in `tests/cli.rs`.

[GitHub issue #12](https://github.com/soroban-forge-labs/soroban-gauge/issues/12)

### 13. Generate shell completions — `trivial`

There is no way to get tab completion for subcommands and flags.

Add `soroban-gauge completions <bash|zsh|fish|powershell>` using `clap_complete`, and document it in the README install section.

**Done when:** `soroban-gauge completions zsh` prints a completion script; a test checks each shell produces non-empty output.

[GitHub issue #13](https://github.com/soroban-forge-labs/soroban-gauge/issues/13)

### 14. Environment variable substitution in gauge.toml — `medium`

Paths and addresses are literal. CI setups that build to a different target directory, or measure against a known deployed address, have to rewrite the file.

Expand `${VAR}` and `${VAR:-default}` in string values after parsing (not in the raw text, so TOML syntax cannot be injected). An unset variable without a default is a config error naming it.

**Done when:** `wasm = "${WASM:-target/x.wasm}"` works both with and without `WASM` set. Unit tests in `config.rs`; documented in docs/gauge-toml.md.

[GitHub issue #14](https://github.com/soroban-forge-labs/soroban-gauge/issues/14)

### 15. Hint at `stellar contract build` when the wasm is missing — `trivial`

A missing wasm gives `reading target/.../x.wasm: No such file or directory (os error 2)`. New users have usually just not built the contract yet.

When the wasm path does not exist, add a second line: `build it first with \`stellar contract build\`, or pass --wasm`. Keep exit code 2.

**Done when:** The hint appears for a missing wasm and not for other I/O errors. CLI test.

[GitHub issue #15](https://github.com/soroban-forge-labs/soroban-gauge/issues/15)

### 16. Publish a JSON Schema for gauge.toml — `medium`

Editors cannot autocomplete or validate gauge.toml.

Derive a JSON Schema from the config types (`schemars`), commit it as `docs/gauge.schema.json`, and add a test that fails when the committed schema is out of date. Document using it with Taplo / Even Better TOML.

**Done when:** The schema validates `examples/counter/gauge.toml`, and the up-to-date test fails when a field is added without regenerating.

[GitHub issue #16](https://github.com/soroban-forge-labs/soroban-gauge/issues/16)

### 17. Tag scenarios and filter by tag — `medium`

`--filter` matches on name substrings only (`RunOptions::filter` in the runner). Grouping scenarios ("storage-heavy", "admin") means encoding the group into every name.

Add `tags = ["..."]` to `Scenario` and a repeatable `--tag` flag to `run` that keeps scenarios having any of the given tags. Filtering stays in the runner next to `filter`.

**Done when:** `run --tag storage` runs only tagged scenarios; docs updated; tests in core and runner.

[GitHub issue #17](https://github.com/soroban-forge-labs/soroban-gauge/issues/17)

### 18. Run every gauge.toml in a workspace — `high`

Each config is run separately; a monorepo needs a loop in CI and gets several reports.

Add `run --all [dir]`: find every `gauge.toml` under `dir` (skipping `target/`), run each, and print one table grouped by config. Decide (and record in an ADR) how the combined JSON report looks so `diff` can compare two combined reports.

**Done when:** `run --all .` in a tree with two configs measures both; an ADR describes the combined report; `diff` handles it.

[GitHub issue #18](https://github.com/soroban-forge-labs/soroban-gauge/issues/18)

---

## Module 2 — Spec & arguments (`crates/spec`)

### 19. Support U256 and I256 arguments — `medium`

`convert::value` returns `arguments of type U256 are not supported yet` for 256-bit integers (`crates/spec/src/convert.rs`).

Parse decimal strings (and `0x` hex) into `UInt256Parts` / `Int256Parts` (hi_hi, hi_lo, lo_hi, lo_lo). No big-integer dependency is needed if you parse hex directly and do decimal by repeated multiply-add on four u64 limbs.

**Done when:** Round-trip tests for 0, 1, 2^64, 2^128, 2^255-1 (and the I256 minimum) against hand-computed parts.

[GitHub issue #19](https://github.com/soroban-forge-labs/soroban-gauge/issues/19)

### 20. Support MuxedAddress arguments — `medium`

`MuxedAddress` parameters are rejected as unsupported.

Accept an `M...` strkey, and `@name:<id>` meaning the generated account `@name` muxed with id `<id>`. The resolver trait will need a muxed variant; keep `@name` resolution in the runner.

**Done when:** A test converts both forms. Verify the ScVal encoding for muxed addresses against the stellar-xdr version in Cargo.lock and say how you verified it in the PR.

[GitHub issue #20](https://github.com/soroban-forge-labs/soroban-gauge/issues/20)

### 21. Test and document non-string map keys — `trivial`

`convert::key` turns a TOML table key into the map's key type, special-casing only `bool`. Integer and Address keys go through `value()` as strings. That should work, but nothing tests it.

Add tests for `Map<u32, _>`, `Map<Address, _>` (with `@alice` keys) and `Map<Symbol, _>`, and add an example to docs/gauge-toml.md.

**Done when:** Three new tests pass and the docs show a `Map<Address, i128>` example.

[GitHub issue #21](https://github.com/soroban-forge-labs/soroban-gauge/issues/21)

### 22. Read large arguments from a file — `medium`

Arguments live inline in gauge.toml. A `Vec` of 500 items or a big struct makes the file unreadable.

Allow `args_file = "args/batch.json"` (JSON, same shapes as inline TOML) on scenarios and setup steps, mutually exclusive with `args`. Resolve the path relative to the config file. Convert JSON to `toml::Value` (or generalise the converter) so the type rules stay identical.

**Done when:** A scenario using `args_file` measures the same as the inline equivalent. Needs a small change in core's `Scenario`/`Step` too: say so in the PR.

[GitHub issue #22](https://github.com/soroban-forge-labs/soroban-gauge/issues/22)

### 23. Add `list --json` — `trivial`

`soroban-gauge list` prints signatures for humans only. Tooling (editor plugins, scripts generating configs) has to parse text.

Derive `Serialize` for `Function` and `Param` and add `--json` to `list`, printing `{ "constructor": ..., "functions": [...] }`.

**Done when:** `list --json fixtures/counter.wasm | jq '.functions[].name'` lists the functions. CLI test.

[GitHub issue #23](https://github.com/soroban-forge-labs/soroban-gauge/issues/23)

### 24. Show function docs in `list` — `trivial`

`ContractSpec::functions()` reads each function's doc comment into `Function.doc`, but `list` never prints it. The counter's `increment` has a doc comment that is invisible.

Print the first line of the doc under each signature, indented. Add `--no-docs` to turn it off.

**Done when:** `list fixtures/counter.wasm` shows `Adds \`by\` to \`user\`'s counter...` under `increment`. CLI test.

[GitHub issue #24](https://github.com/soroban-forge-labs/soroban-gauge/issues/24)

### 25. `init`: leave out Option parameters — `trivial`

`skeleton::placeholder` writes a value for `Option<T>` parameters as if they were required, so generated configs always pass `Some`.

Leave Option parameters out of the generated `args` table (the converter already treats a missing Option as `None`) and add a TOML comment listing them, e.g. `# optional: memo (Option<String>)`.

**Done when:** Skeleton test for a spec with an Option parameter; the generated file still parses and runs.

[GitHub issue #25](https://github.com/soroban-forge-labs/soroban-gauge/issues/25)

### 26. `init`: valid placeholders for unions and maps — `trivial`

`skeleton::placeholder` writes `"TODO"` for union types and `{}` for maps. `"TODO"` fails at run time with `has no case TODO`.

For a union, use its first case: `"Case"` for a unit case, `["Case", <placeholders>]` for a tuple case. For a map, emit one example entry using placeholders for key and value.

**Done when:** A unit test builds a spec with a union and a map parameter (construct the `ScSpecEntry` values in the test; no new fixture needed) and checks the skeleton converts without errors.

[GitHub issue #26](https://github.com/soroban-forge-labs/soroban-gauge/issues/26)

### 27. Clear error for a wasm with no contract spec — `trivial`

A wasm without a `contractspecv0` section (not a Soroban contract, or a stripped one) gives the raw `reading contract spec from wasm: ...` error from soroban-spec.

Detect the missing section and say so: `no contractspecv0 section: is this a Soroban contract built with stellar contract build?`.

**Done when:** Test with a minimal valid wasm module (8-byte header) asserting the new message.

[GitHub issue #27](https://github.com/soroban-forge-labs/soroban-gauge/issues/27)

### 28. Use a setup step's return value as an argument — `high`

Setup steps' return values are discarded (`invoke` in `crates/runner/src/lib.rs` returns `()`). Contracts that return ids (`create_plan` -> `plan_id`) force scenarios to guess the id.

Allow `"$setup.N"` (the return value of setup step N, 1-based) wherever an argument is expected. The runner keeps return values as `ScVal`; the converter accepts a pre-built `ScVal` when the literal matches and checks it against the parameter type.

**Done when:** A scenario passes the id returned by its first setup step. Touches spec and runner: coordinate with the runner owner before starting.

[GitHub issue #28](https://github.com/soroban-forge-labs/soroban-gauge/issues/28)

### 29. Bytes arguments from a file — `medium`

`Bytes`/`BytesN` arguments must be inline hex. Measuring an `upgrade(wasm_hash)` or a function taking a large blob means pasting kilobytes of hex.

Accept `"@file:path"` for `Bytes`/`BytesN`, reading the file relative to the config. `BytesN` still checks the length. The converter stays free of I/O by taking a file-reader callback, like `AddressResolver`.

**Done when:** A test reads a 32-byte file into `BytesN<32>`; a wrong-length file errors with both lengths.

[GitHub issue #29](https://github.com/soroban-forge-labs/soroban-gauge/issues/29)

### 30. Explain invalid Symbol values — `trivial`

An invalid Symbol (too long or with `-`) gives `\`my-sym\` is not a valid Symbol`, without saying what is valid.

Say the rule: at most 32 characters from `a-zA-Z0-9_`. Name the first offending character when there is one.

**Done when:** Unit tests for a too-long symbol and one containing `-`.

[GitHub issue #30](https://github.com/soroban-forge-labs/soroban-gauge/issues/30)

---

## Module 3 — Runner (`crates/runner`)

### 31. Measure with real signatures instead of mocked auth — `high`

Every scenario calls `env.mock_all_auths()` (`measure` in `crates/runner/src/lib.rs`), so signature verification is never counted. For account contracts and multi-party flows that is most of the cost (docs/accuracy.md).

Add `auth = "mock" | "signed"` (per scenario, default `mock`). In `signed` mode, `@name` accounts get ed25519 keys and the runner builds and signs the `SorobanAuthorizationEntry`s for the call (record the auth tree first with a mocked dry run, then sign it). Write an ADR.

**Done when:** A `signed` scenario reports more instructions than the same `mock` one, and docs/accuracy.md is updated. Research first: comment on the issue with your plan before writing code.

[GitHub issue #31](https://github.com/soroban-forge-labs/soroban-gauge/issues/31)

### 32. Set ledger time and sequence per scenario — `medium`

Scenarios run at the test host's default ledger (timestamp 0). Contracts that check time (vesting, subscriptions, expiries) cannot be measured on their time-dependent path.

Add `[scenario.ledger]` with `timestamp` and `sequence` (and the same on individual setup steps, applied before that step). Use `env.ledger().set_timestamp` / `set_sequence_number` from soroban-sdk's `testutils::Ledger`.

**Done when:** A test contract call that depends on time measures differently at two timestamps. Needs the config fields in core: mention it in the PR.

[GitHub issue #32](https://github.com/soroban-forge-labs/soroban-gauge/issues/32)

### 33. Register dependency contracts (e.g. a token) — `high`

Only the contract under test is registered. A contract that calls a token or an oracle cannot be measured on any path that makes that call.

Add `[[contract.deps]]` entries (`name`, `wasm`, optional `constructor`), registered before the main contract and addressable as `@name`. Add a fixture of a minimal token example to test it.

**Done when:** A scenario calling a function that calls the dependency succeeds and its instructions include the cross-contract call. Overlaps #10 and #34: agree on the alias syntax with them.

[GitHub issue #33](https://github.com/soroban-forge-labs/soroban-gauge/issues/33)

### 34. Stellar Asset Contract tokens in scenarios — `medium`

Many contracts take a SEP-41 token. Measuring them needs a token whose behaviour matches the network's SAC.

Add `[[contract.tokens]] name = "usdc"` which calls `env.register_stellar_asset_contract_v2`, exposes it as `@usdc`, and `mint = { "@alice" = "1000" }` to fund accounts before setup runs.

**Done when:** A scenario that transfers `@usdc` between generated accounts succeeds. Documented in docs/gauge-toml.md.

[GitHub issue #34](https://github.com/soroban-forge-labs/soroban-gauge/issues/34)

### 35. Record the return value of the measured call — `medium`

`invoke` discards the result, so a scenario that "works" but returns the wrong thing looks fine.

Add an optional `return_value` to `ScenarioResult` (additive, no format version bump) holding the result as JSON (stellar-xdr's serde form). Show it in `--format json` only.

**Done when:** The counter's `increment` scenario records `{"u32": 1}` (or the equivalent serde form). Touches core's report type: additive only.

[GitHub issue #35](https://github.com/soroban-forge-labs/soroban-gauge/issues/35)

### 36. Explain where instructions go (`--explain`) — `high`

Reports say how many instructions a call used, not on what. soroban-sdk exposes `env.cost_estimate().budget().tracker(ContractCostType)`, which is per-cost-type data that gauge throws away.

Add `run --explain <scenario>` printing the top cost types (VM instantiation, host function calls, storage, crypto...) for that scenario's measured call. Read it right after the call, before the `Env` is dropped.

**Done when:** `run --explain increment` on the example prints a ranked list whose CPU column sums to within a few percent of the reported instructions.

[GitHub issue #36](https://github.com/soroban-forge-labs/soroban-gauge/issues/36)

### 37. Make the panic-hook swap safe under parallel tests — `medium`

`run_scenario` replaces the process-wide panic hook for every scenario (`panic::take_hook` / `set_hook`). `cargo test` runs tests on several threads, so one test can restore another's hook mid-run and print a panic it meant to hide, or hide a real test panic.

Install the silent hook once per `run()` call (or behind a `std::sync::Once` with a thread-local "inside a scenario" flag that the hook checks), and never leave a different thread's panics silenced.

**Done when:** A test running two `run()` calls on separate threads keeps panic output from unrelated threads. Document the approach in a comment.

[GitHub issue #37](https://github.com/soroban-forge-labs/soroban-gauge/issues/37)

### 38. Scenarios that are expected to fail — `medium`

A scenario whose call returns an error makes `run` exit 3. Failure paths (`by = 0` -> `ZeroIncrement`) cost something too, and should be measurable.

Add `expect_error = <code>` (contract error code) to `Scenario`. When set, the call must fail with that error. Resources are still read from `cost_estimate()` after the failed call, and the scenario is `ok`; any other outcome is a failure.

**Done when:** The counter's zero-increment path can be measured, a wrong code fails, and docs/gauge-toml.md documents it. Touches core's `Scenario`.

[GitHub issue #38](https://github.com/soroban-forge-labs/soroban-gauge/issues/38)

### 39. Run scenarios in parallel — `medium`

Scenarios run one after another. Each has its own `Env` (ADR 004), so they are independent.

Run them on a thread pool (std threads with a work queue are enough; `Env` is not `Send`, so create it inside the worker). Keep report order equal to config order. Add `--jobs N` (default: number of CPUs).

**Done when:** The example's report is byte-identical with `--jobs 1` and `--jobs 8`; a test asserts it.

[GitHub issue #39](https://github.com/soroban-forge-labs/soroban-gauge/issues/39)

### 40. Say which network limit a scenario exceeded — `trivial`

When a call exceeds the mainnet per-transaction limits (enforced by default), the scenario fails with the host's raw error, which makes it hard to see it was a limit and which one.

Detect the resource-limit error and rewrite it as `exceeds mainnet limit for <resource> (<used> > <limit>); use --no-network-limits to measure anyway`.

**Done when:** A test using `increment_many` with enough users to exceed a limit gets the new message (or pick a smaller limit through an internal option so the test stays fast).

[GitHub issue #40](https://github.com/soroban-forge-labs/soroban-gauge/issues/40)

### 41. Show usage as a share of the network limit — `medium`

A reader cannot tell whether 1.2M instructions is a lot. The mainnet per-transaction limits are known (`InvocationResourceLimits::mainnet()` in soroban-sdk).

Add `limits_pct` to `ScenarioResult` (additive): each limited metric as a percentage of the mainnet limit. Show the highest one as a `% of limit` column in the table.

**Done when:** The example table shows a `% of limit` column. Touches core (report type) and report (column): coordinate.

[GitHub issue #41](https://github.com/soroban-forge-labs/soroban-gauge/issues/41)

### 42. Start scenarios from a ledger snapshot — `high`

State comes only from setup steps. Measuring against realistic state (a pool with 10k positions) would need thousands of setup calls.

Allow `[contract] snapshot = "state.json"`, loaded with `Env::from_ledger_snapshot_file`, and point scenarios at an already deployed contract id from it instead of registering the wasm.

**Done when:** A scenario runs against a snapshot produced by `stellar snapshot create`. Document how to make one. Write an ADR: this changes ADR 004's "fresh host" story.

[GitHub issue #42](https://github.com/soroban-forge-labs/soroban-gauge/issues/42)

---

## Module 4 — Report (`crates/report`)

### 43. Choose table columns with `--columns` — `medium`

The table shows a fixed set of columns (`COLUMNS` in `crates/report/src/lib.rs`). Rent metrics never show, and some users only care about instructions and fee.

Add `--columns instructions,fee_total,write_bytes` accepting any metric name (`Resources::METRICS` plus `fee_total`), with the current set as the default.

**Done when:** `run --columns instructions` prints two columns (scenario + instructions); unknown names are an error that lists the valid ones.

[GitHub issue #43](https://github.com/soroban-forge-labs/soroban-gauge/issues/43)

### 44. Show fees in XLM — `trivial`

Fees are printed in stroops. `28,658,563` is easier to judge as `2.8658563 XLM`.

Add `--fee-unit stroops|xlm` (default stroops) to `run`, formatting with 7 decimal places for XLM. JSON output stays in stroops.

**Done when:** Table and Markdown show XLM with the flag; JSON is unchanged. Tests in the report crate.

[GitHub issue #44](https://github.com/soroban-forge-labs/soroban-gauge/issues/44)

### 45. Fold failure details in Markdown output — `trivial`

Markdown output lists every failure message as a bullet. Long host errors make PR comments hard to read.

Wrap the failure and limit-violation lines in a `<details><summary>N failed</summary>` block in Markdown only.

**Done when:** Markdown for a report with failures contains `<details>`; the table format is unchanged.

[GitHub issue #45](https://github.com/soroban-forge-labs/soroban-gauge/issues/45)

### 46. CSV output — `trivial`

There is no format that drops straight into a spreadsheet.

Add `--format csv`: a header row with every metric name and fee field, one row per scenario, empty cells for failed scenarios. Quote fields containing commas or quotes.

**Done when:** `run -f csv` output parses with a CSV reader in a test, with one row per scenario.

[GitHub issue #46](https://github.com/soroban-forge-labs/soroban-gauge/issues/46)

### 47. Self-contained HTML report — `medium`

Sharing results with non-developers means pasting a terminal table.

Add `--format html`: one file with inline CSS and SVG bar charts per metric, no external assets and no JavaScript. Escape scenario names.

**Done when:** `run -f html -o -` produces a file that renders offline; a test checks scenario names are escaped (`<script>` as a name).

[GitHub issue #47](https://github.com/soroban-forge-labs/soroban-gauge/issues/47)

### 48. Sort the table with `--sort` — `trivial`

Rows are in config order. Finding the most expensive call means reading every row.

Add `--sort <metric>` (descending) to `run`; config order stays the default. Failed scenarios go last.

**Done when:** `run --sort instructions` puts `increment_many: 10 users` first on the example.

[GitHub issue #48](https://github.com/soroban-forge-labs/soroban-gauge/issues/48)

### 49. Colour terminal output — `trivial`

Over-limit and failed rows look like the others.

Colour failed rows red and over-limit rows yellow with plain ANSI codes (no dependency), only when stdout is a terminal and `NO_COLOR` is unset. Add `--color auto|always|never`.

**Done when:** `--color always` output contains the ANSI codes; piping (`| cat`) contains none. Tests use `always`/`never`.

[GitHub issue #49](https://github.com/soroban-forge-labs/soroban-gauge/issues/49)

### 50. Fee breakdown view — `trivial`

The JSON report has a per-resource fee breakdown (`Fee`), but there is no way to see it without reading the JSON.

Add `run --breakdown`, printing a second table with each `Fee` field per scenario.

**Done when:** On the example it shows `temporary_entry_rent` dominating `increment`, matching docs/metrics.md.

[GitHub issue #50](https://github.com/soroban-forge-labs/soroban-gauge/issues/50)

### 51. JUnit XML output — `medium`

CI systems that render test results (GitLab, Jenkins, Buildkite) cannot show scenarios.

Add `--format junit`: one `<testcase>` per scenario with metrics as `<property>`s. Failed scenarios become `<failure>`s, limit violations `<failure type="limit">`.

**Done when:** Output validates against the common JUnit schema in a test (check structure, no schema dependency needed).

[GitHub issue #51](https://github.com/soroban-forge-labs/soroban-gauge/issues/51)

### 52. Truncate long scenario names — `trivial`

Long scenario names push the numeric columns off narrow terminals.

Add `--width N` (default: the `COLUMNS` env var or 120) and truncate the first column with `…` so the table fits. Markdown and JSON never truncate.

**Done when:** Table output with a 200-character name fits in 120 columns; Markdown keeps the full name.

[GitHub issue #52](https://github.com/soroban-forge-labs/soroban-gauge/issues/52)

---

## Module 5 — Diff & budgets (`crates/diff`)

### 53. Show only regressions with `--only-regressions` — `trivial`

`diff` lists every changed metric. Unrelated noise such as `fee_total +0.00%` hides the over-budget lines (see the README example).

Add `--only-regressions` to print only over-budget rows (summary and notes unchanged).

**Done when:** On the README example, the flag prints just the three over-budget rows.

[GitHub issue #53](https://github.com/soroban-forge-labs/soroban-gauge/issues/53)

### 54. Ignore tiny absolute changes — `medium`

A metric that moves from 207 to 208 stroops is a 0.48% change, which is noise. With a 0% budget (`write_bytes = 0.0` in the example) any one-byte change fails.

Add `[budget.min_abs_change]` per metric (e.g. `fee_total = 100`): changes smaller than this are not listed and never fail. Validate the names like `budget.metrics`.

**Done when:** Unit tests in the diff crate; the option is documented. Touches core's `Budget`.

[GitHub issue #54](https://github.com/soroban-forge-labs/soroban-gauge/issues/54)

### 55. Per-scenario budgets — `medium`

Budgets are global (`[budget]`). One known-volatile scenario forces a looser budget for everything.

Allow `[scenario.budget]` with `max_increase_pct` and `metrics`, taking precedence over the global budget for that scenario. `compare` looks the scenario's budget up by name.

**Done when:** A scenario with its own 50% budget passes a 20% growth while the global 5% still fails another scenario. Touches core's `Scenario`.

[GitHub issue #55](https://github.com/soroban-forge-labs/soroban-gauge/issues/55)

### 56. Pair renamed scenarios — `medium`

Renaming a scenario shows it as removed plus new, so its regression is never compared.

When a removed and an added scenario have the same `fn` and identical arguments (store a hash of the converted arguments in the report: an additive field), pair them, compare them, and note `renamed from ...`.

**Done when:** A test with a renamed scenario reports changes rather than added/removed.

[GitHub issue #56](https://github.com/soroban-forge-labs/soroban-gauge/issues/56)

### 57. `--fail-on-removed` — `trivial`

Deleting a scenario silently drops it from the comparison, which is an easy way to hide a regression.

Add `--fail-on-removed`: exit 1 if any baseline scenario is missing from the new report.

**Done when:** CLI test: removing a scenario fails only with the flag.

[GitHub issue #57](https://github.com/soroban-forge-labs/soroban-gauge/issues/57)

### 58. Budget for wasm size — `medium`

Reports record `wasm.size_bytes`, but `diff` ignores it. Wasm size drives upload cost and the per-call cost of loading the contract.

Compare `wasm.size_bytes` and report it as a pseudo-scenario row `(wasm)` with metric `size_bytes`, governed by a new `budget.wasm_size_pct`.

**Done when:** A head report with a 10% larger wasm fails at the default 5% budget. Touches core's `Budget`.

[GitHub issue #58](https://github.com/soroban-forge-labs/soroban-gauge/issues/58)

### 59. Group improvements and regressions in Markdown — `trivial`

Markdown diff output is one table mixing over-budget, within-budget and improved rows.

In Markdown, render three sections: over budget, within budget, improved, each with its own table and skipped when empty.

**Done when:** Markdown for a mixed diff has the three headings in that order.

[GitHub issue #59](https://github.com/soroban-forge-labs/soroban-gauge/issues/59)

### 60. `soroban-gauge history`: trends across many reports — `high`

`diff` compares exactly two reports. There is no view of how a function's cost moved over the last 30 merges.

Add `history <report>...` (ordered, e.g. CI artifacts by date) printing, per scenario and chosen metric, the series and the overall change, in table and Markdown (an ASCII sparkline is enough).

**Done when:** `history r1.json r2.json r3.json --metric instructions` prints one row per scenario with three values.

[GitHub issue #60](https://github.com/soroban-forge-labs/soroban-gauge/issues/60)

### 61. Summary object in JSON diff output — `trivial`

`diff -f json` has the raw lists. Consumers have to count regressions and improvements themselves.

Add `summary: { regressions, improvements, within_budget, added, removed }` to the JSON output (additive).

**Done when:** A unit test checks the counts on a mixed diff.

[GitHub issue #61](https://github.com/soroban-forge-labs/soroban-gauge/issues/61)

---

## Module 6 — DX, CI & docs (`docs/, examples/, fixtures/, .github/`)

### 62. Second example contract with structs and i128 — `medium`

`examples/counter` only takes `Address`, `u32` and `Vec<Address>`, so struct, union, enum and i128 conversion is tested only in unit tests, never end to end.

Add `examples/escrow` (or similar) with a `#[contracttype]` struct argument, an enum, a union and i128 amounts, a fixture built by `scripts/build-fixtures.sh`, a `gauge.toml`, and runner tests using it.

**Done when:** `cargo test --workspace` measures every scenario in the new example; `fixtures.yml` covers the new fixture.

[GitHub issue #62](https://github.com/soroban-forge-labs/soroban-gauge/issues/62)

### 63. Release binaries for Linux, macOS and Windows — `medium`

Installing means `cargo install --git`, which compiles soroban-sdk and takes minutes in CI.

Add a `release.yml` that builds on a `v*` tag for x86_64/aarch64 Linux and macOS and x86_64 Windows, uploads archives to the GitHub release, and add `[package.metadata.binstall]` so `cargo binstall soroban-gauge` works. soroban-forge's `release.yml` is a good reference.

**Done when:** A test tag on a fork produces all archives; docs/releasing.md is updated.

[GitHub issue #63](https://github.com/soroban-forge-labs/soroban-gauge/issues/63)

### 64. Reusable GitHub Action — `medium`

Users copy `.github/workflows/gauge.yml` and edit it.

Add a composite `action.yml` at the repository root with inputs `config`, `wasm`, `base-wasm` and `fail-on-regression`, and outputs `regressions` and `report-path`. It installs a pinned soroban-gauge, runs, diffs and writes the job summary. Use it in this repo's own `gauge.yml`.

**Done when:** `gauge.yml` uses `uses: ./` and still passes; docs/ci.md shows the one-step usage. Depends on #63 for fast installs.

[GitHub issue #64](https://github.com/soroban-forge-labs/soroban-gauge/issues/64)

### 65. Sticky PR comment with the cost diff — `medium`

The diff goes to the job summary, which reviewers rarely open.

Post (and update on later pushes) one PR comment with the Markdown diff. Fork PRs have a read-only token, so do it from a separate `workflow_run` workflow that downloads the diff artifact and never checks out PR code.

**Done when:** A PR from a fork gets a comment that updates on the next push; the workflow has a comment explaining why it is safe.

[GitHub issue #65](https://github.com/soroban-forge-labs/soroban-gauge/issues/65)

### 66. Tutorial: measuring a token contract — `trivial`

The docs explain options but there is no walkthrough from an empty contract to a CI budget.

Write `docs/tutorial.md`: create a token with `soroban-forge new my-token --template token`, `stellar contract build`, `soroban-gauge init`, fix the arguments, add setup steps for `mint`, run, commit a baseline, and break the budget on purpose.

**Done when:** A newcomer can follow it end to end; every command shown was run and its output pasted.

[GitHub issue #66](https://github.com/soroban-forge-labs/soroban-gauge/issues/66)

### 67. Docs site with mdBook — `medium`

Docs are Markdown files on GitHub only.

Add `book.toml` and `docs/SUMMARY.md`, plus a workflow that builds the book on PRs and deploys to GitHub Pages from `main`. Add a link check.

**Done when:** The site builds in CI and every page in docs/ is reachable from SUMMARY.md.

[GitHub issue #67](https://github.com/soroban-forge-labs/soroban-gauge/issues/67)

### 68. Terminal recording in the README — `trivial`

The README shows text output only.

Record `init` -> `run` -> `diff` with asciinema (or a GIF made with vhs) and embed it near the top. Keep the recording under 30 seconds.

**Done when:** The README shows the recording, and the file is under 2 MB (it must pass the malware guard's binary-file rule: put it under `docs/assets/` and update the guard's allowlist in the same PR).

[GitHub issue #68](https://github.com/soroban-forge-labs/soroban-gauge/issues/68)

### 69. Homebrew tap — `medium`

macOS users expect `brew install`.

Add a formula in a `homebrew-tap` directory (soroban-forge-labs keeps soroban-forge's tap the same way) that installs the release archive, plus a workflow that bumps it on release.

**Done when:** `brew install soroban-forge-labs/tap/soroban-gauge` works after a release. Depends on #63.

[GitHub issue #69](https://github.com/soroban-forge-labs/soroban-gauge/issues/69)

### 70. Troubleshooting guide — `trivial`

Common errors (`@self` in constructor arguments, missing spec, network limits, a different SDK version in `diff`) are explained only in code.

Write `docs/troubleshooting.md`: each error message as a heading, what it means and the fix. Link it from the README and from `GaugeError` docs.

**Done when:** Every error string a user can hit from `crates/*/src` has an entry (check with grep and list them in the PR).

[GitHub issue #70](https://github.com/soroban-forge-labs/soroban-gauge/issues/70)

### 71. Using soroban-gauge with soroban-forge projects — `trivial`

soroban-forge scaffolds contracts with CI (`ci-init`), but nothing explains how to add cost budgets to that CI.

Write `docs/with-soroban-forge.md`: run `soroban-gauge init` in a forge project, and add the gauge job next to the workflows `soroban-forge ci-init` writes. Do not add code that depends on soroban-forge; the projects stay independent.

**Done when:** The guide was followed in a freshly generated forge project, and the job ran green.

[GitHub issue #71](https://github.com/soroban-forge-labs/soroban-gauge/issues/71)

---

## Round two

100 more issues, #73–#172, filed after the first round
and the CI fixes in PR #72. Same rules: claim on GitHub, wait to be assigned.

| Module | trivial | medium | high |
|---|---|---|---|
| Module 1 — Core & CLI | 10 | 6 | 0 |
| Module 2 — Spec & arguments | 11 | 6 | 0 |
| Module 3 — Runner | 5 | 10 | 2 |
| Module 4 — Report | 12 | 4 | 0 |
| Module 5 — Diff & budgets | 11 | 6 | 0 |
| Module 6 — DX, CI & docs | 12 | 5 | 0 |

### Module 1 — Core & CLI (`crates/core, src/main.rs`) — round two

#### 73. `-o` write errors say "reading" — `trivial`

`write()` in `src/main.rs` maps a failed write to `GaugeError::Io`, whose message is `reading {path}: ...`. A read-only output directory reports `reading report.json: Permission denied`.

Give `GaugeError::Io` an operation (`reading`/`writing`) or add a `Write` variant, and use it in `write()`.

**Done when:** `run -o /nonexistent/dir/r.json` prints `writing ...`. CLI test.

[GitHub issue #73](https://github.com/soroban-forge-labs/soroban-gauge/issues/73)

#### 74. Reject NaN and infinite budgets — `trivial`

TOML allows `max_increase_pct = nan`. `GaugeConfig::validate` only checks `< 0.0`, which is false for NaN, and in `diff` `p > NaN` is always false, so a NaN budget silently lets every regression through.

Require every budget value (default and per-metric) to be finite and non-negative.

**Done when:** `max_increase_pct = nan` and `= inf` are config errors. Unit tests in `config.rs`.

[GitHub issue #74](https://github.com/soroban-forge-labs/soroban-gauge/issues/74)

#### 75. Validate the `--max-increase` flag in core — `trivial`

The non-negative check for `--max-increase` lives in `src/main.rs`, separate from `GaugeConfig::validate`, so the two rules can drift (the NaN case above is already one).

Add `Budget::validate()` in core, used by both config loading and the flag.

**Done when:** `--max-increase nan` is rejected with the same message as the config value.

[GitHub issue #75](https://github.com/soroban-forge-labs/soroban-gauge/issues/75)

#### 76. Reject empty function names in config — `trivial`

`fn = ""` in a scenario or a setup step passes validation and fails later with a less clear spec error.

Validate in `GaugeConfig::validate` that `fn` is non-empty for scenarios and setup steps, naming the scenario and step index.

**Done when:** Unit tests for both cases.

[GitHub issue #76](https://github.com/soroban-forge-labs/soroban-gauge/issues/76)

#### 77. Limits for every metric — `medium`

`Limits` supports only `instructions`, `mem_bytes`, `write_bytes` and `fee_total` (`crates/core/src/config.rs`), checked in `check_limits` in the runner.

Accept any metric in `Resources::METRICS` under `[scenario.limits]` (a map), keeping the four existing keys valid, and check them all.

**Done when:** `[scenario.limits] contract_events_size_bytes = 10` is enforced. Touches the runner's `check_limits`.

[GitHub issue #77](https://github.com/soroban-forge-labs/soroban-gauge/issues/77)

#### 78. Shared setup for every scenario — `medium`

Scenarios that all need the same state (e.g. `initialize` then `mint`) repeat the same `setup` list.

Add `[defaults] setup = [...]`, prepended to every scenario's own setup. A scenario can opt out with `inherit_setup = false`.

**Done when:** The example config can drop duplicated setup and measures the same. Documented in docs/gauge-toml.md.

[GitHub issue #78](https://github.com/soroban-forge-labs/soroban-gauge/issues/78)

#### 79. Split configs with `include` — `medium`

Large contracts end up with one very long gauge.toml.

Add top-level `include = ["scenarios/*.toml"]` whose files contain only `[[scenario]]` entries, resolved relative to the including file. Duplicate names across files are an error naming both files.

**Done when:** A config split into three files runs identically to the merged file.

[GitHub issue #79](https://github.com/soroban-forge-labs/soroban-gauge/issues/79)

#### 80. List failed scenarios on stderr — `trivial`

With `--format json` the table footer is not printed, so the only stderr output for failures is `error: 1 of 1 scenario(s) failed`, without names or reasons.

Before the final error line, print one stderr line per failed scenario (`failed: <name>: <error>`) when the format is not `table`.

**Done when:** `run -f json` with a failing scenario shows its name on stderr. CLI test.

[GitHub issue #80](https://github.com/soroban-forge-labs/soroban-gauge/issues/80)

#### 81. Examples in `--help` — `trivial`

`soroban-gauge --help` lists commands with no examples.

Add `after_help` examples to the top level and to `run` and `diff` (init/run/diff flow, CI usage).

**Done when:** `soroban-gauge run --help` shows an example section.

[GitHub issue #81](https://github.com/soroban-forge-labs/soroban-gauge/issues/81)

#### 82. Exact scenario selection with `--scenario` — `trivial`

`--filter get` also runs `get_balance` and `forget`: it is a substring match.

Add a repeatable `--scenario <name>` that matches exactly; unknown names are an error listing the valid ones.

**Done when:** `run --scenario get` runs only `get`. Tests in runner and CLI.

[GitHub issue #82](https://github.com/soroban-forge-labs/soroban-gauge/issues/82)

#### 83. Read the config from stdin — `trivial`

Generated configs must be written to a file first.

Accept `-c -` to read gauge.toml from stdin. Relative `wasm` paths then resolve against the working directory.

**Done when:** `cat gauge.toml | soroban-gauge run -c -` works. CLI test.

[GitHub issue #83](https://github.com/soroban-forge-labs/soroban-gauge/issues/83)

#### 84. Optional `version` key in gauge.toml — `trivial`

If the config format ever changes incompatibly, old files cannot be detected.

Accept an optional top-level `version = 1`; a higher version is a clear error (`this gauge.toml needs a newer soroban-gauge`). `init` writes it.

**Done when:** Unit tests for a missing, current and future version.

[GitHub issue #84](https://github.com/soroban-forge-labs/soroban-gauge/issues/84)

#### 85. Watch mode — `medium`

Iterating on gas means rebuilding and rerunning by hand.

Add `run --watch`: poll the mtimes of the wasm and config (no new dependency) and rerun on change, clearing the screen between runs.

**Done when:** Touching the wasm reruns within a second. Document the flag.

[GitHub issue #85](https://github.com/soroban-forge-labs/soroban-gauge/issues/85)

#### 86. Verbose mode that shows each step — `medium`

When a scenario fails in setup, it is hard to see what was called with which converted arguments.

Add `-v`: print each constructor, setup and measured call with its converted arguments (ScVal debug form) to stderr.

**Done when:** `run -v` on the example shows every call. The runner emits events through a callback, so core stays I/O-free.

[GitHub issue #86](https://github.com/soroban-forge-labs/soroban-gauge/issues/86)

#### 87. Write the starting config to stdout — `trivial`

`init` always writes a file.

Add `init --stdout` to print the config instead of writing it, for piping and quick inspection.

**Done when:** `init fixtures/counter.wasm --stdout` prints valid TOML. CLI test.

[GitHub issue #87](https://github.com/soroban-forge-labs/soroban-gauge/issues/87)

#### 88. Distinct exit code for mainnet-limit failures — `medium`

A call that exceeds mainnet per-transaction limits exits 3, the same as a contract error, but the fix is different (optimise vs fix a bug).

Mark limit failures in `ScenarioResult` (additive field), and exit 4 when every failure is a limit failure. Update docs/exit-codes.md. Coordinate with #40 (limit error message).

**Done when:** A test with a deliberately low limit exits 4.

[GitHub issue #88](https://github.com/soroban-forge-labs/soroban-gauge/issues/88)

### Module 2 — Spec & arguments (`crates/spec`) — round two

#### 89. Single struct parameter vs named arguments — `medium`

`function_args` treats any TOML table as named arguments. For `fn f(cfg: Config)`, `args = { a = 1 }` fails with `no parameter a` even though it is obviously the struct.

When the function has exactly one parameter and the table's keys don't include that parameter's name, try it as the bare value before failing. Document the rule.

**Done when:** Unit test with a spec built in the test: both `{ cfg = {...} }` and `{...}` work.

[GitHub issue #89](https://github.com/soroban-forge-labs/soroban-gauge/issues/89)

#### 90. Validate enum integers against the enum's cases — `trivial`

For `#[contracttype]` integer enums, `udt()` accepts any integer (`other => Ok(ScVal::U32(int(other)?))`), so `7` for an enum with cases 0-2 reaches the contract.

Reject integers that are not a case value, listing the valid cases.

**Done when:** Unit test with a spec enum.

[GitHub issue #90](https://github.com/soroban-forge-labs/soroban-gauge/issues/90)

#### 91. `init` uses the wrong wasm path for other directories — `trivial`

`init` stores `wasm` relative to the output file only if the wasm is under that file's directory (`strip_prefix` in `src/main.rs`). Otherwise it writes the path as given, which `run` then resolves relative to the config: `init target/x.wasm -o conf/gauge.toml` produces a config that cannot find the wasm.

Compute a proper relative path from the config's directory to the wasm (with `..` segments), or write an absolute path.

**Done when:** That exact command produces a config that runs. CLI test.

[GitHub issue #91](https://github.com/soroban-forge-labs/soroban-gauge/issues/91)

#### 92. `init`: distinct placeholder accounts — `trivial`

`skeleton::placeholder` uses `"@alice"` for every Address, so `transfer(from, to, amount)` is generated as a transfer from alice to alice.

Use the parameter name: `from = "@from"`, `to = "@to"` (and `@item0` style names inside vectors).

**Done when:** Skeleton test asserts different aliases for two Address params.

[GitHub issue #92](https://github.com/soroban-forge-labs/soroban-gauge/issues/92)

#### 93. Hide `__check_auth` from `list` and `init` — `trivial`

`functions()` excludes only the constructor. Account contracts export `__check_auth`, which `init` turns into a scenario that cannot be called directly.

Exclude every `__`-prefixed reserved function from `functions()` (and say so in `list` output as a note).

**Done when:** Unit test with a spec containing `__check_auth`.

[GitHub issue #93](https://github.com/soroban-forge-labs/soroban-gauge/issues/93)

#### 94. Paths in nested argument errors — `trivial`

Errors from nested values are prefixed inconsistently: vectors give `[3]: ...`, structs `Name.field: ...`, maps `[key]: ...`.

Build one path string while descending (`users[3].amount`) and report `argument users[3].amount: expected an integer`.

**Done when:** Unit tests for an error inside a Vec of structs.

[GitHub issue #94](https://github.com/soroban-forge-labs/soroban-gauge/issues/94)

#### 95. Hex integers — `trivial`

`int()` accepts decimal strings with `_` but not `0xff`.

Accept `0x`-prefixed hex strings for every integer type, checking range.

**Done when:** Unit tests for u32, i128 and an out-of-range hex value.

[GitHub issue #95](https://github.com/soroban-forge-labs/soroban-gauge/issues/95)

#### 96. Escape for strings starting with `@` — `trivial`

For `Option<String>`, the literal `"@none"` means `None`, so the actual string `@none` cannot be passed.

Treat `@@` as an escaped `@` in String/Symbol values (`"@@none"` -> `@none`). Document it.

**Done when:** Unit tests for both.

[GitHub issue #96](https://github.com/soroban-forge-labs/soroban-gauge/issues/96)

#### 97. Check map and struct key order against the host — `medium`

`sorted_map` sorts entries with `ScVal`'s `Ord`. The host requires maps sorted by its own ordering. For symbols they agree; for mixed or Address keys it is unverified.

Add runner-level tests that pass maps with Address, integer and symbol keys through the host and back, and fix the sort if any disagree. Say in the PR how you verified the host's order.

**Done when:** Round-trip tests in the runner pass for all three key types.

[GitHub issue #97](https://github.com/soroban-forge-labs/soroban-gauge/issues/97)

#### 98. Human-friendly Timepoint and Duration values — `medium`

`Timepoint`/`Duration` take raw integers (seconds).

Also accept RFC 3339 timestamps for Timepoint (`"2026-01-01T00:00:00Z"`) and `30d`/`12h`/`90s` for Duration, without a date-time dependency (a small parser is enough for UTC).

**Done when:** Unit tests for several values, including leap-year dates.

[GitHub issue #98](https://github.com/soroban-forge-labs/soroban-gauge/issues/98)

#### 99. `list --types` — `medium`

`list` prints UDT names (`Config`, `Asset`) but not what they contain, so writing arguments requires reading the source.

Add `--types` to print every struct (fields and types), enum (cases and values), union (cases) and error enum.

**Done when:** `list --types` on a contract with each kind shows them; test with a spec built in the test.

[GitHub issue #99](https://github.com/soroban-forge-labs/soroban-gauge/issues/99)

#### 100. Show the contract's error codes in `list` — `trivial`

Failures show `Error(Contract, #1)`. The names are in the spec (`UdtErrorEnumV0`) but nothing displays them.

Add an `errors:` section to `list` output: `1 ZeroIncrement`.

**Done when:** `list fixtures/counter.wasm` shows `1 ZeroIncrement`. CLI test.

[GitHub issue #100](https://github.com/soroban-forge-labs/soroban-gauge/issues/100)

#### 101. Show contract events in `list` — `trivial`

Contracts built with `#[contractevent]` carry event specs (`ScSpecEntry::EventV0`), which are ignored.

Add an `events:` section listing each event's name, topics and data fields.

**Done when:** `list fixtures/counter.wasm` shows `Incremented`.

[GitHub issue #101](https://github.com/soroban-forge-labs/soroban-gauge/issues/101)

#### 102. Show contract metadata — `medium`

The wasm's `contractmetav0` section records the SDK and Rust versions the contract was built with. Knowing it explains cost differences between builds.

Read the section (`ScMetaEntry` key/value pairs) and print it in `list` (`rssdkver`, `rsver`). Record the SDK version in the report as an additive field.

**Done when:** `list` shows the build metadata for the fixture.

[GitHub issue #102](https://github.com/soroban-forge-labs/soroban-gauge/issues/102)

#### 103. Accept unsigned integers as strings with signs rejected clearly — `trivial`

`"-5"` for a `u32` fails with `is not a valid integer for this type`, which does not say why.

Detect a leading `-` for unsigned types and say `u32 cannot be negative`.

**Done when:** Unit test.

[GitHub issue #103](https://github.com/soroban-forge-labs/soroban-gauge/issues/103)

#### 104. Byte strings as UTF-8 text — `medium`

`Bytes` must be hex. Contracts that take text-like bytes (memos, names) need manual hex encoding.

Accept `{ utf8 = "hello" }` for `Bytes` and `BytesN` (length still checked), and `{ hex = "..." }` as the explicit hex form.

**Done when:** Unit tests for both forms.

[GitHub issue #104](https://github.com/soroban-forge-labs/soroban-gauge/issues/104)

#### 105. Suggest close function names — `trivial`

`contract has no function inc (it has: ...)` lists every function. For a typo it should point at the likely one.

Add `did you mean \`increment\`?` using edit distance, keeping the full list.

**Done when:** Unit test with `incremnt`.

[GitHub issue #105](https://github.com/soroban-forge-labs/soroban-gauge/issues/105)

### Module 3 — Runner (`crates/runner`) — round two

#### 106. Name contract errors in failure messages — `medium`

A failing call reports `` `increment` returned an error: Error(Contract, #1) ``. The error enum in the spec knows #1 is `ZeroIncrement`.

Look up contract error codes in the spec's error enums and report `ZeroIncrement (Error(Contract, #1))`.

**Done when:** The counter's zero-increment failure message contains `ZeroIncrement`.

[GitHub issue #106](https://github.com/soroban-forge-labs/soroban-gauge/issues/106)

#### 107. Measure deployment as a scenario — `medium`

The constructor runs inside `env.register`, unmetered, so the cost of deploying is never reported.

Add a built-in `deploy = true` scenario kind that measures registration plus constructor (via the deployer API if `register` is not metered; verify which).

**Done when:** A deploy scenario reports non-zero instructions and write bytes for the counter.

[GitHub issue #107](https://github.com/soroban-forge-labs/soroban-gauge/issues/107)

#### 108. Measure wasm upload cost — `medium`

Uploading the wasm is often the most expensive transaction a team sends, and it grows with every feature.

Add a `[contract] measure_upload = true` option producing an `(upload)` scenario using `env.deployer().upload_contract_wasm(...)` followed by `cost_estimate()`. Verify the upload is metered as a top-level invocation.

**Done when:** The report contains an `(upload)` row whose write bytes reflect the wasm size.

[GitHub issue #108](https://github.com/soroban-forge-labs/soroban-gauge/issues/108)

#### 109. Generated accounts: contract or account addresses? — `medium`

`@name` uses `Address::generate`, whose address kind (account `G...` or contract `C...`) affects auth and storage costs. This is not documented or tested. TODO(verify) which one soroban-sdk 29 generates.

Document the kind, and add `@name:account` / `@name:contract` to choose explicitly.

**Done when:** Tests assert the kind of each form; docs/gauge-toml.md updated.

[GitHub issue #109](https://github.com/soroban-forge-labs/soroban-gauge/issues/109)

#### 110. Validate strkeys before passing them to the SDK — `trivial`

`looks_like_strkey` checks only length and alphabet. A wrong checksum makes `Address::from_str` panic, reported as `host panicked: ...`.

Validate the checksum (CRC16-XModem, small enough to implement) and return `invalid strkey: bad checksum`.

**Done when:** Unit test with a strkey with one character changed.

[GitHub issue #110](https://github.com/soroban-forge-labs/soroban-gauge/issues/110)

#### 111. Per-scenario network limits switch — `trivial`

`--no-network-limits` applies to every scenario. Usually only one experimental scenario needs it.

Add `network_limits = false` to `Scenario` (default true). The flag still overrides all.

**Done when:** A config with one unlimited scenario measures it while others stay limited.

[GitHub issue #111](https://github.com/soroban-forge-labs/soroban-gauge/issues/111)

#### 112. Warm-up calls — `medium`

Measuring the 5th call of a function needs four identical setup steps.

Add `warmup = N`: the measured call is made N times first (unmeasured), then measured.

**Done when:** On the counter, `warmup = 1` gives the same numbers as one identical setup step. Test.

[GitHub issue #112](https://github.com/soroban-forge-labs/soroban-gauge/issues/112)

#### 113. Measure calls on archived state — `high`

All entries are live, so the cost of restoring archived entries never shows. On mainnet, calls after long inactivity pay it.

Add `[scenario.ledger] archive_before = true`: after setup, advance the ledger past every entry's TTL so the measured call must restore. Research how the test host models archival first and write up the plan on the issue.

**Done when:** A scenario on the counter reports non-zero `disk_read_entries` with archival enabled.

[GitHub issue #113](https://github.com/soroban-forge-labs/soroban-gauge/issues/113)

#### 114. Record emitted events — `medium`

Event size is reported, but not which events. A regression in `contract_events_size_bytes` is hard to trace.

Add `events` (count plus each event's topics in short form) to `ScenarioResult` as an additive field, from `env.events().all()` after the call.

**Done when:** The counter's increment scenario records one `Incremented` event.

[GitHub issue #114](https://github.com/soroban-forge-labs/soroban-gauge/issues/114)

#### 115. Configurable PRNG seed — `trivial`

Contracts using `env.prng()` are measured with the SDK's fixed seed. Paths depending on randomness cannot be explored.

Add `seed = <u64>` to `Scenario`, applied with the SDK's testutils seed setter (verify the API name in soroban-sdk 29).

**Done when:** Two seeds give different results for a test contract using prng, and the same seed is deterministic.

[GitHub issue #115](https://github.com/soroban-forge-labs/soroban-gauge/issues/115)

#### 116. Bound runaway calls when limits are off — `medium`

With `--no-network-limits`, it is unverified whether a contract with an infinite loop ever stops (the host budget may or may not have a default CPU cap).

Verify the behaviour, then cap CPU at a generous multiple of the mainnet limit (`budget().reset_limits`) and report `stopped at the safety cap` instead of hanging.

**Done when:** A looping test contract fails in under 5 seconds with `--no-network-limits`.

[GitHub issue #116](https://github.com/soroban-forge-labs/soroban-gauge/issues/116)

#### 117. Record required authorizations — `medium`

Reports don't show which addresses had to authorize the call, though `env.auths()` has it, and auth is part of the cost story (#31).

Add `auths` (the addresses and functions authorized) to `ScenarioResult` as an additive field.

**Done when:** The counter's increment records `@alice` authorizing `increment`.

[GitHub issue #117](https://github.com/soroban-forge-labs/soroban-gauge/issues/117)

#### 118. Multi-call flows — `high`

Each scenario measures one call. A user action that takes three transactions (approve, deposit, claim) cannot be measured as a whole.

Add `[[scenario.calls]]` as an alternative to `fn`/`args`: each call is measured separately and the report sums them, keeping per-call detail. ADR needed for the report shape.

**Done when:** A two-call flow on the counter reports the sum and both parts.

[GitHub issue #118](https://github.com/soroban-forge-labs/soroban-gauge/issues/118)

#### 119. Show the contract id and account addresses — `medium`

Generated addresses are invisible, which makes debugging failures that print an address hard.

With `-v`, print each alias and its strkey, and add `accounts` to the JSON report (additive).

**Done when:** The example's JSON contains `@alice`'s address.

[GitHub issue #119](https://github.com/soroban-forge-labs/soroban-gauge/issues/119)

#### 120. Panic messages: keep only the first line — `trivial`

Host panics are reported as the full panic payload, which can be dozens of lines of diagnostic events.

Keep the first line in `error` and move the rest to a `details` field shown only with `-v` or in JSON.

**Done when:** A panicking scenario's table footer fits on one line.

[GitHub issue #120](https://github.com/soroban-forge-labs/soroban-gauge/issues/120)

#### 121. Explain `@self` in constructor errors — `trivial`

Using `@self` in constructor arguments fails with `` `@self` is not available in constructor arguments ``, without saying why or what to do.

Explain that the contract has no address until it is registered, and suggest passing the address through a setup step instead.

**Done when:** Unit test asserts the new hint.

[GitHub issue #121](https://github.com/soroban-forge-labs/soroban-gauge/issues/121)

#### 122. Time each scenario — `medium`

There is no way to see which scenario makes `run` slow (large setups, big contracts).

Record wall-clock milliseconds per scenario (excluded from `diff`) in JSON, and show the slowest three with `-v`.

**Done when:** The JSON has `elapsed_ms`; `diff` ignores it (test).

[GitHub issue #122](https://github.com/soroban-forge-labs/soroban-gauge/issues/122)

### Module 4 — Report (`crates/report`) — round two

#### 123. The "reads" column hides what it adds up — `trivial`

The table's `reads` column is `disk_read_entries + memory_read_entries` (`rows()` in `crates/report/src/lib.rs`), but only disk reads are charged.

Rename it `entries read` and add a footnote, or split it into `disk reads` and `memory reads`.

**Done when:** Header and docs/metrics.md agree on what the column means.

[GitHub issue #123](https://github.com/soroban-forge-labs/soroban-gauge/issues/123)

#### 124. Totals row — `trivial`

There is no way to see the total fee across all scenarios.

Add `--totals` that appends a row summing every numeric column over successful scenarios.

**Done when:** Test with two scenarios.

[GitHub issue #124](https://github.com/soroban-forge-labs/soroban-gauge/issues/124)

#### 125. Raw numbers for scripts — `trivial`

Table numbers have thousands separators, which breaks naive parsing.

Add `--raw-numbers` to print plain integers.

**Done when:** Test.

[GitHub issue #125](https://github.com/soroban-forge-labs/soroban-gauge/issues/125)

#### 126. Human units for bytes — `trivial`

`mem bytes` prints `1,210,086`.

Add `--human` to print bytes as `1.15 MiB` and fees as XLM. Combine with #44 rather than duplicating it.

**Done when:** Test for several magnitudes.

[GitHub issue #126](https://github.com/soroban-forge-labs/soroban-gauge/issues/126)

#### 127. Compact JSON — `trivial`

JSON output is always pretty-printed.

Add `--compact` for single-line JSON (useful for JSON Lines logs).

**Done when:** Test that output has no newlines but the last one.

[GitHub issue #127](https://github.com/soroban-forge-labs/soroban-gauge/issues/127)

#### 128. Write Markdown and JSON in one run — `trivial`

CI wants both the Markdown summary and the JSON report. `run -f markdown -o r.json` works, but there is no way to also write Markdown to a file.

Add `--markdown-out <file>`.

**Done when:** CLI test writes both files.

[GitHub issue #128](https://github.com/soroban-forge-labs/soroban-gauge/issues/128)

#### 129. OpenMetrics output — `medium`

Teams tracking cost over time in Grafana have to convert JSON.

Add `--format openmetrics`: one gauge per metric with `scenario` and `metric` labels, escaping label values properly.

**Done when:** Output parses with a small validator in the test.

[GitHub issue #129](https://github.com/soroban-forge-labs/soroban-gauge/issues/129)

#### 130. JSON Lines output — `trivial`

Appending results to a log file needs one record per line.

Add `--format jsonl`: one JSON object per scenario, each including the report-level fields (gauge version, sdk version, wasm sha).

**Done when:** Each line parses as JSON. Test.

[GitHub issue #130](https://github.com/soroban-forge-labs/soroban-gauge/issues/130)

#### 131. Golden-file tests for renderers — `medium`

Renderer tests check fragments with `contains`, so an accidental layout change passes.

Add golden files under `crates/report/tests/golden/` for each format on a fixed report, with an env var to regenerate them.

**Done when:** Changing a column width fails a test.

[GitHub issue #131](https://github.com/soroban-forge-labs/soroban-gauge/issues/131)

#### 132. `Table::push` panics on a width mismatch — `trivial`

`Table::push` uses `assert_eq!` on the row width. A future caller bug becomes a panic in a user's terminal.

Pad or truncate in release builds and keep the assertion as `debug_assert_eq!`.

**Done when:** Test for both behaviours.

[GitHub issue #132](https://github.com/soroban-forge-labs/soroban-gauge/issues/132)

#### 133. Align wide characters — `medium`

`Table::widths` uses `chars().count()`, so CJK characters and emoji in scenario names misalign columns.

Compute display width (wide East Asian ranges count as 2, combining marks as 0) without a new dependency.

**Done when:** Test with `"测试"` and an emoji name.

[GitHub issue #133](https://github.com/soroban-forge-labs/soroban-gauge/issues/133)

#### 134. Escape Markdown in scenario names — `trivial`

`render_markdown` escapes only `|`. Names with backticks, `*`, `_` or `<` render as formatting or HTML in PR comments.

Escape Markdown and HTML special characters in cells.

**Done when:** Test with `<b>*x*</b>`.

[GitHub issue #134](https://github.com/soroban-forge-labs/soroban-gauge/issues/134)

#### 135. Full sha256 with `-v` — `trivial`

The footer shows 12 characters of the wasm's sha256.

With `-v`, print the full hash and the gauge version.

**Done when:** Test.

[GitHub issue #135](https://github.com/soroban-forge-labs/soroban-gauge/issues/135)

#### 136. Show the effective budget in Markdown — `trivial`

Markdown run output does not say which budget the scenarios will be held to.

When the config has a `[budget]`, add a line `budget: 2.0% (write_bytes 0.0%)` to Markdown output.

**Done when:** Test with per-metric overrides.

[GitHub issue #136](https://github.com/soroban-forge-labs/soroban-gauge/issues/136)

#### 137. Per-scenario detail view — `medium`

There is no way to see every metric for one scenario without JSON.

Add `run --show <scenario>` printing all resources and fee fields vertically for that scenario.

**Done when:** Test on the example.

[GitHub issue #137](https://github.com/soroban-forge-labs/soroban-gauge/issues/137)

#### 138. Mark limit violations in the cell — `trivial`

Over-limit scenarios are flagged only on the name (`(over limit)`), not on the metric that exceeded.

Append `!` to the exceeded cell and explain it in the footer.

**Done when:** Test.

[GitHub issue #138](https://github.com/soroban-forge-labs/soroban-gauge/issues/138)

### Module 5 — Diff & budgets (`crates/diff`) — round two

#### 139. A scenario that starts failing must fail `diff` — `medium`

If a scenario is `ok` in the baseline and `failed` in the new report, `compare` puts it in `not_compared` and `regressions()` ignores it. `diff` passes even though the call is now broken.

Count ok -> failed as a regression (shown as `now failing: <error>`). failed -> ok is an improvement note.

**Done when:** Unit test: ok -> failed makes `diff` exit 1.

[GitHub issue #139](https://github.com/soroban-forge-labs/soroban-gauge/issues/139)

#### 140. Warn when a scenario's function changed — `trivial`

Scenarios are matched by name only. If `name = "x"` now calls a different `fn`, the comparison is meaningless.

Warn when the matched scenarios' `fn` differ.

**Done when:** Unit test.

[GitHub issue #140](https://github.com/soroban-forge-labs/soroban-gauge/issues/140)

#### 141. Warn on identical wasm with different numbers — `trivial`

If both reports have the same wasm sha256 and SDK version but different numbers, something non-deterministic happened (config change, gauge bug).

Add a warning pointing at config changes as the likely cause.

**Done when:** Unit test.

[GitHub issue #141](https://github.com/soroban-forge-labs/soroban-gauge/issues/141)

#### 142. Boundary test: exactly at budget — `trivial`

A change of exactly the budget (e.g. +5.00% with a 5% budget) passes because the check is `p > allowed`. It is not tested or documented.

Add tests at, just under and just over the budget, and document "at the budget passes".

**Done when:** Tests and a sentence in docs/gauge-toml.md.

[GitHub issue #142](https://github.com/soroban-forge-labs/soroban-gauge/issues/142)

#### 143. Sort diff output by severity — `trivial`

Rows follow scenario then metric order, so over-budget rows can be anywhere.

Sort over-budget first, then within budget, then improvements; by size of change within each group.

**Done when:** Test.

[GitHub issue #143](https://github.com/soroban-forge-labs/soroban-gauge/issues/143)

#### 144. Compare only selected metrics — `trivial`

`diff` always compares every metric, including `mem_bytes`, which some teams don't care about.

Add `--metrics a,b` and `[budget] metrics_compared = [...]`.

**Done when:** Test that ignored metrics never fail.

[GitHub issue #144](https://github.com/soroban-forge-labs/soroban-gauge/issues/144)

#### 145. One-line-per-scenario summary — `trivial`

Many metrics change together; the table gets long.

Add `--summary`: one row per scenario with its worst change and the verdict.

**Done when:** Test.

[GitHub issue #145](https://github.com/soroban-forge-labs/soroban-gauge/issues/145)

#### 146. `--strict-sdk` — `trivial`

Different SDK versions only produce a warning.

Add `--strict-sdk` to exit 2 when the reports' `sdk_version` differ.

**Done when:** CLI test.

[GitHub issue #146](https://github.com/soroban-forge-labs/soroban-gauge/issues/146)

#### 147. Diff directories of reports — `medium`

Multi-contract repos produce several reports.

Accept two directories: match files by name, diff each pair, print one combined result. Unmatched files are listed.

**Done when:** Test with two-file directories.

[GitHub issue #147](https://github.com/soroban-forge-labs/soroban-gauge/issues/147)

#### 148. Baseline from a git ref — `medium`

Using a committed baseline means `git show main:gauge-baseline.json > base.json` in every CI script.

Accept `git:<ref>:<path>` as the base argument and read it with `git show` (no git library).

**Done when:** Test in a temp repo created during the test.

[GitHub issue #148](https://github.com/soroban-forge-labs/soroban-gauge/issues/148)

#### 149. GitHub annotations — `medium`

Regressions show in the summary, not inline.

Add `--format github`: print `::error title=...::` lines for over-budget metrics and `::notice` for improvements.

**Done when:** Test output lines.

[GitHub issue #149](https://github.com/soroban-forge-labs/soroban-gauge/issues/149)

#### 150. Hint to refresh a committed baseline — `trivial`

When costs drop, a committed baseline goes stale and the next regression is measured against old numbers.

When there are improvements and no regressions, print `costs went down: consider updating your baseline`.

**Done when:** Test.

[GitHub issue #150](https://github.com/soroban-forge-labs/soroban-gauge/issues/150)

#### 151. Show the budget source — `trivial`

It is not clear whether the budget came from `-c`, `--max-increase` or defaults.

Print one line `budget: 2.0% from gauge.toml` (or flag/default).

**Done when:** CLI tests for the three sources.

[GitHub issue #151](https://github.com/soroban-forge-labs/soroban-gauge/issues/151)

#### 152. Compare limit violations — `medium`

A head report with new `limit_violations` passes `diff` if the growth is within budget.

Treat newly appearing limit violations as regressions.

**Done when:** Unit test.

[GitHub issue #152](https://github.com/soroban-forge-labs/soroban-gauge/issues/152)

#### 153. Percent formatting for tiny changes — `trivial`

A 1-unit change on 28 million prints `+0.00%`, which reads like no change.

Print `<0.01%` (with sign) when the change is non-zero but rounds to zero.

**Done when:** Unit test.

[GitHub issue #153](https://github.com/soroban-forge-labs/soroban-gauge/issues/153)

#### 154. Fail on a whole-report fee budget — `medium`

Budgets are per metric per scenario. There is no way to say "the total fee across all scenarios may not grow more than 1%".

Add `[budget] total_fee_pct`, comparing the sum of `fee_total` over scenarios present in both reports.

**Done when:** Unit test.

[GitHub issue #154](https://github.com/soroban-forge-labs/soroban-gauge/issues/154)

#### 155. Explain `new` in the change column — `trivial`

Growth from zero shows `new` in the change column, which is confused with new scenarios.

Show `from 0` instead and document it.

**Done when:** Test.

[GitHub issue #155](https://github.com/soroban-forge-labs/soroban-gauge/issues/155)

### Module 6 — DX, CI & docs (`docs/, examples/, fixtures/, .github/`) — round two

#### 156. FAQ page — `trivial`

Recurring questions (why are fees so high, why does an SDK bump change numbers) have no home.

Write `docs/faq.md` with at least eight questions answered from the existing docs, and link it from the README.

**Done when:** The page exists and links work.

[GitHub issue #156](https://github.com/soroban-forge-labs/soroban-gauge/issues/156)

#### 157. Link checker in CI — `trivial`

Docs link to each other and to external sites; broken links go unnoticed.

Add a workflow running a link checker (e.g. lychee) on `*.md` for PRs that touch docs.

**Done when:** A broken link in a test PR fails the job.

[GitHub issue #157](https://github.com/soroban-forge-labs/soroban-gauge/issues/157)

#### 158. Spell check in CI — `trivial`

Typos in docs and messages.

Add `typos` (crate-ci/typos) to CI with a small allowlist file for Soroban terms.

**Done when:** CI passes on main and flags a deliberate typo.

[GitHub issue #158](https://github.com/soroban-forge-labs/soroban-gauge/issues/158)

#### 159. Coverage report — `medium`

Nobody knows which code paths tests miss.

Add a `cargo llvm-cov` job that writes the summary to the job summary (no external service).

**Done when:** The job summary shows per-crate coverage.

[GitHub issue #159](https://github.com/soroban-forge-labs/soroban-gauge/issues/159)

#### 160. actionlint and shellcheck in CI — `trivial`

Workflows and `scripts/*.sh` are not linted in CI.

Add a job running actionlint and shellcheck on PRs touching `.github/` or `scripts/`.

**Done when:** Both run green on main.

[GitHub issue #160](https://github.com/soroban-forge-labs/soroban-gauge/issues/160)

#### 161. Check that docs mention only real flags — `medium`

Docs mention flags like `--max-increase`; a rename would leave docs wrong.

Add a test that extracts `--flag` names from docs/*.md and checks each appears in the CLI's `--help` output.

**Done when:** Removing a flag mentioned in docs fails the test.

[GitHub issue #161](https://github.com/soroban-forge-labs/soroban-gauge/issues/161)

#### 162. Remind PRs to update CHANGELOG.md — `trivial`

User-facing PRs can forget the changelog.

Add a CI step that warns (not fails) when `crates/` or `src/` change without `CHANGELOG.md`.

**Done when:** A test PR shows the warning.

[GitHub issue #162](https://github.com/soroban-forge-labs/soroban-gauge/issues/162)

#### 163. Friendly error when stellar-cli is missing — `trivial`

`scripts/build-fixtures.sh` fails with `stellar: command not found`.

Check for `stellar` first and print how to install it.

**Done when:** Running without stellar-cli prints the hint.

[GitHub issue #163](https://github.com/soroban-forge-labs/soroban-gauge/issues/163)

#### 164. Fixture tooling in the dev container — `trivial`

The dev container has Rust but no wasm target or stellar-cli, so fixtures cannot be rebuilt in it.

Install the `wasm32v1-none` target and stellar-cli in `postCreateCommand`.

**Done when:** `./scripts/build-fixtures.sh` works in a Codespace.

[GitHub issue #164](https://github.com/soroban-forge-labs/soroban-gauge/issues/164)

#### 165. Guide: adding a new metric — `trivial`

A new metric touches core, runner, report, diff and docs; nothing lists the steps.

Add a section to CONTRIBUTING.md listing each file to touch, in order.

**Done when:** Someone following it adds a metric without missing a module.

[GitHub issue #165](https://github.com/soroban-forge-labs/soroban-gauge/issues/165)

#### 166. Comparison page — `trivial`

Users ask how gauge differs from `stellar contract invoke --sim-only` and from `env.cost_estimate()` in their own tests.

Write `docs/comparison.md` with a table: what each measures, when to use which.

**Done when:** Page exists and is linked from the README.

[GitHub issue #166](https://github.com/soroban-forge-labs/soroban-gauge/issues/166)

#### 167. GitLab CI and CircleCI examples — `trivial`

docs/ci.md covers GitHub Actions only.

Add equivalent GitLab CI and CircleCI snippets (measure base and head, diff, fail).

**Done when:** Snippets validate with each provider's linter or are tested in a fork.

[GitHub issue #167](https://github.com/soroban-forge-labs/soroban-gauge/issues/167)

#### 168. Benchmark gauge's own speed — `medium`

A slow `run` makes CI slow; nothing tracks it.

Add a benchmark (std `Instant` loop, no criterion needed) measuring `run` on the example config, and report it in a weekly workflow.

**Done when:** The workflow prints scenarios per second.

[GitHub issue #168](https://github.com/soroban-forge-labs/soroban-gauge/issues/168)

#### 169. Check ISSUES.md is generated — `trivial`

ISSUES.md is generated by `scripts/issues.py`; hand edits would drift.

Add a CI step running `python3 scripts/issues.py md | diff - ISSUES.md`.

**Done when:** A hand edit to ISSUES.md fails CI.

[GitHub issue #169](https://github.com/soroban-forge-labs/soroban-gauge/issues/169)

#### 170. Publish to crates.io — `medium`

`cargo install soroban-gauge` does not work.

Prepare the crates for publishing (metadata, README per crate, publish order core -> spec/report -> runner/diff -> binary) and add a tag-triggered publish workflow using a crates.io token secret.

**Done when:** A dry run (`cargo publish --dry-run` for each crate) passes in CI.

[GitHub issue #170](https://github.com/soroban-forge-labs/soroban-gauge/issues/170)

#### 171. Docker image — `medium`

CI systems without Rust need a prebuilt binary.

Add a multi-stage `Dockerfile` (build in rust image, run in distroless/debian-slim, non-root) and a workflow pushing it to GHCR on release.

**Done when:** `docker run ghcr.io/soroban-forge-labs/soroban-gauge --version` works after a release.

[GitHub issue #171](https://github.com/soroban-forge-labs/soroban-gauge/issues/171)

#### 172. Architecture diagram as an image — `trivial`

The architecture diagram is ASCII.

Add an SVG version under `docs/assets/` (hand-written SVG, text-only so the malware guard accepts it) and use it in docs/architecture.md.

**Done when:** The SVG renders on GitHub in light and dark mode.

[GitHub issue #172](https://github.com/soroban-forge-labs/soroban-gauge/issues/172)
