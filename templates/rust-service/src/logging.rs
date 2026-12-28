//! What the logs may say about a panic.

use std::panic::PanicHookInfo;

/// The panic hook: the place only (file, line, column). The message of a panic may quote data the service holds.
pub fn report_panic(info: &PanicHookInfo<'_>) {
    let location = info.location().map(ToString::to_string);
    tracing::error!(location, "panic");
}

#[cfg(test)]
mod tests;
