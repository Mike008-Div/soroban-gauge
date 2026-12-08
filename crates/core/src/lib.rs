//! Shared types for soroban-gauge.
//!
//! Every other crate depends on this one and on nothing else in the
//! workspace. The two types that hold the system together live here:
//!
//! - [`config::GaugeConfig`]: what `gauge.toml` says to measure.
//! - [`report::Report`]: what a run measured. It is serialised to JSON, and
//!   that JSON is the contract between `run` and `diff` (and anything else
//!   that reads a saved report), so its shape is versioned with
//!   [`report::REPORT_FORMAT_VERSION`].

pub mod config;
pub mod error;
pub mod report;

pub use config::{json_schema, Budget, ContractConfig, GaugeConfig, Limits, Scenario, Step};
pub use error::{GaugeError, Result};
pub use report::{Event, Fee, Report, Resources, ScenarioResult, Status, REPORT_FORMAT_VERSION};
