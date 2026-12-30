//! The store of a service without a database: one small text file in a directory that survives the container
//! (a mounted volume, never `/tmp`). One line per function: `name<TAB>uses<TAB>last|-<TAB>since`, times in seconds
//! since 1970. One process writes it; the command `usage` only reads.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{Feature, Row};

#[derive(Debug, Clone, Copy)]
struct Entry {
    uses: u64,
    last_used: Option<u64>,
    since: u64,
}

impl Entry {
    const fn new(since: u64) -> Self {
        Self {
            uses: 0,
            last_used: None,
            since,
        }
    }
}

fn secs(at: SystemTime) -> u64 {
    at.duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs()
}

fn time(secs: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(secs)
}

fn parse_line(line: &str) -> Option<(String, Entry)> {
    let mut parts = line.split('\t');
    let name = parts.next()?.to_owned();
    let uses = parts.next()?.parse().ok()?;
    let last_used = match parts.next()? {
        "-" => None,
        at => Some(at.parse().ok()?),
    };
    let since = parts.next()?.parse().ok()?;
    let entry = Entry {
        uses,
        last_used,
        since,
    };
    parts.next().is_none().then_some((name, entry))
}

/// The counters in a file.
#[derive(Debug)]
pub struct UsageFile {
    path: PathBuf,
    writing: Mutex<()>,
}

impl UsageFile {
    /// The store in the file at `path`; the file is created by the first write.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            writing: Mutex::new(()),
        }
    }

    fn load(&self) -> io::Result<BTreeMap<String, Entry>> {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        // A damaged file is an error, never an empty history that the next write would make permanent.
        text.lines()
            .map(|line| {
                parse_line(line)
                    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "damaged usage file"))
            })
            .collect()
    }

    fn save(&self, entries: &BTreeMap<String, Entry>) -> io::Result<()> {
        let mut text = String::new();
        for (name, e) in entries {
            let last = e
                .last_used
                .map_or_else(|| "-".to_owned(), |v| v.to_string());
            writeln!(text, "{name}\t{}\t{last}\t{}", e.uses, e.since).ok();
        }
        // Written beside and renamed: a crash leaves the old file or the new one, not a half.
        let next = self.path.with_extension("next");
        std::fs::write(&next, text)?;
        std::fs::rename(next, &self.path)
    }

    fn change(&self, edit: impl FnOnce(&mut BTreeMap<String, Entry>)) -> io::Result<()> {
        let _held = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut entries = self.load()?;
        edit(&mut entries);
        self.save(&entries)
    }

    /// Starts counting every function of `F` that is not counted yet, with zero. Call once at the start of the
    /// service. A failure is logged and changes nothing else.
    pub fn register<F: Feature>(&self, now: SystemTime) {
        let written = self.change(|entries| {
            for feature in F::ALL {
                entries
                    .entry(feature.name().to_owned())
                    .or_insert_with(|| Entry::new(secs(now)));
            }
        });
        if let Err(e) = written {
            tracing::warn!(error = %e, "usage.register_failed");
        }
    }

    /// Counts one use. A failure is logged and never reaches the function that was used.
    pub fn record<F: Feature>(&self, feature: F, now: SystemTime) {
        let at = secs(now);
        let written = self.change(|entries| {
            let entry = entries
                .entry(feature.name().to_owned())
                .or_insert_with(|| Entry::new(at));
            entry.uses = entry.uses.saturating_add(1);
            entry.last_used = entry.last_used.max(Some(at));
        });
        if let Err(e) = written {
            tracing::warn!(error = %e, feature = feature.name(), "usage.record_failed");
        }
    }

    /// Every function of `F`, also the never used ones, in the order of the list.
    ///
    /// # Errors
    /// The file cannot be read or is damaged.
    pub fn report<F: Feature>(&self, now: SystemTime) -> io::Result<Vec<Row>> {
        let entries = self.load()?;
        Ok(F::ALL
            .iter()
            .map(|feature| {
                let entry = entries
                    .get(feature.name())
                    .copied()
                    .unwrap_or_else(|| Entry::new(secs(now)));
                Row {
                    feature: feature.name(),
                    uses: entry.uses,
                    last_used: entry.last_used.map(time),
                    tracked_since: time(entry.since),
                }
            })
            .collect())
    }
}
