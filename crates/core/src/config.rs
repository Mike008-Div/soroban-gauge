//! `gauge.toml`: which contract to load and which calls to measure.
//!
//! The full reference is `docs/gauge-toml.md`. A minimal file:
//!
//! ```toml
//! [contract]
//! wasm = "target/wasm32v1-none/release/counter.wasm"
//! constructor = { admin = "@admin" }
//!
//! [[scenario]]
//! name = "increment"
//! fn = "increment"
//! args = { user = "@alice", by = 1 }
//! ```
//!
//! Several contracts can be measured from one file with `[[contract]]`
//! entries that each have a `name`, and a `contract = "name"` key on every
//! scenario.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{GaugeError, Result};

/// Default file name looked up when `--config` is not given.
pub const DEFAULT_CONFIG_FILE: &str = "gauge.toml";

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GaugeConfig {
    /// The contracts to measure: one `[contract]` table, or several
    /// `[[contract]]` entries with names. Never empty after parsing.
    #[serde(rename = "contract", deserialize_with = "one_or_many")]
    pub contracts: Vec<ContractConfig>,
    /// Default regression budget applied by `diff`.
    #[serde(default)]
    pub budget: Budget,
    #[serde(default, rename = "scenario")]
    pub scenarios: Vec<Scenario>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ContractConfig {
    /// Required when the file has more than one contract; scenarios refer to
    /// their contract by this name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Path to the contract wasm, relative to the config file.
    pub wasm: PathBuf,
    /// Constructor arguments, by parameter name (or positionally as an array).
    #[serde(default)]
    pub constructor: Option<toml::Value>,
}

/// How much a metric may grow between a baseline and a new report before
/// `diff` fails. Percentages are of the baseline value.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    /// Applies to every metric without its own entry in `metrics`.
    #[serde(default = "Budget::default_max_increase_pct")]
    pub max_increase_pct: f64,
    /// Per-metric overrides, keyed by metric name (see `Resources::METRICS`).
    #[serde(default)]
    pub metrics: BTreeMap<String, f64>,
}

impl Budget {
    fn default_max_increase_pct() -> f64 {
        5.0
    }

    /// Checks every percentage is finite and non-negative and every metric
    /// name is known. Shared by gauge.toml loading and `--max-increase`.
    pub fn validate(&self) -> std::result::Result<(), String> {
        let check = |what: &str, pct: f64| {
            if !pct.is_finite() {
                Err(format!("{what} must be a finite number, got {pct}"))
            } else if pct < 0.0 {
                Err(format!("{what} must not be negative"))
            } else {
                Ok(())
            }
        };
        check("budget.max_increase_pct", self.max_increase_pct)?;
        for (metric, pct) in &self.metrics {
            if !crate::report::Resources::METRICS.contains(&metric.as_str())
                && metric != "fee_total"
            {
                return Err(format!("unknown budget metric `{metric}`"));
            }
            check(&format!("budget for `{metric}`"), *pct)?;
        }
        Ok(())
    }

    /// Allowed increase for `metric`, in percent.
    pub fn allowed_pct(&self, metric: &str) -> f64 {
        self.metrics
            .get(metric)
            .copied()
            .unwrap_or(self.max_increase_pct)
    }
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            max_increase_pct: Self::default_max_increase_pct(),
            metrics: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// Unique name; it is the key `diff` matches reports on.
    pub name: String,
    /// Function to measure.
    #[serde(rename = "fn")]
    pub function: String,
    /// Name of the `[[contract]]` this scenario calls. Optional when the
    /// file has only one contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<String>,
    /// Arguments, by parameter name (table) or positionally (array).
    #[serde(default)]
    pub args: Option<toml::Value>,
    /// Calls made before the measured one, in order. They are not measured.
    #[serde(default)]
    pub setup: Vec<Step>,
    /// Absolute ceilings checked by `run`.
    #[serde(default)]
    pub limits: Limits,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Step {
    #[serde(rename = "fn")]
    pub function: String,
    #[serde(default)]
    pub args: Option<toml::Value>,
}

/// Absolute per-scenario ceilings. Any metric left out is unchecked.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub instructions: Option<i64>,
    pub mem_bytes: Option<i64>,
    pub write_bytes: Option<u32>,
    pub fee_total: Option<i64>,
}

/// Accepts `[contract]` (one table) or `[[contract]]` (an array of tables).
fn one_or_many<'de, D>(d: D) -> std::result::Result<Vec<ContractConfig>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;
    // Going through a Value keeps the real error (unknown key, wrong type)
    // instead of the "did not match any variant" an untagged enum gives.
    match toml::Value::deserialize(d)? {
        v @ toml::Value::Array(_) => {
            Vec::<ContractConfig>::deserialize(v).map_err(D::Error::custom)
        }
        v => ContractConfig::deserialize(v)
            .map(|c| vec![c])
            .map_err(D::Error::custom),
    }
}

impl ContractConfig {
    /// The wasm path resolved against the directory holding `config_path`.
    pub fn wasm_path(&self, config_path: &Path) -> PathBuf {
        match config_path.parent() {
            Some(dir) if self.wasm.is_relative() => dir.join(&self.wasm),
            _ => self.wasm.clone(),
        }
    }
}

