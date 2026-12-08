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

use serde::{Deserialize, Serialize};

use crate::error::{GaugeError, Result};

/// Default file name looked up when `--config` is not given.
pub const DEFAULT_CONFIG_FILE: &str = "gauge.toml";

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GaugeConfig {
    pub contract: ContractConfig,
    /// Default regression budget applied by `diff`.
    #[serde(default)]
    pub budget: Budget,
    #[serde(default, rename = "scenario")]
    pub scenarios: Vec<Scenario>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ContractConfig {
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

impl GaugeConfig {
    /// Parses `text`; `path` is only used in error messages.
    ///
    /// `${VAR}` and `${VAR:-default}` in the wasm path and in argument values
    /// are replaced from the environment (see [`GaugeConfig::expand_env`]).
    pub fn parse(text: &str, path: &Path) -> Result<Self> {
        Self::parse_with_env(text, path, &|name| std::env::var(name).ok())
    }

    /// [`GaugeConfig::parse`] with an explicit variable lookup, for tests.
    fn parse_with_env(
        text: &str,
        path: &Path,
        env: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Self> {
        let mut config: GaugeConfig = toml::from_str(text).map_err(|e| GaugeError::Config {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
        config
            .expand_env(env)
            .map_err(|message| GaugeError::Config {
                path: path.to_path_buf(),
                message,
            })?;
        config.validate(path)?;
        Ok(config)
    }

    /// Expands `${VAR}` / `${VAR:-default}` in `contract.wasm`, the
    /// constructor arguments, and every scenario and setup-step argument.
    /// It runs on parsed values, never on the raw text, so a variable cannot
    /// inject TOML. `$${` writes a literal `${`.
    fn expand_env(
        &mut self,
        env: &dyn Fn(&str) -> Option<String>,
    ) -> std::result::Result<(), String> {
        let wasm = self.contract.wasm.to_string_lossy().into_owned();
        self.contract.wasm =
            PathBuf::from(expand(&wasm, env).map_err(|e| format!("contract.wasm: {e}"))?);
        if let Some(v) = &mut self.contract.constructor {
            expand_value(v, env).map_err(|e| format!("contract.constructor: {e}"))?;
        }
        for s in &mut self.scenarios {
            if let Some(v) = &mut s.args {
                expand_value(v, env).map_err(|e| format!("scenario `{}`: {e}", s.name))?;
            }
            for (i, step) in s.setup.iter_mut().enumerate() {
                if let Some(v) = &mut step.args {
                    expand_value(v, env)
                        .map_err(|e| format!("scenario `{}`: setup step {}: {e}", s.name, i + 1))?;
                }
            }
        }
        Ok(())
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

/// Expands every string inside `v` (recursing into arrays and tables).
fn expand_value(
    v: &mut toml::Value,
    env: &dyn Fn(&str) -> Option<String>,
) -> std::result::Result<(), String> {
    match v {
        toml::Value::String(s) => *s = expand(s, env)?,
        toml::Value::Array(items) => {
            for item in items {
                expand_value(item, env)?;
            }
        }
        toml::Value::Table(t) => {
            for (_, item) in t.iter_mut() {
                expand_value(item, env)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Replaces `${VAR}` and `${VAR:-default}` in `s`. An unset variable with no
/// default is an error naming it; `$${` is a literal `${`; a `$` not
/// followed by `{` is left alone.
fn expand(s: &str, env: &dyn Fn(&str) -> Option<String>) -> std::result::Result<String, String> {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('$') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        if let Some(tail) = after.strip_prefix("${") {
            out.push_str("${");
            rest = tail;
        } else if let Some(body) = after.strip_prefix('{') {
            let end = body
                .find('}')
                .ok_or_else(|| format!("unclosed `${{` in `{s}`"))?;
            let inner = &body[..end];
            let (name, default) = match inner.split_once(":-") {
                Some((n, d)) => (n, Some(d)),
                None => (inner, None),
            };
            let valid = !name.is_empty()
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                && !name.as_bytes()[0].is_ascii_digit();
            if !valid {
                return Err(format!("`${{{inner}}}` is not a valid variable reference"));
            }
            match (env(name), default) {
                (Some(value), _) => out.push_str(&value),
                (None, Some(d)) => out.push_str(d),
                (None, None) => {
                    return Err(format!(
                        "environment variable `{name}` is not set (write `${{{name}:-default}}` to give a default)"
                    ))
                }
            }
            rest = &body[end + 1..];
        } else {
            out.push('$');
            rest = after;
        }
    }
    out.push_str(rest);
    Ok(out)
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

    fn env(name: &str) -> Option<String> {
        match name {
            "WASM" => Some("build/x.wasm".into()),
            "USER_NAME" => Some("@bob".into()),
            "EMPTY" => Some(String::new()),
            _ => None,
        }
    }

    #[test]
    fn expands_variables_and_defaults() {
        assert_eq!(expand("${WASM}", &env).unwrap(), "build/x.wasm");
        assert_eq!(expand("a/${MISSING:-b}/c", &env).unwrap(), "a/b/c");
        assert_eq!(expand("${WASM:-other}", &env).unwrap(), "build/x.wasm");
        assert_eq!(expand("${EMPTY:-d}", &env).unwrap(), "");
        assert_eq!(expand("$${WASM} $5 $", &env).unwrap(), "${WASM} $5 $");
        assert_eq!(expand("${MISSING:-}", &env).unwrap(), "");
    }

    #[test]
    fn expand_errors_name_the_problem() {
        let e = expand("${MISSING}", &env).unwrap_err();
        assert!(e.contains("`MISSING` is not set"), "{e}");
        assert!(expand("${WASM", &env).unwrap_err().contains("unclosed"));
        assert!(expand("${1X}", &env).unwrap_err().contains("not a valid"));
        assert!(expand("${}", &env).unwrap_err().contains("not a valid"));
    }

    #[test]
    fn wasm_and_args_are_expanded_after_parsing() {
        let text = MINIMAL
            .replace("\"counter.wasm\"", "\"${WASM:-target/x.wasm}\"")
            .replace("\"@alice\"", "\"${USER_NAME}\"");
        let c = GaugeConfig::parse_with_env(&text, Path::new("g.toml"), &env).unwrap();
        assert_eq!(c.contract.wasm, PathBuf::from("build/x.wasm"));
        assert_eq!(
            c.scenarios[0].args.as_ref().unwrap()["user"].as_str(),
            Some("@bob")
        );
        // Without WASM set, the default is used.
        let c = GaugeConfig::parse_with_env(&text, Path::new("g.toml"), &|n| {
            (n == "USER_NAME").then(|| "@bob".to_string())
        })
        .unwrap();
        assert_eq!(c.contract.wasm, PathBuf::from("target/x.wasm"));
    }

    #[test]
    fn unset_variable_is_a_config_error() {
        let text = MINIMAL.replace("\"@alice\"", "\"${NOPE}\"");
        let e = GaugeConfig::parse_with_env(&text, Path::new("g.toml"), &env).unwrap_err();
        assert!(e.to_string().contains("scenario `increment`"), "{e}");
        assert!(e.to_string().contains("`NOPE` is not set"), "{e}");
    }

    #[test]
    fn values_cannot_inject_toml() {
        let text = MINIMAL.replace("\"@alice\"", "\"${EVIL}\"");
        let c = GaugeConfig::parse_with_env(&text, Path::new("g.toml"), &|_| {
            Some("x\"\n[[scenario]]\nname = \"injected".into())
        })
        .unwrap();
        assert_eq!(c.scenarios.len(), 1);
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
