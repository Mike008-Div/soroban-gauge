#!/usr/bin/env python3
"""Single source for the issue backlog: renders ISSUES.md and the GitHub issues.

    python3 scripts/issues.py md      > ISSUES.md
    python3 scripts/issues.py json    > issues.json   (consumed by the filing step)

GitHub number = position in ISSUES + FIRST - 1: the issues were filed in this
order, right after Dependabot's first six PRs took #1-#6. Inside issue text,
`#@N` refers to the Nth entry and is rendered as its GitHub number.
"""
import json
import re
import sys

REPO = "https://github.com/soroban-forge-labs/soroban-gauge"

MODULES = [
    ("core", "Module 1 — Core & CLI", "crates/core, src/main.rs"),
    ("spec", "Module 2 — Spec & arguments", "crates/spec"),
    ("runner", "Module 3 — Runner", "crates/runner"),
    ("report", "Module 4 — Report", "crates/report"),
    ("diff", "Module 5 — Diff & budgets", "crates/diff"),
    ("dx", "Module 6 — DX, CI & docs", "docs/, examples/, fixtures/, .github/"),
]

# (module, effort, title, today, change, done_when)
ISSUES = [
    # ---------------- core ----------------
    ("core", "trivial", "Print the soroban-sdk version in `--version`",
     "`soroban-gauge --version` prints only the gauge version (clap's `version` attribute in `src/main.rs`). The numbers it produces depend just as much on the soroban-sdk cost model, recorded as `SDK_VERSION` in `crates/runner/src/lib.rs`.",
     "Add a `long_version` that prints both, e.g. `0.1.0 (soroban-sdk 29.0.1, report format 1)`. Take the values from `SDK_VERSION` and `REPORT_FORMAT_VERSION` rather than repeating them.",
     "`soroban-gauge --version` shows both versions and a CLI test in `tests/cli.rs` asserts it."),
    ("core", "medium", "Find gauge.toml in parent directories",
     "`run` reads `gauge.toml` from the current directory only (`DEFAULT_CONFIG_FILE` in `crates/core/src/config.rs`), so running from `src/` or a subdirectory fails with a file-not-found error.",
     "When `--config` is not given, search upward from the working directory, stopping at the filesystem root or at a directory containing `.git`. Relative `wasm` paths already resolve against the config file's directory (`GaugeConfig::wasm_path`), so they keep working.",
     "`cd examples/counter/src && soroban-gauge run` finds `../gauge.toml`. Tested in `tests/cli.rs` with a temp directory tree."),
    ("core", "medium", "Suggest the closest key for unknown gauge.toml keys",
     "Every config struct uses `deny_unknown_fields`, so `wsam = ...` fails. That is intended, but the message is the raw TOML error (`unknown field wsam, expected one of ...`) with no hint.",
     "Catch the unknown-field error in `GaugeConfig::parse` and add `did you mean \\`wasm\\`?` using edit distance against the expected fields. No new dependency: a small Levenshtein function is enough.",
     "A config with `wsam` fails with a message containing `did you mean \\`wasm\\``. Unit test in `config.rs`."),
    ("core", "high", "Measure several contracts from one gauge.toml",
     "`GaugeConfig` has exactly one `[contract]`. A repository with three contracts needs three config files and three reports.",
     "Allow `[[contract]]` entries with a `name`, and a `contract = \"name\"` key on each scenario (optional when there is only one contract). Keep the single-`[contract]` form valid. Scenario names stay unique across the file so `diff` keeps matching by name.",
     "One file measures two contracts, existing configs still parse, and docs/gauge-toml.md documents both forms. Overlaps #@27 (dependency contracts): agree on the shape there first."),
    ("core", "medium", "Add `soroban-gauge check` to validate a config without running it",
     "The only way to find a wrong argument name or type is `run`, which also executes every scenario.",
     "Add `check [-c gauge.toml]`: load the config, read the spec from the wasm, and convert every constructor, setup and scenario argument with `ContractSpec::args` using a resolver that accepts any `@name`. Report every problem, not just the first.",
     "`check` exits 0 on `examples/counter/gauge.toml` and exits 2 listing all errors on a config with two bad scenarios. Tests in `tests/cli.rs`."),
    ("core", "trivial", "Add a `--quiet` flag to `run` and `diff`",
     "`run` always prints the full table, and `diff` always prints every change. In CI, often only the exit code and the final summary line matter.",
     "Add a global `-q/--quiet` flag that suppresses the table and prints only errors and the summary line. Output written with `-o` is unaffected.",
     "`run -q` prints nothing on success; `diff -q` prints only `N metric(s) over budget.`. Tests in `tests/cli.rs`."),
    ("core", "trivial", "Generate shell completions",
     "There is no way to get tab completion for subcommands and flags.",
     "Add `soroban-gauge completions <bash|zsh|fish|powershell>` using `clap_complete`, and document it in the README install section.",
     "`soroban-gauge completions zsh` prints a completion script; a test checks each shell produces non-empty output."),
    ("core", "medium", "Environment variable substitution in gauge.toml",
     "Paths and addresses are literal. CI setups that build to a different target directory, or measure against a known deployed address, have to rewrite the file.",
     "Expand `${VAR}` and `${VAR:-default}` in string values after parsing (not in the raw text, so TOML syntax cannot be injected). An unset variable without a default is a config error naming it.",
     "`wasm = \"${WASM:-target/x.wasm}\"` works both with and without `WASM` set. Unit tests in `config.rs`; documented in docs/gauge-toml.md."),
    ("core", "trivial", "Hint at `stellar contract build` when the wasm is missing",
     "A missing wasm gives `reading target/.../x.wasm: No such file or directory (os error 2)`. New users have usually just not built the contract yet.",
     "When the wasm path does not exist, add a second line: `build it first with \\`stellar contract build\\`, or pass --wasm`. Keep exit code 2.",
     "The hint appears for a missing wasm and not for other I/O errors. CLI test."),
    ("core", "medium", "Publish a JSON Schema for gauge.toml",
     "Editors cannot autocomplete or validate gauge.toml.",
     "Derive a JSON Schema from the config types (`schemars`), commit it as `docs/gauge.schema.json`, and add a test that fails when the committed schema is out of date. Document using it with Taplo / Even Better TOML.",
     "The schema validates `examples/counter/gauge.toml`, and the up-to-date test fails when a field is added without regenerating."),
    ("core", "medium", "Tag scenarios and filter by tag",
     "`--filter` matches on name substrings only (`RunOptions::filter` in the runner). Grouping scenarios (\"storage-heavy\", \"admin\") means encoding the group into every name.",
     "Add `tags = [\"...\"]` to `Scenario` and a repeatable `--tag` flag to `run` that keeps scenarios having any of the given tags. Filtering stays in the runner next to `filter`.",
     "`run --tag storage` runs only tagged scenarios; docs updated; tests in core and runner."),
    ("core", "high", "Run every gauge.toml in a workspace",
     "Each config is run separately; a monorepo needs a loop in CI and gets several reports.",
     "Add `run --all [dir]`: find every `gauge.toml` under `dir` (skipping `target/`), run each, and print one table grouped by config. Decide (and record in an ADR) how the combined JSON report looks so `diff` can compare two combined reports.",
     "`run --all .` in a tree with two configs measures both; an ADR describes the combined report; `diff` handles it."),

    # ---------------- spec ----------------
    ("spec", "medium", "Support U256 and I256 arguments",
     "`convert::value` returns `arguments of type U256 are not supported yet` for 256-bit integers (`crates/spec/src/convert.rs`).",
     "Parse decimal strings (and `0x` hex) into `UInt256Parts` / `Int256Parts` (hi_hi, hi_lo, lo_hi, lo_lo). No big-integer dependency is needed if you parse hex directly and do decimal by repeated multiply-add on four u64 limbs.",
     "Round-trip tests for 0, 1, 2^64, 2^128, 2^255-1 (and the I256 minimum) against hand-computed parts."),
    ("spec", "medium", "Support MuxedAddress arguments",
     "`MuxedAddress` parameters are rejected as unsupported.",
     "Accept an `M...` strkey, and `@name:<id>` meaning the generated account `@name` muxed with id `<id>`. The resolver trait will need a muxed variant; keep `@name` resolution in the runner.",
     "A test converts both forms. Verify the ScVal encoding for muxed addresses against the stellar-xdr version in Cargo.lock and say how you verified it in the PR."),
    ("spec", "trivial", "Test and document non-string map keys",
     "`convert::key` turns a TOML table key into the map's key type, special-casing only `bool`. Integer and Address keys go through `value()` as strings. That should work, but nothing tests it.",
     "Add tests for `Map<u32, _>`, `Map<Address, _>` (with `@alice` keys) and `Map<Symbol, _>`, and add an example to docs/gauge-toml.md.",
     "Three new tests pass and the docs show a `Map<Address, i128>` example."),
    ("spec", "medium", "Read large arguments from a file",
     "Arguments live inline in gauge.toml. A `Vec` of 500 items or a big struct makes the file unreadable.",
     "Allow `args_file = \"args/batch.json\"` (JSON, same shapes as inline TOML) on scenarios and setup steps, mutually exclusive with `args`. Resolve the path relative to the config file. Convert JSON to `toml::Value` (or generalise the converter) so the type rules stay identical.",
     "A scenario using `args_file` measures the same as the inline equivalent. Needs a small change in core's `Scenario`/`Step` too: say so in the PR."),
    ("spec", "trivial", "Add `list --json`",
     "`soroban-gauge list` prints signatures for humans only. Tooling (editor plugins, scripts generating configs) has to parse text.",
     "Derive `Serialize` for `Function` and `Param` and add `--json` to `list`, printing `{ \"constructor\": ..., \"functions\": [...] }`.",
     "`list --json fixtures/counter.wasm | jq '.functions[].name'` lists the functions. CLI test."),
    ("spec", "trivial", "Show function docs in `list`",
     "`ContractSpec::functions()` reads each function's doc comment into `Function.doc`, but `list` never prints it. The counter's `increment` has a doc comment that is invisible.",
     "Print the first line of the doc under each signature, indented. Add `--no-docs` to turn it off.",
     "`list fixtures/counter.wasm` shows `Adds \\`by\\` to \\`user\\`'s counter...` under `increment`. CLI test."),
    ("spec", "trivial", "`init`: leave out Option parameters",
     "`skeleton::placeholder` writes a value for `Option<T>` parameters as if they were required, so generated configs always pass `Some`.",
     "Leave Option parameters out of the generated `args` table (the converter already treats a missing Option as `None`) and add a TOML comment listing them, e.g. `# optional: memo (Option<String>)`.",
     "Skeleton test for a spec with an Option parameter; the generated file still parses and runs."),
    ("spec", "trivial", "`init`: valid placeholders for unions and maps",
     "`skeleton::placeholder` writes `\"TODO\"` for union types and `{}` for maps. `\"TODO\"` fails at run time with `has no case TODO`.",
     "For a union, use its first case: `\"Case\"` for a unit case, `[\"Case\", <placeholders>]` for a tuple case. For a map, emit one example entry using placeholders for key and value.",
     "A unit test builds a spec with a union and a map parameter (construct the `ScSpecEntry` values in the test; no new fixture needed) and checks the skeleton converts without errors."),
    ("spec", "trivial", "Clear error for a wasm with no contract spec",
     "A wasm without a `contractspecv0` section (not a Soroban contract, or a stripped one) gives the raw `reading contract spec from wasm: ...` error from soroban-spec.",
     "Detect the missing section and say so: `no contractspecv0 section: is this a Soroban contract built with stellar contract build?`.",
     "Test with a minimal valid wasm module (8-byte header) asserting the new message."),
    ("spec", "high", "Use a setup step's return value as an argument",
     "Setup steps' return values are discarded (`invoke` in `crates/runner/src/lib.rs` returns `()`). Contracts that return ids (`create_plan` -> `plan_id`) force scenarios to guess the id.",
     "Allow `\"$setup.N\"` (the return value of setup step N, 1-based) wherever an argument is expected. The runner keeps return values as `ScVal`; the converter accepts a pre-built `ScVal` when the literal matches and checks it against the parameter type.",
     "A scenario passes the id returned by its first setup step. Touches spec and runner: coordinate with the runner owner before starting."),
    ("spec", "medium", "Bytes arguments from a file",
     "`Bytes`/`BytesN` arguments must be inline hex. Measuring an `upgrade(wasm_hash)` or a function taking a large blob means pasting kilobytes of hex.",
     "Accept `\"@file:path\"` for `Bytes`/`BytesN`, reading the file relative to the config. `BytesN` still checks the length. The converter stays free of I/O by taking a file-reader callback, like `AddressResolver`.",
     "A test reads a 32-byte file into `BytesN<32>`; a wrong-length file errors with both lengths."),
    ("spec", "trivial", "Explain invalid Symbol values",
     "An invalid Symbol (too long or with `-`) gives `\\`my-sym\\` is not a valid Symbol`, without saying what is valid.",
     "Say the rule: at most 32 characters from `a-zA-Z0-9_`. Name the first offending character when there is one.",
     "Unit tests for a too-long symbol and one containing `-`."),

    # ---------------- runner ----------------
    ("runner", "high", "Measure with real signatures instead of mocked auth",
     "Every scenario calls `env.mock_all_auths()` (`measure` in `crates/runner/src/lib.rs`), so signature verification is never counted. For account contracts and multi-party flows that is most of the cost (docs/accuracy.md).",
     "Add `auth = \"mock\" | \"signed\"` (per scenario, default `mock`). In `signed` mode, `@name` accounts get ed25519 keys and the runner builds and signs the `SorobanAuthorizationEntry`s for the call (record the auth tree first with a mocked dry run, then sign it). Write an ADR.",
     "A `signed` scenario reports more instructions than the same `mock` one, and docs/accuracy.md is updated. Research first: comment on the issue with your plan before writing code."),
    ("runner", "medium", "Set ledger time and sequence per scenario",
     "Scenarios run at the test host's default ledger (timestamp 0). Contracts that check time (vesting, subscriptions, expiries) cannot be measured on their time-dependent path.",
     "Add `[scenario.ledger]` with `timestamp` and `sequence` (and the same on individual setup steps, applied before that step). Use `env.ledger().set_timestamp` / `set_sequence_number` from soroban-sdk's `testutils::Ledger`.",
     "A test contract call that depends on time measures differently at two timestamps. Needs the config fields in core: mention it in the PR."),
    ("runner", "high", "Register dependency contracts (e.g. a token)",
     "Only the contract under test is registered. A contract that calls a token or an oracle cannot be measured on any path that makes that call.",
     "Add `[[contract.deps]]` entries (`name`, `wasm`, optional `constructor`), registered before the main contract and addressable as `@name`. Add a fixture of a minimal token example to test it.",
     "A scenario calling a function that calls the dependency succeeds and its instructions include the cross-contract call. Overlaps #@4 and #@28: agree on the alias syntax with them."),
    ("runner", "medium", "Stellar Asset Contract tokens in scenarios",
     "Many contracts take a SEP-41 token. Measuring them needs a token whose behaviour matches the network's SAC.",
     "Add `[[contract.tokens]] name = \"usdc\"` which calls `env.register_stellar_asset_contract_v2`, exposes it as `@usdc`, and `mint = { \"@alice\" = \"1000\" }` to fund accounts before setup runs.",
     "A scenario that transfers `@usdc` between generated accounts succeeds. Documented in docs/gauge-toml.md."),
    ("runner", "medium", "Record the return value of the measured call",
     "`invoke` discards the result, so a scenario that \"works\" but returns the wrong thing looks fine.",
     "Add an optional `return_value` to `ScenarioResult` (additive, no format version bump) holding the result as JSON (stellar-xdr's serde form). Show it in `--format json` only.",
     "The counter's `increment` scenario records `{\"u32\": 1}` (or the equivalent serde form). Touches core's report type: additive only."),
    ("runner", "high", "Explain where instructions go (`--explain`)",
     "Reports say how many instructions a call used, not on what. soroban-sdk exposes `env.cost_estimate().budget().tracker(ContractCostType)`, which is per-cost-type data that gauge throws away.",
     "Add `run --explain <scenario>` printing the top cost types (VM instantiation, host function calls, storage, crypto...) for that scenario's measured call. Read it right after the call, before the `Env` is dropped.",
     "`run --explain increment` on the example prints a ranked list whose CPU column sums to within a few percent of the reported instructions."),
    ("runner", "medium", "Make the panic-hook swap safe under parallel tests",
     "`run_scenario` replaces the process-wide panic hook for every scenario (`panic::take_hook` / `set_hook`). `cargo test` runs tests on several threads, so one test can restore another's hook mid-run and print a panic it meant to hide, or hide a real test panic.",
     "Install the silent hook once per `run()` call (or behind a `std::sync::Once` with a thread-local \"inside a scenario\" flag that the hook checks), and never leave a different thread's panics silenced.",
     "A test running two `run()` calls on separate threads keeps panic output from unrelated threads. Document the approach in a comment."),
    ("runner", "medium", "Scenarios that are expected to fail",
     "A scenario whose call returns an error makes `run` exit 3. Failure paths (`by = 0` -> `ZeroIncrement`) cost something too, and should be measurable.",
     "Add `expect_error = <code>` (contract error code) to `Scenario`. When set, the call must fail with that error. Resources are still read from `cost_estimate()` after the failed call, and the scenario is `ok`; any other outcome is a failure.",
     "The counter's zero-increment path can be measured, a wrong code fails, and docs/gauge-toml.md documents it. Touches core's `Scenario`."),
    ("runner", "medium", "Run scenarios in parallel",
     "Scenarios run one after another. Each has its own `Env` (ADR 004), so they are independent.",
     "Run them on a thread pool (std threads with a work queue are enough; `Env` is not `Send`, so create it inside the worker). Keep report order equal to config order. Add `--jobs N` (default: number of CPUs).",
     "The example's report is byte-identical with `--jobs 1` and `--jobs 8`; a test asserts it."),
    ("runner", "trivial", "Say which network limit a scenario exceeded",
     "When a call exceeds the mainnet per-transaction limits (enforced by default), the scenario fails with the host's raw error, which makes it hard to see it was a limit and which one.",
     "Detect the resource-limit error and rewrite it as `exceeds mainnet limit for <resource> (<used> > <limit>); use --no-network-limits to measure anyway`.",
     "A test using `increment_many` with enough users to exceed a limit gets the new message (or pick a smaller limit through an internal option so the test stays fast)."),
    ("runner", "medium", "Show usage as a share of the network limit",
     "A reader cannot tell whether 1.2M instructions is a lot. The mainnet per-transaction limits are known (`InvocationResourceLimits::mainnet()` in soroban-sdk).",
     "Add `limits_pct` to `ScenarioResult` (additive): each limited metric as a percentage of the mainnet limit. Show the highest one as a `% of limit` column in the table.",
     "The example table shows a `% of limit` column. Touches core (report type) and report (column): coordinate."),
    ("runner", "high", "Start scenarios from a ledger snapshot",
     "State comes only from setup steps. Measuring against realistic state (a pool with 10k positions) would need thousands of setup calls.",
     "Allow `[contract] snapshot = \"state.json\"`, loaded with `Env::from_ledger_snapshot_file`, and point scenarios at an already deployed contract id from it instead of registering the wasm.",
     "A scenario runs against a snapshot produced by `stellar snapshot create`. Document how to make one. Write an ADR: this changes ADR 004's \"fresh host\" story."),

    # ---------------- report ----------------
    ("report", "medium", "Choose table columns with `--columns`",
     "The table shows a fixed set of columns (`COLUMNS` in `crates/report/src/lib.rs`). Rent metrics never show, and some users only care about instructions and fee.",
     "Add `--columns instructions,fee_total,write_bytes` accepting any metric name (`Resources::METRICS` plus `fee_total`), with the current set as the default.",
     "`run --columns instructions` prints two columns (scenario + instructions); unknown names are an error that lists the valid ones."),
    ("report", "trivial", "Show fees in XLM",
     "Fees are printed in stroops. `28,658,563` is easier to judge as `2.8658563 XLM`.",
     "Add `--fee-unit stroops|xlm` (default stroops) to `run`, formatting with 7 decimal places for XLM. JSON output stays in stroops.",
     "Table and Markdown show XLM with the flag; JSON is unchanged. Tests in the report crate."),
    ("report", "trivial", "Fold failure details in Markdown output",
     "Markdown output lists every failure message as a bullet. Long host errors make PR comments hard to read.",
     "Wrap the failure and limit-violation lines in a `<details><summary>N failed</summary>` block in Markdown only.",
     "Markdown for a report with failures contains `<details>`; the table format is unchanged."),
    ("report", "trivial", "CSV output",
     "There is no format that drops straight into a spreadsheet.",
     "Add `--format csv`: a header row with every metric name and fee field, one row per scenario, empty cells for failed scenarios. Quote fields containing commas or quotes.",
     "`run -f csv` output parses with a CSV reader in a test, with one row per scenario."),
    ("report", "medium", "Self-contained HTML report",
     "Sharing results with non-developers means pasting a terminal table.",
     "Add `--format html`: one file with inline CSS and SVG bar charts per metric, no external assets and no JavaScript. Escape scenario names.",
     "`run -f html -o -` produces a file that renders offline; a test checks scenario names are escaped (`<script>` as a name)."),
    ("report", "trivial", "Sort the table with `--sort`",
     "Rows are in config order. Finding the most expensive call means reading every row.",
     "Add `--sort <metric>` (descending) to `run`; config order stays the default. Failed scenarios go last.",
     "`run --sort instructions` puts `increment_many: 10 users` first on the example."),
    ("report", "trivial", "Colour terminal output",
     "Over-limit and failed rows look like the others.",
     "Colour failed rows red and over-limit rows yellow with plain ANSI codes (no dependency), only when stdout is a terminal and `NO_COLOR` is unset. Add `--color auto|always|never`.",
     "`--color always` output contains the ANSI codes; piping (`| cat`) contains none. Tests use `always`/`never`."),
    ("report", "trivial", "Fee breakdown view",
     "The JSON report has a per-resource fee breakdown (`Fee`), but there is no way to see it without reading the JSON.",
     "Add `run --breakdown`, printing a second table with each `Fee` field per scenario.",
     "On the example it shows `temporary_entry_rent` dominating `increment`, matching docs/metrics.md."),
    ("report", "medium", "JUnit XML output",
     "CI systems that render test results (GitLab, Jenkins, Buildkite) cannot show scenarios.",
     "Add `--format junit`: one `<testcase>` per scenario with metrics as `<property>`s. Failed scenarios become `<failure>`s, limit violations `<failure type=\"limit\">`.",
     "Output validates against the common JUnit schema in a test (check structure, no schema dependency needed)."),
    ("report", "trivial", "Truncate long scenario names",
     "Long scenario names push the numeric columns off narrow terminals.",
     "Add `--width N` (default: the `COLUMNS` env var or 120) and truncate the first column with `…` so the table fits. Markdown and JSON never truncate.",
     "Table output with a 200-character name fits in 120 columns; Markdown keeps the full name."),

    # ---------------- diff ----------------
    ("diff", "trivial", "Show only regressions with `--only-regressions`",
     "`diff` lists every changed metric. Unrelated noise such as `fee_total +0.00%` hides the over-budget lines (see the README example).",
     "Add `--only-regressions` to print only over-budget rows (summary and notes unchanged).",
     "On the README example, the flag prints just the three over-budget rows."),
    ("diff", "medium", "Ignore tiny absolute changes",
     "A metric that moves from 207 to 208 stroops is a 0.48% change, which is noise. With a 0% budget (`write_bytes = 0.0` in the example) any one-byte change fails.",
     "Add `[budget.min_abs_change]` per metric (e.g. `fee_total = 100`): changes smaller than this are not listed and never fail. Validate the names like `budget.metrics`.",
     "Unit tests in the diff crate; the option is documented. Touches core's `Budget`."),
    ("diff", "medium", "Per-scenario budgets",
     "Budgets are global (`[budget]`). One known-volatile scenario forces a looser budget for everything.",
     "Allow `[scenario.budget]` with `max_increase_pct` and `metrics`, taking precedence over the global budget for that scenario. `compare` looks the scenario's budget up by name.",
     "A scenario with its own 50% budget passes a 20% growth while the global 5% still fails another scenario. Touches core's `Scenario`."),
    ("diff", "medium", "Pair renamed scenarios",
     "Renaming a scenario shows it as removed plus new, so its regression is never compared.",
     "When a removed and an added scenario have the same `fn` and identical arguments (store a hash of the converted arguments in the report: an additive field), pair them, compare them, and note `renamed from ...`.",
     "A test with a renamed scenario reports changes rather than added/removed."),
    ("diff", "trivial", "`--fail-on-removed`",
     "Deleting a scenario silently drops it from the comparison, which is an easy way to hide a regression.",
     "Add `--fail-on-removed`: exit 1 if any baseline scenario is missing from the new report.",
     "CLI test: removing a scenario fails only with the flag."),
    ("diff", "medium", "Budget for wasm size",
     "Reports record `wasm.size_bytes`, but `diff` ignores it. Wasm size drives upload cost and the per-call cost of loading the contract.",
     "Compare `wasm.size_bytes` and report it as a pseudo-scenario row `(wasm)` with metric `size_bytes`, governed by a new `budget.wasm_size_pct`.",
     "A head report with a 10% larger wasm fails at the default 5% budget. Touches core's `Budget`."),
    ("diff", "trivial", "Group improvements and regressions in Markdown",
     "Markdown diff output is one table mixing over-budget, within-budget and improved rows.",
     "In Markdown, render three sections: over budget, within budget, improved, each with its own table and skipped when empty.",
     "Markdown for a mixed diff has the three headings in that order."),
    ("diff", "high", "`soroban-gauge history`: trends across many reports",
     "`diff` compares exactly two reports. There is no view of how a function's cost moved over the last 30 merges.",
     "Add `history <report>...` (ordered, e.g. CI artifacts by date) printing, per scenario and chosen metric, the series and the overall change, in table and Markdown (an ASCII sparkline is enough).",
     "`history r1.json r2.json r3.json --metric instructions` prints one row per scenario with three values."),
    ("diff", "trivial", "Summary object in JSON diff output",
     "`diff -f json` has the raw lists. Consumers have to count regressions and improvements themselves.",
     "Add `summary: { regressions, improvements, within_budget, added, removed }` to the JSON output (additive).",
     "A unit test checks the counts on a mixed diff."),

    # ---------------- dx ----------------
    ("dx", "medium", "Second example contract with structs and i128",
     "`examples/counter` only takes `Address`, `u32` and `Vec<Address>`, so struct, union, enum and i128 conversion is tested only in unit tests, never end to end.",
     "Add `examples/escrow` (or similar) with a `#[contracttype]` struct argument, an enum, a union and i128 amounts, a fixture built by `scripts/build-fixtures.sh`, a `gauge.toml`, and runner tests using it.",
     "`cargo test --workspace` measures every scenario in the new example; `fixtures.yml` covers the new fixture."),
    ("dx", "medium", "Release binaries for Linux, macOS and Windows",
     "Installing means `cargo install --git`, which compiles soroban-sdk and takes minutes in CI.",
     "Add a `release.yml` that builds on a `v*` tag for x86_64/aarch64 Linux and macOS and x86_64 Windows, uploads archives to the GitHub release, and add `[package.metadata.binstall]` so `cargo binstall soroban-gauge` works. soroban-forge's `release.yml` is a good reference.",
     "A test tag on a fork produces all archives; docs/releasing.md is updated."),
    ("dx", "medium", "Reusable GitHub Action",
     "Users copy `.github/workflows/gauge.yml` and edit it.",
     "Add a composite `action.yml` at the repository root with inputs `config`, `wasm`, `base-wasm` and `fail-on-regression`, and outputs `regressions` and `report-path`. It installs a pinned soroban-gauge, runs, diffs and writes the job summary. Use it in this repo's own `gauge.yml`.",
     "`gauge.yml` uses `uses: ./` and still passes; docs/ci.md shows the one-step usage. Depends on #@57 for fast installs."),
    ("dx", "medium", "Sticky PR comment with the cost diff",
     "The diff goes to the job summary, which reviewers rarely open.",
     "Post (and update on later pushes) one PR comment with the Markdown diff. Fork PRs have a read-only token, so do it from a separate `workflow_run` workflow that downloads the diff artifact and never checks out PR code.",
     "A PR from a fork gets a comment that updates on the next push; the workflow has a comment explaining why it is safe."),
    ("dx", "trivial", "Tutorial: measuring a token contract",
     "The docs explain options but there is no walkthrough from an empty contract to a CI budget.",
     "Write `docs/tutorial.md`: create a token with `soroban-forge new my-token --template token`, `stellar contract build`, `soroban-gauge init`, fix the arguments, add setup steps for `mint`, run, commit a baseline, and break the budget on purpose.",
     "A newcomer can follow it end to end; every command shown was run and its output pasted."),
    ("dx", "medium", "Docs site with mdBook",
     "Docs are Markdown files on GitHub only.",
     "Add `book.toml` and `docs/SUMMARY.md`, plus a workflow that builds the book on PRs and deploys to GitHub Pages from `main`. Add a link check.",
     "The site builds in CI and every page in docs/ is reachable from SUMMARY.md."),
    ("dx", "trivial", "Terminal recording in the README",
     "The README shows text output only.",
     "Record `init` -> `run` -> `diff` with asciinema (or a GIF made with vhs) and embed it near the top. Keep the recording under 30 seconds.",
     "The README shows the recording, and the file is under 2 MB (it must pass the malware guard's binary-file rule: put it under `docs/assets/` and update the guard's allowlist in the same PR)."),
    ("dx", "medium", "Homebrew tap",
     "macOS users expect `brew install`.",
     "Add a formula in a `homebrew-tap` directory (soroban-forge-labs keeps soroban-forge's tap the same way) that installs the release archive, plus a workflow that bumps it on release.",
     "`brew install soroban-forge-labs/tap/soroban-gauge` works after a release. Depends on #@57."),
    ("dx", "trivial", "Troubleshooting guide",
     "Common errors (`@self` in constructor arguments, missing spec, network limits, a different SDK version in `diff`) are explained only in code.",
     "Write `docs/troubleshooting.md`: each error message as a heading, what it means and the fix. Link it from the README and from `GaugeError` docs.",
     "Every error string a user can hit from `crates/*/src` has an entry (check with grep and list them in the PR)."),
    ("dx", "trivial", "Using soroban-gauge with soroban-forge projects",
     "soroban-forge scaffolds contracts with CI (`ci-init`), but nothing explains how to add cost budgets to that CI.",
     "Write `docs/with-soroban-forge.md`: run `soroban-gauge init` in a forge project, and add the gauge job next to the workflows `soroban-forge ci-init` writes. Do not add code that depends on soroban-forge; the projects stay independent.",
     "The guide was followed in a freshly generated forge project, and the job ran green."),
]