impl GaugeConfig {
    /// The first (for single-contract files, the only) contract.
    pub fn contract(&self) -> &ContractConfig {
        &self.contracts[0]
    }

    /// A config holding only `contract` (by index) and the scenarios that
    /// call it, which is what the runner measures in one go.
    pub fn for_contract(&self, index: usize) -> GaugeConfig {
        let target = &self.contracts[index];
        let single = self.contracts.len() == 1;
        GaugeConfig {
            contracts: vec![target.clone()],
            budget: self.budget.clone(),
            scenarios: self
                .scenarios
                .iter()
                .filter(|s| single || s.contract == target.name)
                .cloned()
                .collect(),
        }
    }

    /// Parses `text`; `path` is only used in error messages.
    pub fn parse(text: &str, path: &Path) -> Result<Self> {
        let config: GaugeConfig = toml::from_str(text).map_err(|e| GaugeError::Config {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
        config.validate(path)?;
        Ok(config)
    }

    /// Reads and parses the file at `path`.
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).map_err(|source| GaugeError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&text, path)
    }

    /// The first contract's wasm path resolved against the directory
    /// holding `config_path`.
    pub fn wasm_path(&self, config_path: &Path) -> PathBuf {
        self.contract().wasm_path(config_path)
    }

    fn validate(&self, path: &Path) -> Result<()> {
        let err = |message: String| GaugeError::Config {
            path: path.to_path_buf(),
            message,
        };
        if self.contracts.is_empty() {
            return Err(err("no [contract] entry".into()));
        }
        let names = self.validate_contract_names().map_err(err)?;
        if self.scenarios.is_empty() {
            return Err(err("no [[scenario]] entries".into()));
        }
        let mut seen = std::collections::BTreeSet::new();
        for s in &self.scenarios {
            if s.name.trim().is_empty() {
                return Err(err("a scenario has an empty name".into()));
            }
            if !seen.insert(s.name.as_str()) {
                return Err(err(format!("duplicate scenario name `{}`", s.name)));
            }
            if s.function.trim().is_empty() {
                return Err(err(format!("scenario `{}` has an empty `fn`", s.name)));
            }
            match (&s.contract, self.contracts.len()) {
                (None, 1) => {}
                (None, _) => {
                    return Err(err(format!(
                        "scenario `{}` needs `contract = \"...\"` because the file has {} contracts ({})",
                        s.name,
                        self.contracts.len(),
                        names.join(", ")
                    )))
                }
                (Some(c), _) if !names.contains(&c.as_str()) => {
                    return Err(err(format!(
                        "scenario `{}` calls contract `{c}`, which is not defined{}",
                        s.name,
                        if names.is_empty() {
                            " (give the [contract] a `name`)".to_string()
                        } else {
                            format!(" (defined: {})", names.join(", "))
                        }
                    )))
                }
                _ => {}
            }
            for (i, step) in s.setup.iter().enumerate() {
                if step.function.trim().is_empty() {
                    return Err(err(format!(
                        "scenario `{}`: setup step {} has an empty `fn`",
                        s.name,
                        i + 1
                    )));
                }
            }
        }
        self.budget.validate().map_err(err)?;
        Ok(())
    }

