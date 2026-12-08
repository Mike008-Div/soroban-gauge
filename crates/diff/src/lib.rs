//! Compares a baseline report with a new one, metric by metric, and decides
//! whether the change fits the budget.
//!
//! Scenarios are matched by name. A metric regresses when it grows by more
//! than the budget allows; any growth from a baseline of zero is a
//! regression unless that metric's budget is unlimited (not expressible in
//! v0.1, see ISSUES.md). Decreases are always fine and are reported as
//! improvements.

use serde::Serialize;
use soroban_gauge_core::{Budget, Report, Resources};
use soroban_gauge_report::{group, Format, Table};

/// Metrics compared by `diff`, in display order.
pub fn compared_metrics() -> Vec<&'static str> {
    let mut m = vec!["fee_total"];
    m.extend(Resources::METRICS);
    m
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Change {
    pub scenario: String,
    pub metric: String,
    pub base: i64,
    pub head: i64,
    /// Percent change from base; `None` when base is zero.
    pub pct: Option<f64>,
    pub allowed_pct: f64,
    pub over_budget: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Diff {
    /// Every metric whose value changed.
    pub changes: Vec<Change>,
    /// Scenarios only in the new report.
    pub added: Vec<String>,
    /// Scenarios only in the baseline.
    pub removed: Vec<String>,
    /// Scenarios that were `ok` in the baseline and fail in the new report,
    /// with the new error. Each one is a regression.
    pub now_failing: Vec<(String, String)>,
    /// Scenarios that failed in the baseline and pass now.
    pub now_passing: Vec<String>,
    /// Scenarios that failed in both reports and so could not be compared.
    pub not_compared: Vec<String>,
    /// Reasons the two reports may not be comparable (different SDK).
    pub warnings: Vec<String>,
}

impl Diff {
    /// Over-budget metrics plus scenarios that started failing.
    pub fn regressions(&self) -> usize {
        self.changes.iter().filter(|c| c.over_budget).count() + self.now_failing.len()
    }
}

/// Compares `base` with `head` under `budget`.
pub fn compare(base: &Report, head: &Report, budget: &Budget) -> Diff {
    let mut diff = Diff::default();
    if base.sdk_version != head.sdk_version {
        diff.warnings.push(format!(
            "reports were measured on different soroban-sdk versions ({} vs {}); instruction counts may differ for that reason alone",
            base.sdk_version, head.sdk_version
        ));
    }

    for h in &head.scenarios {
        let Some(b) = base.scenarios.iter().find(|b| b.name == h.name) else {
            diff.added.push(h.name.clone());
            continue;
        };
        match (b.resources.is_some(), h.resources.is_some()) {
            (true, true) => {}
            (true, false) => {
                let error = h.error.clone().unwrap_or_else(|| "failed".into());
                diff.now_failing.push((h.name.clone(), error));
                continue;
            }
            (false, true) => {
                diff.now_passing.push(h.name.clone());
                continue;
            }
            (false, false) => {
                diff.not_compared.push(h.name.clone());
                continue;
            }
        }
        for metric in compared_metrics() {
            let (Some(bv), Some(hv)) = (base.metric(&b.name, metric), head.metric(&h.name, metric))
            else {
                continue;
            };
            if bv == hv {
                continue;
            }
            let allowed_pct = budget.allowed_pct(metric);
            let pct = (bv != 0).then(|| (hv - bv) as f64 * 100.0 / bv as f64);
            let over_budget = hv > bv && pct.is_none_or(|p| p > allowed_pct);
            diff.changes.push(Change {
                scenario: h.name.clone(),
                metric: metric.to_string(),
                base: bv,
                head: hv,
                pct,
                allowed_pct,
                over_budget,
            });
        }
    }
    for b in &base.scenarios {
        if !head.scenarios.iter().any(|h| h.name == b.name) {
            diff.removed.push(b.name.clone());
        }
    }
    diff
}

fn pct_text(c: &Change) -> String {
    match c.pct {
        // A real change that rounds to 0.00% would read as "no change".
        Some(p) if p != 0.0 && p.abs() < 0.005 => {
            format!("{}<0.01%", if p > 0.0 { "+" } else { "-" })
        }
        Some(p) => format!("{p:+.2}%"),
        None => "new".into(),
    }
}

fn verdict(c: &Change) -> &'static str {
    if c.over_budget {
        "over budget"
    } else if c.head < c.base {
        "improved"
    } else {
        "within budget"
    }
}

