//! Documentation that cannot drift from the code: every scenario of the specification has a test marker, every
//! marked test asserts something (N7 of maszynownia), and the data map describes every column of the migrations
//! (when there are any). `masz check` (U2-U4) checks scenario coverage too, against the `JUnit` report; this file keeps
//! a Rust-side check that runs with `cargo test` alone, also where `masz` does not run.
#![expect(
    clippy::panic,
    clippy::string_slice,
    reason = "test helpers parse ASCII markers and must fail loudly"
)]

use std::fs;
use std::path::{Path, PathBuf};

/// Prefix of scenario identifiers in `openspec/specs/**/spec.md`, e.g. `SVC-001.2`.
const PREFIX: &str = "SVC-";
/// Test marker. Built from two parts so this file does not mark itself.
const MARKER: &str = concat!("//", " spec:");
/// What counts as an assertion in a marked test (N7). `#[should_panic]` on the test counts too.
const ASSERTIONS: [&str; 6] = [
    "assert!(",
    "assert_eq!(",
    "assert_ne!(",
    "assert_matches!(",
    ".unwrap_err()",
    ".expect_err(",
];

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// All scenario identifiers (`PREFIX` + `NNN.n`) in a text.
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

/// Files under `dir` (recursively) accepted by `keep`, sorted.
fn files(dir: &Path, keep: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, keep, out);
        } else if keep(&path) {
            out.push(path);
        }
    }
    out.sort();
}

/// Rust test sources: `tests/**/*.rs` and `src/**` files or directories named `tests`.
fn test_files() -> Vec<PathBuf> {
    let is_test = |p: &Path| {
        p.extension().is_some_and(|e| e == "rs") && p.to_string_lossy().contains("tests")
    };
    let mut out = Vec::new();
    files(Path::new("src"), &is_test, &mut out);
    files(Path::new("tests"), &is_test, &mut out);
    out
}

#[test]
fn every_scenario_has_a_test() {
    // Defect: a requirement in openspec/specs/ has no test and nobody notices that it is unverified.
    let mut specs = Vec::new();
    files(
        Path::new("openspec/specs"),
        &|p| p.file_name().is_some_and(|n| n == "spec.md"),
        &mut specs,
    );
    assert!(!specs.is_empty(), "openspec/specs/ has no spec.md");
    let markers: Vec<String> = test_files()
        .iter()
        .flat_map(|f| {
            read(f)
                .lines()
                .filter(|l| l.contains(MARKER))
                .flat_map(scenario_ids)
                .collect::<Vec<_>>()
        })
        .collect();
    let scenarios: Vec<String> = specs
        .iter()
        .flat_map(|f| {
            read(f)
                .lines()
                .filter(|l| l.trim_start().starts_with("#### Scenario:"))
                .filter_map(|l| scenario_ids(l).into_iter().next())
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(!scenarios.is_empty(), "openspec/specs/ has no scenarios");
    let missing: Vec<&String> = scenarios
        .iter()
        .filter(|id| !markers.contains(id))
        .collect();
    assert!(
        missing.is_empty(),
        "scenarios without a test marker: {missing:?}"
    );
}

/// Names of test functions that carry a spec marker but assert nothing (N7). A test starts at an attribute line
/// ending in `test]` or `test(...)]` (`#[test]`, `#[tokio::test]`, `#[sqlx::test(...)]`); its body is matched by
/// counting braces, which is enough for test code (a brace inside a string literal can mislead it: then the test is
/// reported, never hidden, unless the string also holds an assertion).
fn unasserted(source: &str) -> Vec<String> {
    let lines: Vec<&str> = source.lines().collect();
    let mut found = Vec::new();
    let mut attrs = String::new();
    let mut at = 0;
    while at < lines.len() {
        let line = lines.get(at).copied().unwrap_or_default().trim();
        at += 1;
        if line.starts_with("#[") {
            attrs.push_str(line);
            continue;
        }
        if line.is_empty() || line.starts_with("//") {
            continue; // comments between the attributes and `fn` keep the attributes
        }
        let is_test = attrs.contains("test]") || attrs.contains("test(");
        let name = line
            .split("fn ")
            .nth(1)
            .and_then(|rest| rest.split(['(', '<']).next())
            .map(str::to_owned);
        let should_panic = attrs.contains("should_panic");
        attrs.clear();
        let (Some(name), true) = (name, is_test) else {
            continue;
        };
        let mut depth = 0_i32;
        let mut body = String::new();
        let mut opened = false;
        at -= 1;
        while at < lines.len() {
            let text = lines.get(at).copied().unwrap_or_default();
            at += 1;
            body.push_str(text);
            body.push('\n');
            depth += i32::try_from(text.matches('{').count()).unwrap_or(0);
            depth -= i32::try_from(text.matches('}').count()).unwrap_or(0);
            opened |= text.contains('{');
            if opened && depth <= 0 {
                break;
            }
        }
        let asserts = should_panic || ASSERTIONS.iter().any(|a| body.contains(a));
        if body.contains(MARKER) && !asserts {
            found.push(name);
        }
    }
    found
}

#[test]
fn every_marked_test_asserts_something() {
    // Defect: a test carries `spec:` and passes without checking anything, so the scenario looks verified (N7).
    let offenders: Vec<String> = test_files()
        .iter()
        .flat_map(|f| {
            unasserted(&read(f))
                .into_iter()
                .map(|name| format!("{}: {name}", f.display()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "tests with a spec marker and no assertion: {offenders:?}"
    );
}

#[test]
fn a_marked_test_without_assertion_is_reported() {
    // Defect: the N7 check above passes everything, e.g. after a change of the marker or the attribute parsing.
    let marker = MARKER;
    let source = format!(
        "#[test]\nfn only_runs() {{\n    {marker} SVC-001.1\n    let _ = 1 + 1;\n}}\n\n\
         #[tokio::test]\nasync fn checks() {{\n    {marker} SVC-001.1\n    assert_eq!(2, 1 + 1);\n}}\n\n\
         #[test]\n#[should_panic(expected = \"boom\")]\nfn panics() {{\n    {marker} SVC-001.1\n    run();\n}}\n\n\
         #[test]\n// a comment between the attribute and fn\nfn also_runs() {{\n    {marker} SVC-001.1\n}}\n\n\
         #[test]\nfn unmarked() {{\n    let _ = 2;\n}}\n"
    );
    assert_eq!(
        unasserted(&source),
        vec!["only_runs".to_owned(), "also_runs".to_owned()]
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
    let doc = read(Path::new("docs/baza.md"));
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
