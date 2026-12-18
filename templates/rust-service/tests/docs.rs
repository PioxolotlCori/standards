//! Documentation that cannot drift from the code: every scenario of the specification has a test marker or is
//! explicitly accepted by hand, and the data map describes every column of the migrations (when there are any).
#![expect(
    clippy::panic,
    clippy::string_slice,
    reason = "test helpers parse ASCII markers and must fail loudly"
)]

use std::fs;
use std::path::Path;

/// Prefix of scenario identifiers in `docs/spec.md`, e.g. `SVC-1.2`.
const PREFIX: &str = "SVC-";
/// Words that mark a scenario accepted by hand instead of by a test.
const MANUAL: &str = "akceptacja ręczna";

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

/// All scenario identifiers (`PREFIX` + `x.y`) in a text.
fn scenario_ids(text: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut rest = text;
    while let Some(pos) = rest.find(PREFIX) {
        let tail = &rest[pos + PREFIX.len()..];
        let id: String = tail
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let id = id.trim_end_matches('.');
        if id.contains('.') {
            ids.push(format!("{PREFIX}{id}"));
        }
        rest = tail;
    }
    ids
}

fn test_sources(dir: &Path, out: &mut String) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            test_sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs")
            && path.to_string_lossy().contains("tests")
        {
            out.push_str(&fs::read_to_string(&path).unwrap());
        }
    }
}

#[test]
fn every_scenario_has_a_test_or_manual_acceptance() {
    // Defect: a requirement in docs/spec.md has no test and nobody notices that it is unverified.
    let spec = read("docs/spec.md");
    let mut sources = String::new();
    test_sources(Path::new("src"), &mut sources);
    test_sources(Path::new("tests"), &mut sources);
    let markers: Vec<String> = sources
        .lines()
        .filter(|l| l.contains("spec:"))
        .flat_map(scenario_ids)
        .collect();
    let scenarios: Vec<&str> = spec
        .lines()
        .filter(|l| l.trim_start().starts_with(&format!("- **{PREFIX}")))
        .collect();
    assert!(!scenarios.is_empty(), "docs/spec.md has no scenarios");
    let missing: Vec<String> = scenarios
        .iter()
        .filter(|line| !line.contains(MANUAL))
        .filter_map(|line| scenario_ids(line).into_iter().next())
        .filter(|id| !markers.contains(id))
        .collect();
    assert!(
        missing.is_empty(),
        "scenarios without a test marker: {missing:?}"
    );
}

/// `(table, column)` of every `CREATE TABLE name (...)` in `migrations/*.sql`.
fn migration_columns() -> Vec<(String, String)> {
    let Ok(dir) = fs::read_dir("migrations") else {
        return Vec::new();
    };
    let mut files: Vec<_> = dir.map(|e| e.unwrap().path()).collect();
    files.sort();
    let mut columns = Vec::new();
    for file in files {
        let sql = fs::read_to_string(&file).unwrap();
        let mut rest = sql.as_str();
        while let Some(start) = rest.find("CREATE TABLE ") {
            let body = &rest[start + "CREATE TABLE ".len()..];
            let open = body.find('(').unwrap();
            let table = body[..open]
                .trim()
                .trim_start_matches("IF NOT EXISTS ")
                .to_owned();
            let end = body.find("\n);").unwrap();
            for line in body[open + 1..end].lines() {
                let Some(name) = line.split_whitespace().next() else {
                    continue;
                };
                let constraint = [
                    "PRIMARY",
                    "UNIQUE",
                    "CONSTRAINT",
                    "CHECK",
                    "FOREIGN",
                    "EXCLUDE",
                    "--",
                ]
                .iter()
                .any(|k| name.starts_with(k));
                if !constraint {
                    columns.push((table.clone(), name.trim_end_matches(',').to_owned()));
                }
            }
            rest = &body[end..];
        }
    }
    columns
}

#[test]
fn data_map_describes_every_column() {
    // Defect: a migration adds a column and docs/baza.md silently stops describing the data (GDPR data map).
    let columns = migration_columns();
    if columns.is_empty() {
        return;
    }
    let doc = read("docs/baza.md");
    let missing: Vec<String> = columns
        .into_iter()
        .filter(|(_, column)| !doc.contains(&format!("| `{column}` |")))
        .map(|(table, column)| format!("{table}.{column}"))
        .collect();
    assert!(
        missing.is_empty(),
        "docs/baza.md does not describe: {missing:?}"
    );
}
