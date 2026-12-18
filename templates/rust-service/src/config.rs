//! Configuration read from a source of named values: the process environment in production, a map in tests.
//!
//! Edition 2024 makes `std::env::set_var` unsafe and the standard forbids `unsafe`, so the code never reads the
//! environment directly; tests pass their own source instead.

use std::path::PathBuf;
use std::time::Duration;

/// Default interval of heartbeats.
pub const DEFAULT_HEARTBEAT_EVERY: Duration = Duration::from_secs(60);

/// Errors of reading the configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// A variable is set but its value cannot be used.
    #[error("invalid value of {name}: {reason}")]
    Invalid {
        /// Name of the variable.
        name: &'static str,
        /// What is wrong with the value.
        reason: String,
    },
}

/// Configuration of the service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Heartbeat file touched while the service works (`CORI_HEARTBEAT`).
    pub heartbeat: PathBuf,
    /// Interval of heartbeats (`CORI_HEARTBEAT_SECS`, default 60).
    pub heartbeat_every: Duration,
}

impl Config {
    /// Reads the configuration from `source`, which returns the value of a named variable or `None`.
    ///
    /// # Errors
    /// A variable is set to a value that cannot be used.
    pub fn from_source(source: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let heartbeat = source("CORI_HEARTBEAT").map_or_else(
            || std::env::temp_dir().join("cori-heartbeat"),
            PathBuf::from,
        );
        let heartbeat_every = match source("CORI_HEARTBEAT_SECS") {
            None => DEFAULT_HEARTBEAT_EVERY,
            Some(raw) => raw
                .parse::<u64>()
                .ok()
                .filter(|secs| *secs > 0)
                .map(Duration::from_secs)
                .ok_or_else(|| ConfigError::Invalid {
                    name: "CORI_HEARTBEAT_SECS",
                    reason: format!("expected a positive number of seconds, got {raw:?}"),
                })?,
        };
        Ok(Self {
            heartbeat,
            heartbeat_every,
        })
    }

    /// Reads the configuration from the process environment.
    ///
    /// # Errors
    /// See [`Config::from_source`].
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_source(|name| std::env::var(name).ok())
    }
}

#[cfg(test)]
mod tests;
