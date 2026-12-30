//! Service `cori-service-template` of the new Cori. Specification: `openspec/specs/`.
//!
//! The library holds the logic; `main.rs` only wires the process (logs, signals, commands).

pub mod config;
pub mod health;
pub mod logging;
pub mod usage;
