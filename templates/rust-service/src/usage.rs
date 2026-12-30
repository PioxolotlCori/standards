//! Usage counter (standard `docs/usage.md`, spec USE-001 and USE-002): how many times and when each function of the
//! service was last used by a person or an agent. Only the name of the function, a number and two times are kept:
//! never who, never what.
//!
//! The list of functions is closed and lives in the code ([`features!`]), so a function nobody ever used is still
//! reported, with zero. This module is the part that does not depend on the storage; the store beside it keeps the
//! numbers across restarts.

use std::fmt::Write as _;
use std::time::{Duration, SystemTime};

pub mod file;

/// How long without use makes a function a candidate for removal.
pub const UNUSED_AFTER_DAYS: u64 = 90;

const DAY_SECS: u64 = Duration::from_hours(24).as_secs();

/// The closed list of the functions of a service.
pub trait Feature: Copy + 'static {
    /// Every function of the service.
    const ALL: &'static [Self];

    /// The stable name in the store and in the report, `area.action`. A renamed function starts from zero.
    fn name(self) -> &'static str;
}

/// Declares the enum of the functions of a service together with its names, so that none is missing from the list.
///
/// ```text
/// features! {
///     /// What the service can do.
///     pub enum Function {
///         ScanEvening => "scan.evening",
///     }
/// }
/// ```
#[macro_export]
macro_rules! features {
    ($(#[$meta:meta])* $vis:vis enum $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $name {
            $(
                #[doc = $text]
                $variant,
            )+
        }

        impl $crate::usage::Feature for $name {
            const ALL: &'static [Self] = &[$(Self::$variant),+];

            fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }
        }
    };
}

/// What is known about one function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The name of the function.
    pub feature: &'static str,
    /// How many times it was used.
    pub uses: u64,
    /// The last use; `None` when it was never used.
    pub last_used: Option<SystemTime>,
    /// Since when it is counted.
    pub tracked_since: SystemTime,
}

fn days_between(from: SystemTime, now: SystemTime) -> u64 {
    now.duration_since(from).unwrap_or(Duration::ZERO).as_secs() / DAY_SECS
}

impl Row {
    /// Not used for `days` days: since the last use or, when never used, since counting began. A function counted for
    /// a shorter time than `days` is not reported as unused, because nothing is known about it yet.
    #[must_use]
    pub fn unused_for(&self, days: u64, now: SystemTime) -> bool {
        days_between(self.last_used.unwrap_or(self.tracked_since), now) >= days
    }
}

/// The report: one line per function; with `unused`, only the functions not used for that many days.
#[must_use]
pub fn render(rows: &[Row], unused: Option<u64>, now: SystemTime) -> String {
    let mut out = String::new();
    for row in rows
        .iter()
        .filter(|row| unused.is_none_or(|days| row.unused_for(days, now)))
    {
        let last = row.last_used.map_or_else(
            || "never".to_owned(),
            |at| format!("{}d_ago", days_between(at, now)),
        );
        writeln!(
            out,
            "{}\tuses={}\tlast_used={last}\ttracked={}d",
            row.feature,
            row.uses,
            days_between(row.tracked_since, now)
        )
        .ok();
    }
    out
}

/// The arguments of the command `usage`: nothing (every function) or `--unused <days>`. `None` when they are wrong.
#[must_use]
pub fn parse_args(args: &[String]) -> Option<Option<u64>> {
    match args {
        [] => Some(None),
        [flag, days] if flag == "--unused" => days.parse().ok().map(Some),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
