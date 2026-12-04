use std::path::Path;

use super::*;

fn wasm() -> Vec<u8> {
    std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/counter.wasm"
    ))
    .unwrap()
}

fn config(scenarios: &str) -> GaugeConfig {
    let text = format!(
        "[contract]\nwasm = \"counter.wasm\"\nconstructor = {{ admin = \"@admin\" }}\n{scenarios}"
    );
    GaugeConfig::parse(&text, Path::new("gauge.toml")).unwrap()
}

fn run_one(scenarios: &str) -> ScenarioResult {
    let r = run(&config(scenarios), &wasm(), &RunOptions::default());
    r.scenarios.into_iter().next().unwrap()
}

#[test]
fn measures_a_call() {
    let s = run_one(
        "[[scenario]]\nname = \"inc\"\nfn = \"increment\"\nargs = { user = \"@alice\", by = 1 }\n",
    );
    assert_eq!(s.status, Status::Ok, "{:?}", s.error);
    let r = s.resources.unwrap();
    assert!(r.instructions > 0);
    assert!(r.write_entries >= 1, "{r:?}");
    assert!(r.contract_events_size_bytes > 0, "{r:?}");
    assert!(s.fee.unwrap().total > 0);
}

#[test]
fn measurements_are_deterministic() {
    let sc =
        "[[scenario]]\nname = \"inc\"\nfn = \"increment\"\nargs = { user = \"@alice\", by = 1 }\n";
    let mut a = run(&config(sc), &wasm(), &RunOptions::default());
    let mut b = run(&config(sc), &wasm(), &RunOptions::default());
    // Wall-clock time is the one field allowed to differ.
    for r in [&mut a, &mut b] {
        for s in &mut r.scenarios {
            s.elapsed_ms = None;
        }
    }
    assert_eq!(a, b);
}

#[test]
fn every_scenario_is_timed_but_not_compared() {
    let r = run(
        &config("[[scenario]]\nname = \"a\"\nfn = \"admin\"\n[[scenario]]\nname = \"bad\"\nfn = \"nope\"\n"),
        &wasm(),
        &RunOptions::default(),
    );
    assert!(r.scenarios.iter().all(|s| s.elapsed_ms.is_some()));
    // diff reads metrics through Report::metric, which does not know it.
    assert_eq!(r.metric("a", "elapsed_ms"), None);
}

#[test]
fn setup_steps_change_what_is_measured() {
    // A second increment updates an existing entry instead of creating it.
    let first = run_one(
        "[[scenario]]\nname = \"first\"\nfn = \"increment\"\nargs = { user = \"@alice\", by = 1 }\n",
    );
    let second = run_one(
        "[[scenario]]\nname = \"second\"\nfn = \"increment\"\nargs = { user = \"@alice\", by = 1 }\nsetup = [{ fn = \"increment\", args = { user = \"@alice\", by = 1 } }]\n",
    );
    assert_eq!(second.status, Status::Ok, "{:?}", second.error);
    assert_ne!(first.resources, second.resources);
}

#[test]
fn cost_grows_with_input_size() {
    let small = run_one(
        "[[scenario]]\nname = \"s\"\nfn = \"increment_many\"\nargs = { users = [\"@a\"] }\n",
    );
    let big = run_one(
        "[[scenario]]\nname = \"b\"\nfn = \"increment_many\"\nargs = { users = [\"@a\", \"@b\", \"@c\", \"@d\"] }\n",
    );
    assert!(big.resources.unwrap().instructions > small.resources.unwrap().instructions);
}

#[test]
fn contract_error_is_a_failed_scenario_not_a_crash() {
    let s = run_one(
        "[[scenario]]\nname = \"zero\"\nfn = \"increment\"\nargs = { user = \"@alice\", by = 0 }\n",
    );
    assert_eq!(s.status, Status::Failed);
    assert!(s.error.unwrap().contains("returned an error"));
}

#[test]
fn bad_arguments_fail_the_scenario_with_a_message() {
    let s = run_one(
        "[[scenario]]\nname = \"x\"\nfn = \"increment\"\nargs = { user = \"alice\", by = 1 }\n",
    );
    assert_eq!(s.status, Status::Failed);
    assert!(s.error.unwrap().contains("is not an address"));
}

#[test]
fn self_resolves_to_the_contract() {
    let s = run_one("[[scenario]]\nname = \"x\"\nfn = \"get\"\nargs = { user = \"@self\" }\n");
    assert_eq!(s.status, Status::Ok, "{:?}", s.error);
}

#[test]
fn limits_are_checked() {
    let s = run_one(
        "[[scenario]]\nname = \"inc\"\nfn = \"increment\"\nargs = { user = \"@a\", by = 1 }\n[scenario.limits]\ninstructions = 1\nfee_total = 1\n",
    );
    assert_eq!(s.limit_violations.len(), 2, "{:?}", s.limit_violations);
}

#[test]
fn filter_selects_scenarios() {
    let cfg = config(
        "[[scenario]]\nname = \"read\"\nfn = \"get\"\nargs = { user = \"@a\" }\n[[scenario]]\nname = \"write\"\nfn = \"increment\"\nargs = { user = \"@a\", by = 1 }\n",
    );
    let r = run(
        &cfg,
        &wasm(),
        &RunOptions {
            filter: Some("wri".into()),
            ..Default::default()
        },
    );
    assert_eq!(r.scenarios.len(), 1);
    assert_eq!(r.scenarios[0].name, "write");
}

#[test]
fn report_records_wasm_identity() {
    let r = run(
        &config("[[scenario]]\nname = \"a\"\nfn = \"admin\"\n"),
        &wasm(),
        &RunOptions::default(),
    );
    assert_eq!(r.wasm.size_bytes, wasm().len() as u64);
    assert_eq!(r.wasm.sha256.len(), 64);
}

#[test]
fn sdk_version_constant_matches_cargo_toml() {
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml")).unwrap();
    assert!(
        manifest.contains(&format!("soroban-sdk = {{ version = \"={SDK_VERSION}\"")),
        "update SDK_VERSION when bumping soroban-sdk"
    );
}

#[test]
fn multi_line_errors_keep_the_first_line() {
    assert_eq!(split_first_line("one line"), ("one line".to_string(), None));
    assert_eq!(
        split_first_line("host panicked: boom\n  event 1\n  event 2\n"),
        (
            "host panicked: boom".to_string(),
            Some("event 1\n  event 2".to_string())
        )
    );
    assert_eq!(
        split_first_line("trailing\n\n"),
        ("trailing".to_string(), None)
    );
}

#[test]
fn records_events_of_the_measured_call_only() {
    // The setup step also emits `Incremented`; only the measured call's
    // event may be recorded.
    let s = run_one(
        "[[scenario]]\nname = \"inc\"\nfn = \"increment\"\nargs = { user = \"@alice\", by = 1 }\nsetup = [{ fn = \"increment\", args = { user = \"@alice\", by = 1 } }]\n",
    );
    assert_eq!(s.status, Status::Ok, "{:?}", s.error);
    assert_eq!(s.events.len(), 1, "{:?}", s.events);
    assert_eq!(s.events[0].topics, vec!["incremented", "address"]);

    let read = run_one("[[scenario]]\nname = \"get\"\nfn = \"get\"\nargs = { user = \"@a\" }\n");
    assert!(read.events.is_empty());
}