/// Renders `diff` in `format`.
/// The one-line verdict `render` ends with, e.g. `2 metric(s) over budget.`
/// Printed on its own by `diff --quiet`.
pub fn summary(diff: &Diff) -> String {
    let over = diff.changes.iter().filter(|c| c.over_budget).count();
    let failing = diff.now_failing.len();
    match (over, failing) {
        (0, 0) if diff.changes.is_empty() => "No changes.".to_string(),
        (0, 0) => format!("{} change(s), all within budget.", diff.changes.len()),
        (n, 0) => format!("{n} metric(s) over budget."),
        (0, f) => format!("{f} scenario(s) now failing."),
        (n, f) => format!("{n} metric(s) over budget, {f} scenario(s) now failing."),
    }
}

pub fn render(diff: &Diff, format: Format) -> String {
    if format == Format::Json {
        return serde_json::to_string_pretty(diff).expect("diff serialises") + "\n";
    }
    let header = [
        "scenario", "metric", "base", "head", "change", "budget", "result",
    ];
    let mut t = Table::new(header.iter().map(|h| h.to_string()).collect());
    for c in &diff.changes {
        t.push(vec![
            c.scenario.clone(),
            c.metric.clone(),
            group(c.base),
            group(c.head),
            pct_text(c),
            format!("{:.1}%", c.allowed_pct),
            verdict(c).to_string(),
        ]);
    }

    let mut notes = vec![];
    notes.extend(diff.warnings.iter().map(|w| format!("warning: {w}")));
    notes.extend(
        diff.added
            .iter()
            .map(|s| format!("new scenario (no baseline): {s}")),
    );
    notes.extend(
        diff.removed
            .iter()
            .map(|s| format!("scenario removed: {s}")),
    );
    notes.extend(
        diff.now_failing
            .iter()
            .map(|(s, e)| format!("now failing (regression): {s}: {e}")),
    );
    notes.extend(diff.now_passing.iter().map(|s| format!("now passing: {s}")));
    notes.extend(
        diff.not_compared
            .iter()
            .map(|s| format!("not compared (failed in both reports): {s}")),
    );
    let summary = summary(diff);

    match format {
        Format::Markdown => {
            let mut out = String::from("### soroban-gauge diff\n\n");
            out.push_str(&format!("**{summary}**\n\n"));
            if !diff.changes.is_empty() {
                out.push_str(&t.render_markdown());
                out.push('\n');
            }
            for n in notes {
                out.push_str(&format!("- {n}\n"));
            }
            out
        }
        _ => {
            let mut out = String::new();
            if !diff.changes.is_empty() {
                out.push_str(&t.render_plain());
                out.push('\n');
            }
            for n in notes {
                out.push_str(&n);
                out.push('\n');
            }
            out.push_str(&summary);
            out.push('\n');
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_gauge_core::report::{ScenarioResult, WasmInfo};
    use soroban_gauge_core::{Fee, Status, REPORT_FORMAT_VERSION};

    fn report(scenarios: &[(&str, i64, u32)]) -> Report {
        Report {
            format_version: REPORT_FORMAT_VERSION,
            gauge_version: "0.1.0".into(),
            sdk_version: "29.0.1".into(),
            wasm: WasmInfo {
                sha256: "00".into(),
                size_bytes: 1,
            },
            scenarios: scenarios
                .iter()
                .map(|(name, insns, wb)| ScenarioResult {
                    name: name.to_string(),
                    function: "f".into(),
                    status: Status::Ok,
                    error: None,
                    resources: Some(Resources {
                        instructions: *insns,
                        write_bytes: *wb,
                        ..Default::default()
                    }),
                    fee: Some(Fee {
                        total: 100,
                        ..Default::default()
                    }),
                    limit_violations: vec![],
                    ..Default::default()
                })
                .collect(),
        }
    }

    #[test]
    fn identical_reports_have_no_changes() {
        let r = report(&[("a", 1000, 10)]);
        let d = compare(&r, &r, &Budget::default());
        assert!(d.changes.is_empty());
        assert_eq!(render(&d, Format::Table).trim(), "No changes.");
    }

    #[test]
    fn growth_within_budget_passes() {
        let d = compare(
            &report(&[("a", 1000, 10)]),
            &report(&[("a", 1040, 10)]),
            &Budget::default(),
        );
        assert_eq!(d.changes.len(), 1);
        assert_eq!(d.regressions(), 0);
    }

    #[test]
    fn growth_over_budget_fails() {
        let d = compare(
            &report(&[("a", 1000, 10)]),
            &report(&[("a", 1124, 10)]),
            &Budget::default(),
        );
        assert_eq!(d.regressions(), 1);
        assert!(render(&d, Format::Table).contains("+12.40%"));
    }

    #[test]
    fn decreases_are_improvements() {
        let d = compare(
            &report(&[("a", 1000, 10)]),
            &report(&[("a", 500, 10)]),
            &Budget::default(),
        );
        assert_eq!(d.regressions(), 0);
        assert!(render(&d, Format::Table).contains("improved"));
    }

    #[test]
    fn per_metric_budget_applies() {
        let mut budget = Budget::default();
        budget.metrics.insert("write_bytes".into(), 0.0);
        let d = compare(
            &report(&[("a", 1000, 10)]),
            &report(&[("a", 1000, 11)]),
            &budget,
        );
        assert_eq!(d.regressions(), 1);
    }

    #[test]
    fn growth_from_zero_is_over_budget() {
        let d = compare(
            &report(&[("a", 1000, 0)]),
            &report(&[("a", 1000, 5)]),
            &Budget::default(),
        );
        assert_eq!(d.regressions(), 1);
        assert_eq!(d.changes[0].pct, None);
    }

    #[test]
    fn added_and_removed_scenarios_are_listed() {
        let d = compare(
            &report(&[("old", 1, 1)]),
            &report(&[("new", 1, 1)]),
            &Budget::default(),
        );
        assert_eq!(d.added, vec!["new"]);
        assert_eq!(d.removed, vec!["old"]);
    }

    #[test]
    fn different_sdk_versions_warn() {
        let mut head = report(&[("a", 1, 1)]);
        head.sdk_version = "30.0.0".into();
        let d = compare(&report(&[("a", 1, 1)]), &head, &Budget::default());
        assert_eq!(d.warnings.len(), 1);
    }

    fn failed(mut r: Report, name: &str) -> Report {
        let s = r.scenarios.iter_mut().find(|s| s.name == name).unwrap();
        s.status = Status::Failed;
        s.error = Some("boom".into());
        s.resources = None;
        s.fee = None;
        r
    }

    #[test]
    fn scenario_that_starts_failing_is_a_regression() {
        let base = report(&[("a", 1000, 10)]);
        let head = failed(report(&[("a", 1000, 10)]), "a");
        let d = compare(&base, &head, &Budget::default());
        assert_eq!(d.regressions(), 1);
        assert_eq!(d.now_failing, vec![("a".to_string(), "boom".to_string())]);
        let out = render(&d, Format::Table);
        assert!(out.contains("now failing (regression): a: boom"), "{out}");
        assert!(out.contains("1 scenario(s) now failing."), "{out}");
    }

    #[test]
    fn scenario_that_starts_passing_is_not_a_regression() {
        let base = failed(report(&[("a", 1000, 10)]), "a");
        let d = compare(&base, &report(&[("a", 1000, 10)]), &Budget::default());
        assert_eq!(d.regressions(), 0);
        assert_eq!(d.now_passing, vec!["a"]);
    }

    #[test]
    fn failing_in_both_is_not_compared() {
        let base = failed(report(&[("a", 1, 1)]), "a");
        let d = compare(&base, &base, &Budget::default());
        assert_eq!(d.regressions(), 0);
        assert_eq!(d.not_compared, vec!["a"]);
    }

    #[test]
    fn tiny_changes_do_not_print_as_zero() {
        let d = compare(
            &report(&[("a", 28_000_000, 10)]),
            &report(&[("a", 28_000_001, 10)]),
            &Budget::default(),
        );
        assert!(render(&d, Format::Table).contains("+<0.01%"));
        let d = compare(
            &report(&[("a", 28_000_001, 10)]),
            &report(&[("a", 28_000_000, 10)]),
            &Budget::default(),
        );
        assert!(render(&d, Format::Table).contains("-<0.01%"));
    }

    #[test]
    fn markdown_has_summary_and_table() {
        let d = compare(
            &report(&[("a", 1000, 10)]),
            &report(&[("a", 2000, 10)]),
            &Budget::default(),
        );
        let md = render(&d, Format::Markdown);
        assert!(md.contains("**1 metric(s) over budget.**"), "{md}");
        assert!(md.contains("| scenario | metric |"), "{md}");
    }
}
