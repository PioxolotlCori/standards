//! Service `cori-service-template` of the new Cori. Specification: `docs/spec.md`.
//!
//! The library holds the logic; `main.rs` only wires the process (logs, signals, commands).

pub mod config;
pub mod health;
