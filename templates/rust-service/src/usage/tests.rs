use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::file::UsageFile;
use super::{UNUSED_AFTER_DAYS, parse_args, render};

crate::features! {
    /// Functions of the test.
    enum Sample {
        Scan => "scan.evening",
        Page => "journal.page",
    }
}

const DAY: Duration = Duration::from_hours(24);

fn start() -> SystemTime {
    UNIX_EPOCH + DAY * 20_000
}

fn path(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("usage-{}-{name}", std::process::id()));
    std::fs::remove_file(&path).ok();
    path
}

#[test]
fn a_use_changes_the_count_and_the_date_and_an_unused_function_stays_at_zero() {
    // Defect: a use is not counted or not dated, or a function nobody used is missing from the report.
    // spec: USE-001.1
    let path = path("count");
    let store = UsageFile::new(path.clone());
    store.register::<Sample>(start());
    store.record(Sample::Scan, start() + DAY);
    store.record(Sample::Scan, start() + DAY * 3);
    let rows = store.report::<Sample>(start() + DAY * 4).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].feature, "scan.evening");
    assert_eq!(rows[0].uses, 2);
    assert_eq!(rows[0].last_used, Some(start() + DAY * 3));
    assert_eq!(rows[1].feature, "journal.page");
    assert_eq!(rows[1].uses, 0);
    assert_eq!(rows[1].last_used, None);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn the_numbers_survive_a_restart() {
    // Defect: a restart of the service starts the counting again, so nothing looks old enough to be unused.
    // spec: USE-001.2
    let path = path("restart");
    let first = UsageFile::new(path.clone());
    first.register::<Sample>(start());
    first.record(Sample::Page, start());
    let second = UsageFile::new(path.clone());
    second.register::<Sample>(start() + DAY * 100);
    let rows = second.report::<Sample>(start() + DAY * 100).unwrap();
    assert_eq!(rows[1].uses, 1);
    assert_eq!(rows[1].last_used, Some(start()));
    assert_eq!(rows[0].tracked_since, start());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_store_that_cannot_be_written_does_not_fail_the_caller() {
    // Defect: a full or missing disk turns every use of a function into a failure or a crash.
    // spec: USE-001.3
    let store = UsageFile::new(path("no-such-dir").join("usage"));
    store.register::<Sample>(start());
    store.record(Sample::Scan, start());
    assert_eq!(store.report::<Sample>(start()).unwrap()[0].uses, 0);
}

#[test]
fn a_damaged_file_is_not_overwritten() {
    // Defect: one bad line makes the next write replace the whole history with an empty one.
    // spec: USE-001.4
    let path = path("damaged");
    std::fs::write(&path, "scan.evening\tmany\n").unwrap();
    let store = UsageFile::new(path.clone());
    store.record(Sample::Scan, start());
    assert!(store.report::<Sample>(start()).is_err());
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "scan.evening\tmany\n"
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn unused_means_ninety_days_without_a_use_or_since_counting_began() {
    // Defect: a new function is offered for removal at once, or an old never used one never is.
    // spec: USE-002.1
    let path = path("unused");
    let store = UsageFile::new(path.clone());
    store.register::<Sample>(start());
    store.record(Sample::Scan, start() + DAY * 10);
    let at = |days| {
        let now = start() + DAY * days;
        render(
            &store.report::<Sample>(now).unwrap(),
            Some(UNUSED_AFTER_DAYS),
            now,
        )
    };
    assert_eq!(at(89), "");
    assert_eq!(
        at(90),
        "journal.page\tuses=0\tlast_used=never\ttracked=90d\n"
    );
    assert_eq!(
        at(100),
        "scan.evening\tuses=1\tlast_used=90d_ago\ttracked=100d\n\
         journal.page\tuses=0\tlast_used=never\ttracked=100d\n"
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn the_command_takes_nothing_or_a_number_of_days() {
    // Defect: a mistyped argument is silently read as "show everything".
    // spec: USE-002.2
    let args = |line: &str| -> Vec<String> { line.split_whitespace().map(str::to_owned).collect() };
    assert_eq!(parse_args(&args("")), Some(None));
    assert_eq!(parse_args(&args("--unused 90")), Some(Some(90)));
    assert_eq!(parse_args(&args("--unused")), None);
    assert_eq!(parse_args(&args("--unused soon")), None);
    assert_eq!(parse_args(&args("all")), None);
}