# Issues that are a good first contribution: one file, obvious finished state.
WHERE_TO_START = [1, 9, 17, 18, 24, 38, 42, 47, 51, 64]  # positions, not numbers

FIRST = 7  # PRs #1-#6 (Dependabot) were opened before the issues were filed


def number_of(idx):
    return idx + FIRST


def refs(text):
    """Turn `#@N` (the Nth issue in ISSUES) into its GitHub number."""
    return re.sub(r'#@(\d+)', lambda m: f"#{number_of(int(m.group(1)) - 1)}", text)

def labels(module, effort):
    out = [f"module:{module}", effort, "Stellar Wave"]
    if effort == "trivial":
        out.append("good first issue")
    return out

def body(module, effort, today, change, done):
    mod = next(m for m in MODULES if m[0] == module)
    return (
        f"**Module:** {mod[1]} (`{mod[2]}`) · **Effort:** {effort}\n\n"
        f"### Today\n\n{today}\n\n"
        f"### Change\n\n{change}\n\n"
        f"### Done when\n\n{done}\n\n"
        "---\n"
        "Comment to claim this issue and **wait to be assigned** before starting. "
        "Read [CONTRIBUTING.md](" + REPO + "/blob/main/CONTRIBUTING.md) first: keep the PR inside the module, "
        "add tests, and put `Closes #N` in the description."
    )