    /// Checks contract names (required and unique when there are several)
    /// and returns the names that are set.
    fn validate_contract_names(&self) -> std::result::Result<Vec<&str>, String> {
        let mut names = Vec::new();
        for (i, c) in self.contracts.iter().enumerate() {
            match c.name.as_deref().map(str::trim) {
                Some("") => return Err(format!("contract {} has an empty `name`", i + 1)),
                Some(n) => {
                    if names.contains(&n) {
                        return Err(format!("duplicate contract name `{n}`"));
                    }
                    names.push(n);
                }
                None if self.contracts.len() > 1 => {
                    return Err(format!(
                        "contract {} needs a `name` because the file has {} contracts",
                        i + 1,
                        self.contracts.len()
                    ))
                }
                None => {}
            }
        }
        Ok(names)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"
[contract]
wasm = "counter.wasm"

[[scenario]]
name = "increment"
fn = "increment"
args = { user = "@alice", by = 1 }
"#;

    #[test]
    fn parses_minimal_config_with_defaults() {
        let c = GaugeConfig::parse(MINIMAL, Path::new("gauge.toml")).unwrap();
        assert_eq!(c.scenarios.len(), 1);
        assert_eq!(c.scenarios[0].function, "increment");
        assert_eq!(c.budget.max_increase_pct, 5.0);
        assert!(c.scenarios[0].setup.is_empty());
    }

    #[test]
    fn rejects_duplicate_scenario_names() {
        let text = format!("{MINIMAL}\n[[scenario]]\nname = \"increment\"\nfn = \"get\"\n");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(e.to_string().contains("duplicate scenario name"), "{e}");
    }

    #[test]
    fn rejects_unknown_keys() {
        let text = MINIMAL.replace("[contract]", "[contract]\nwsam = 1");
        assert!(GaugeConfig::parse(&text, Path::new("g.toml")).is_err());
    }

    #[test]
    fn rejects_unknown_budget_metric() {
        let text = format!("{MINIMAL}\n[budget.metrics]\ninstrctions = 2.0\n");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(e.to_string().contains("unknown budget metric"), "{e}");
    }

    #[test]
    fn per_metric_budget_overrides_default() {
        let text = format!(
            "{MINIMAL}\n[budget]\nmax_increase_pct = 3.0\n[budget.metrics]\nwrite_bytes = 0.0\n"
        );
        let c = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap();
        assert_eq!(c.budget.allowed_pct("write_bytes"), 0.0);
        assert_eq!(c.budget.allowed_pct("instructions"), 3.0);
    }

    #[test]
    fn rejects_nan_and_infinite_budgets() {
        for bad in ["nan", "inf", "-inf"] {
            let text = format!("{MINIMAL}\n[budget]\nmax_increase_pct = {bad}\n");
            let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
            assert!(e.to_string().contains("finite"), "{bad}: {e}");
            let text = format!("{MINIMAL}\n[budget.metrics]\ninstructions = {bad}\n");
            assert!(
                GaugeConfig::parse(&text, Path::new("g.toml")).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn budget_validate_rejects_negative() {
        let b = Budget {
            max_increase_pct: -1.0,
            ..Default::default()
        };
        assert!(b.validate().unwrap_err().contains("negative"));
    }

    #[test]
    fn rejects_empty_function_names() {
        let text = MINIMAL.replace("fn = \"increment\"", "fn = \"\"");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(e.to_string().contains("empty `fn`"), "{e}");
        let text = format!("{MINIMAL}setup = [{{ fn = \" \" }}]\n");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(
            e.to_string().contains("setup step 1 has an empty `fn`"),
            "{e}"
        );
    }

    const TWO_CONTRACTS: &str = r#"
[[contract]]
name = "counter"
wasm = "counter.wasm"

[[contract]]
name = "token"
wasm = "../token/token.wasm"

[[scenario]]
name = "increment"
contract = "counter"
fn = "increment"

[[scenario]]
name = "transfer"
contract = "token"
fn = "transfer"
"#;

    #[test]
    fn unknown_contract_key_error_is_kept() {
        let text = TWO_CONTRACTS.replace("wasm = \"counter.wasm\"", "wsam = \"counter.wasm\"");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(e.to_string().contains("unknown field `wsam`"), "{e}");
        let text = MINIMAL.replace("wasm =", "wsam =");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(e.to_string().contains("unknown field `wsam`"), "{e}");
    }

    #[test]
    fn parses_several_contracts() {
        let c = GaugeConfig::parse(TWO_CONTRACTS, Path::new("gauge.toml")).unwrap();
        assert_eq!(c.contracts.len(), 2);
        assert_eq!(c.contracts[1].name.as_deref(), Some("token"));
        let token = c.for_contract(1);
        assert_eq!(token.contracts.len(), 1);
        assert_eq!(token.scenarios.len(), 1);
        assert_eq!(token.scenarios[0].name, "transfer");
        assert_eq!(
            token.wasm_path(Path::new("a/gauge.toml")),
            PathBuf::from("a/../token/token.wasm")
        );
    }

    #[test]
    fn single_contract_form_still_parses() {
        let c = GaugeConfig::parse(MINIMAL, Path::new("gauge.toml")).unwrap();
        assert_eq!(c.contracts.len(), 1);
        assert_eq!(c.contract().name, None);
        assert_eq!(c.for_contract(0).scenarios.len(), 1);
    }

    #[test]
    fn several_contracts_need_names_and_scenario_contracts() {
        let text = TWO_CONTRACTS.replace("name = \"token\"\n", "");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(e.to_string().contains("contract 2 needs a `name`"), "{e}");

        let text = TWO_CONTRACTS.replace("contract = \"token\"\n", "");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(e.to_string().contains("needs `contract = "), "{e}");

        let text = TWO_CONTRACTS.replace("contract = \"token\"", "contract = \"tokn\"");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(
            e.to_string().contains("`tokn`, which is not defined"),
            "{e}"
        );

        let text = TWO_CONTRACTS.replace("name = \"token\"", "name = \"counter\"");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(e.to_string().contains("duplicate contract name"), "{e}");
    }

    #[test]
    fn scenario_names_are_unique_across_contracts() {
        let text = TWO_CONTRACTS.replace("name = \"transfer\"", "name = \"increment\"");
        let e = GaugeConfig::parse(&text, Path::new("g.toml")).unwrap_err();
        assert!(e.to_string().contains("duplicate scenario name"), "{e}");
    }

    #[test]
    fn wasm_path_is_relative_to_config() {
        let c = GaugeConfig::parse(MINIMAL, Path::new("gauge.toml")).unwrap();
        assert_eq!(
            c.wasm_path(Path::new("contracts/a/gauge.toml")),
            PathBuf::from("contracts/a/counter.wasm")
        );
    }
}
