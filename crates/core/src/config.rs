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

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::{GaugeError, Result};

/// Default file name looked up when `--config` is not given.
pub const DEFAULT_CONFIG_FILE: &str = "gauge.toml";

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GaugeConfig {
    pub contract: ContractConfig,
    /// Default regression budget applied by `diff`.
    #[serde(default)]
    pub budget: Budget,
    #[serde(default, rename = "scenario")]
    pub scenarios: Vec<Scenario>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContractConfig {
    /// Path to the contract wasm, relative to the config file.
    pub wasm: PathBuf,
    /// Constructor arguments, by parameter name (or positionally as an array).
    #[serde(default)]
    #[schemars(with = "Option<serde_json::Value>")]
    pub constructor: Option<toml::Value>,
}

/// How much a metric may grow between a baseline and a new report before
/// `diff` fails. Percentages are of the baseline value.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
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

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// Unique name; it is the key `diff` matches reports on.
    pub name: String,
    /// Function to measure.
    #[serde(rename = "fn")]
    pub function: String,
    /// Arguments, by parameter name (table) or positionally (array).
    #[serde(default)]
    #[schemars(with = "Option<serde_json::Value>")]
    pub args: Option<toml::Value>,
    /// Calls made before the measured one, in order. They are not measured.
    #[serde(default)]
    pub setup: Vec<Step>,
    /// Absolute ceilings checked by `run`.
    #[serde(default)]
    pub limits: Limits,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    #[serde(rename = "fn")]
    pub function: String,
    #[serde(default)]
    #[schemars(with = "Option<serde_json::Value>")]
    pub args: Option<toml::Value>,
}

/// Absolute per-scenario ceilings. Any metric left out is unchecked.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub instructions: Option<i64>,
    pub mem_bytes: Option<i64>,
    pub write_bytes: Option<u32>,
    pub fee_total: Option<i64>,
}

/// JSON Schema for gauge.toml, derived from the config types. The committed
/// copy is `docs/gauge.schema.json`; a test fails when it is out of date.
pub fn json_schema() -> serde_json::Value {
    let mut schema = serde_json::to_value(schemars::schema_for!(GaugeConfig))
        .expect("a schema always serialises");
    schema["title"] = "gauge.toml".into();
    schema["$id"] =
        "https://raw.githubusercontent.com/soroban-forge-labs/soroban-gauge/main/docs/gauge.schema.json"
            .into();
    schema
}

impl GaugeConfig {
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

    /// The wasm path resolved against the directory holding `config_path`.
    pub fn wasm_path(&self, config_path: &Path) -> PathBuf {
        match config_path.parent() {
            Some(dir) if self.contract.wasm.is_relative() => dir.join(&self.contract.wasm),
            _ => self.contract.wasm.clone(),
        }
    }

    fn validate(&self, path: &Path) -> Result<()> {
        let err = |message: String| GaugeError::Config {
            path: path.to_path_buf(),
            message,
        };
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

    fn committed_schema_path() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/gauge.schema.json")
    }

    /// Fails when a config field changed without regenerating the schema.
    /// Regenerate with `UPDATE_SCHEMA=1 cargo test -p soroban-gauge-core schema`.
    #[test]
    fn committed_schema_is_up_to_date() {
        let fresh = serde_json::to_string_pretty(&json_schema()).unwrap() + "\n";
        let path = committed_schema_path();
        if std::env::var_os("UPDATE_SCHEMA").is_some() {
            std::fs::write(&path, &fresh).unwrap();
        }
        let committed = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            committed.replace("\r\n", "\n") == fresh,
            "docs/gauge.schema.json is out of date; run `UPDATE_SCHEMA=1 cargo test -p soroban-gauge-core schema`"
        );
    }

    #[test]
    fn schema_validates_the_example_config() {
        let validator = jsonschema::validator_for(&json_schema()).unwrap();
        let example =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/counter/gauge.toml");
        let toml: toml::Value = toml::from_str(&std::fs::read_to_string(example).unwrap()).unwrap();
        let json = serde_json::to_value(toml).unwrap();
        let errors: Vec<String> = validator
            .iter_errors(&json)
            .map(|e| e.to_string())
            .collect();
        assert!(errors.is_empty(), "{errors:?}");

        // And rejects what deny_unknown_fields rejects.
        let bad = serde_json::json!({ "contract": { "wsam": "x.wasm" }, "scenario": [] });
        assert!(!validator.is_valid(&bad));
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