def render_md():
    counts = {}
    for m, e, *_ in ISSUES:
        counts.setdefault(m, {"trivial": 0, "medium": 0, "high": 0})[e] += 1
    lines = [
        "# Issues",
        "",
        f"{len(ISSUES) + len(ISSUES2)} scoped issues (round one #{FIRST}–#{FIRST + len(ISSUES) - 1}, round two #{FIRST2}–#{FIRST2 + len(ISSUES2) - 1}), grouped by module and tagged **trivial** / **medium** /",
        "**high** by implementation effort, not by importance.",
        "",
        "Every issue says what is true today, what to change, and how you know it is",
        "done. They are grounded in code that exists: where an issue names a function or",
        "a file, it is a real one in this repository.",
        "",
        f"**All of them are filed as [GitHub issues]({REPO}/issues), and the numbers",
        "match.** Issue #10 here is issue #10 on GitHub. This file is the readable index;",
        "GitHub is where claiming, assignment and discussion happen. Labels there mirror",
        "this file: `module:core` … `module:dx` and `trivial` / `medium` / `high`.",
        "",
        "## Where to start",
        "",
        "New here? These need one file each and have an obvious finished state: "
        + ", ".join(f"[#{number_of(n-1)}]({REPO}/issues/{number_of(n-1)})" for n in WHERE_TO_START)
        + f". The [`good first issue`]({REPO}/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) label has the rest.",
        "",
        refs("Want to move the needle most? **#@25** (real signatures instead of mocked auth) and"),
        refs("**#@27** (dependency contracts) are the two real ceilings on what soroban-gauge can"),
        refs("measure. **#@56** (an example with richer argument types) is the biggest test gap."),
        "",
        "| Module | Issues | trivial | medium | high |",
        "|---|---|---|---|---|",
    ]
    tot = {"trivial": 0, "medium": 0, "high": 0}
    for key, name, paths in MODULES:
        nums = [number_of(i) for i, x in enumerate(ISSUES) if x[0] == key]
        c = counts[key]
        for k in tot:
            tot[k] += c[k]
        lines.append(f"| {name} (`{paths}`) | {nums[0]}–{nums[-1]} | {c['trivial']} | {c['medium']} | {c['high']} |")
    lines.append(f"| **Total** | **{len(ISSUES)}** | **{tot['trivial']}** | **{tot['medium']}** | **{tot['high']}** |")
    lines += ["", "**Claim before you start.** Comment on the GitHub issue and wait to be assigned:",
              "several issues overlap, and each one says so where it does.", ""]
    for key, name, paths in MODULES:
        lines += ["---", "", f"## {name} (`{paths}`)", ""]
        for i, (m, e, title, today, change, done) in enumerate(ISSUES):
            if m != key:
                continue
            n = number_of(i)
            lines += [f"### {n}. {title} — `{e}`", "", refs(today), "", refs(change), "",
                      f"**Done when:** {refs(done)}", "", f"[GitHub issue #{n}]({REPO}/issues/{n})", ""]
    return "\n".join(lines).rstrip() + "\n"

