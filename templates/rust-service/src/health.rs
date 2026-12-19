//! Liveness: the service touches a heartbeat file while it works; `health` checks its age (spec SVC-001.1).

use std::path::Path;
use std::time::{Duration, SystemTime};

/// How many missed heartbeats make the service unhealthy.
pub const MISSED_BEATS: u32 = 5;

/// Writes the heartbeat file.
///
/// # Errors
/// The file cannot be written.
pub fn beat(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, b"alive")
}

/// True when the heartbeat file exists and is younger than `max_age` at `now`.
#[must_use]
pub fn is_fresh(path: &Path, now: SystemTime, max_age: Duration) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|modified| now.duration_since(modified).ok())
        .is_some_and(|age| age <= max_age)
}

#[cfg(test)]
mod tests;