from issues_round2 import ISSUES2  # noqa: E402

FIRST2 = 73  # PR #72 sits between the two rounds


def render_round2():
    counts = {}
    for m, e, *_ in ISSUES2:
        counts.setdefault(m, {"trivial": 0, "medium": 0, "high": 0})[e] += 1
    lines = ["", "---", "", "## Round two", "",
             f"{len(ISSUES2)} more issues, #{FIRST2}–#{FIRST2 + len(ISSUES2) - 1}, filed after the first round",
             "and the CI fixes in PR #72. Same rules: claim on GitHub, wait to be assigned.", "",
             "| Module | trivial | medium | high |", "|---|---|---|---|"]
    for key, name, paths in MODULES:
        c = counts.get(key, {"trivial": 0, "medium": 0, "high": 0})
        lines.append(f"| {name} | {c['trivial']} | {c['medium']} | {c['high']} |")
    lines.append("")
    for key, name, paths in MODULES:
        lines += [f"### {name} (`{paths}`) — round two", ""]
        for i, (m, e, title, today, change, done) in enumerate(ISSUES2):
            if m != key:
                continue
            n = FIRST2 + i
            lines += [f"#### {n}. {title} — `{e}`", "", refs(today), "", refs(change), "",
                      f"**Done when:** {refs(done)}", "", f"[GitHub issue #{n}]({REPO}/issues/{n})", ""]
    return "\n".join(lines).rstrip() + "\n"


if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else "md"
    if mode == "md":
        sys.stdout.write(render_md() + render_round2())
    elif mode == "json":
        out = []
        for i, (m, e, title, today, change, done) in enumerate(ISSUES):
            out.append({"number": number_of(i), "title": f"{m}: {title}",
                        "labels": labels(m, e), "body": body(m, e, refs(today), refs(change), refs(done))})
        json.dump(out, sys.stdout, indent=1)
    elif mode == "json2":
        out = []
        for i, (m, e, title, today, change, done) in enumerate(ISSUES2):
            out.append({"number": FIRST2 + i, "title": f"{m}: {title}",
                        "labels": labels(m, e), "body": body(m, e, refs(today), refs(change), refs(done))})
        json.dump(out, sys.stdout, indent=1)
    else:
        sys.exit("usage: issues.py md|json|json2")
