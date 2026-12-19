//! Documentation that cannot drift from the code: every scenario of the specification has a test marker, every
//! marked test runs and asserts something (N6, N7 of maszynownia), and the data map describes every column of the
//! migrations (when there are any). `masz check` checks scenario coverage too (U2-U4, against the `JUnit` report of
//! nextest); this file keeps a Rust-side check that runs with `cargo test` alone, also where `masz` does not run.
#![expect(
    clippy::panic,
    clippy::string_slice,
    reason = "test helpers parse ASCII markers and must fail loudly"
)]

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use support::{Source, asserts, markers, scenario_id, tests};

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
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

/// Rust test sources: `tests/**/*.rs` and `src/**` files or directories named `tests` (as `.masz/config.toml`).
fn test_files() -> Vec<PathBuf> {
    let is_test = |p: &Path| {
        p.extension().is_some_and(|e| e == "rs") && p.to_string_lossy().contains("tests")
    };
    let mut out = Vec::new();
    files(Path::new("src"), &is_test, &mut out);
    files(Path::new("tests"), &is_test, &mut out);
    out
}

/// Scenario ids of every `#### Scenario:` heading in `openspec/specs/**/spec.md`, and the headings without one.
fn scenarios() -> (Vec<String>, Vec<String>) {
    let mut specs = Vec::new();
    files(
        Path::new("openspec/specs"),
        &|p| p.file_name().is_some_and(|n| n == "spec.md"),
        &mut specs,
    );
    let (mut ids, mut broken) = (Vec::new(), Vec::new());
    for spec in specs {
        for line in read(&spec).lines() {
            let Some(rest) = line.trim_start().strip_prefix("#### Scenario:") else {
                continue;
            };
            let chars: Vec<char> = rest.trim_start().chars().collect();
            match scenario_id(&chars, 0) {
                Some((id, _)) => ids.push(id),
                None => broken.push(format!("{}: {line}", spec.display())),
            }
        }
    }
    (ids, broken)
}

/// Problems of one test source: (scenario ids marked on tests, problems: stray markers, ignored or unasserted tests).
fn check_source(name: &str, text: &str) -> (Vec<String>, Vec<String>) {
    let src = Source::new(text);
    let found = tests(&src);
    let (mut covered, mut problems) = (Vec::new(), Vec::new());
    for (at, ids) in markers(&src) {
        let Some(owner) = found.iter().find(|t| t.span.0 <= at && at <= t.span.1) else {
            problems.push(format!("{name}: marker {ids:?} outside any test function"));
            continue;
        };
        if owner.ignored {
            problems.push(format!(
                "{name}: {} is #[ignore]d but marks {ids:?} (N6)",
                owner.name
            ));
        } else if !owner.should_panic && !asserts(&src.code, owner.body) {
            problems.push(format!(
                "{name}: {} marks {ids:?} but asserts nothing (N7)",
                owner.name
            ));
        }
        covered.extend(ids);
    }
    (covered, problems)
}

#[test]
fn every_scenario_has_a_running_asserting_test() {
    // Defect: a requirement in openspec/specs/ has no test, or only an ignored or assertion-free one, and nobody
    // notices that it is unverified (N6, N7).
    let (ids, broken) = scenarios();
    assert!(!ids.is_empty(), "openspec/specs/ has no scenarios");
    assert!(
        broken.is_empty(),
        "scenario headings without an id: {broken:?}"
    );
    let (mut covered, mut problems) = (Vec::new(), Vec::new());
    for file in test_files() {
        let (c, p) = check_source(&file.display().to_string(), &read(&file));
        covered.extend(c);
        problems.extend(p);
    }
    assert!(problems.is_empty(), "{problems:#?}");
    let missing: Vec<&String> = ids.iter().filter(|id| !covered.contains(id)).collect();
    assert!(
        missing.is_empty(),
        "scenarios without a test marker: {missing:?}"
    );
}

/// `check_source` problems for a sample where `@SPEC` stands for the marker (kept out of this file's own comments).
fn problems_in(sample: &str) -> Vec<String> {
    let marker = concat!("//", " spec:");
    check_source("sample.rs", &sample.replace("@SPEC", marker)).1
}

#[test]
fn assertions_in_comments_strings_or_lookalike_macros_do_not_count() {
    // Defect: N7 is satisfied by `// assert!`, by "assert!(x)" in a string or by an own `my_assert!` macro.
    let sample = r#"
#[test]
fn in_comment() {
    @SPEC SVC-001.1
    // assert!(true);
    /* assert_eq!(1, 1) */
}

#[test]
fn in_string() {
    @SPEC SVC-001.1
    let _ = "assert!(x)";
    let _ = r"assert_eq!(1, 1)";
}

#[test]
fn own_macro() {
    @SPEC SVC-001.1
    my_assert!();
}
"#;
    let found = problems_in(sample);
    assert_eq!(found.len(), 3, "{found:#?}");
}

#[test]
fn real_assertions_count() {
    // Defect: N7 rejects good tests (insta snapshots, `assert!` with braces, `should_panic`, `unwrap_err`).
    let sample = r#"
#[test]
fn snapshot() {
    @SPEC SVC-001.1
    insta::assert_snapshot!(render());
}

#[tokio::test]
async fn braces() {
    @SPEC SVC-001.1
    assert! { ok() };
}

#[test]
#[should_panic(expected = "boom")]
fn panics() {
    @SPEC SVC-001.1
    run();
}

#[test]
fn fails() {
    @SPEC SVC-001.1
    let _ = parse("x").unwrap_err();
}
"#;
    assert_eq!(problems_in(sample), Vec::<String>::new());
}

#[test]
fn tests_are_found_however_they_are_written() {
    // Defect: a multi-line attribute, a marker above `#[test]`, `#[ test ]`, `cfg_attr(.., test)` or a stray brace
    // in a string hides an unasserted test from N7.
    let sample = r#"
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "x"
)]
fn multi_line_attribute() {
    @SPEC SVC-001.1
}

@SPEC SVC-001.1
#[ test ]
fn marker_above() {
    let _ = "}";
}

#[cfg_attr(unix, test)]
fn cfg_attr_test() {
    let _ = '{';
    @SPEC SVC-001.1
}

fn helper() {
    assert!(true);
}
"#;
    let found = problems_in(sample);
    assert_eq!(found.len(), 3, "{found:#?}");
}

#[test]
fn ignored_marked_tests_and_stray_markers_fail() {
    // Defect: an `#[ignore]`d test or a marker outside any test counts as coverage (N6).
    let sample = r#"
#[test]
#[ignore = "should_panic later"]
fn ignored() {
    @SPEC SVC-001.1
    assert!(false);
}

fn not_a_test() {
    @SPEC SVC-001.1
    assert!(true);
}
"#;
    let found = problems_in(sample);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found.iter().any(|p| p.contains("N6")), "{found:#?}");
}

#[test]
fn conditional_attributes_are_read_conservatively() {
    // Defect: `cfg_attr(pred, should_panic)` excuses a test from asserting, or a nested predicate such as
    // `all(unix, ignore, not(windows))` is read as an `ignore` or `test` attribute.
    let sample = r#"
#[test]
#[cfg_attr(unix, should_panic)]
fn conditional_panic() {
    @SPEC SVC-001.1
    run();
}

#[test]
#[cfg_attr(all(unix, ignore, not(windows)), expect(dead_code))]
fn nested_predicate() {
    @SPEC SVC-001.1
    assert!(ok());
}

#[cfg_attr(any(test, feature = "x"), expect(dead_code))]
fn helper_not_a_test() {}

#[cfg_attr(unix, ignore)]
#[test]
fn conditional_ignore() {
    @SPEC SVC-001.1
    assert!(true);
}
"#;
    let found = problems_in(sample);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found
            .iter()
            .any(|p| p.contains("conditional_panic") && p.contains("N7")),
        "{found:#?}"
    );
    assert!(
        found
            .iter()
            .any(|p| p.contains("conditional_ignore") && p.contains("N6")),
        "{found:#?}"
    );
    let names: Vec<String> = tests(&Source::new(sample))
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(
        names,
        [
            "conditional_panic",
            "nested_predicate",
            "conditional_ignore"
        ]
    );
}

#[test]
fn proptest_assertions_count_and_macro_templates_are_not_tests() {
    // Defect: `prop_assert_eq!` is rejected as no assertion, `prop_assume!` is accepted as one, or a test written
    // inside a `macro_rules!` template counts as a real test with coverage.
    let sample = r"
#[test]
fn property() {
    @SPEC SVC-001.1
    prop_assert_eq!(f(1), 1);
}

#[test]
fn assumption_only() {
    @SPEC SVC-001.1
    prop_assume!(x > 0);
}

macro_rules! generate {
    () => {
        #[test]
        fn generated() {
            @SPEC SVC-001.1
            assert!(true);
        }
    };
}
";
    let found = problems_in(sample);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(
        found.iter().any(|p| p.contains("assumption_only")),
        "{found:#?}"
    );
    assert!(
        found.iter().any(|p| p.contains("outside any test")),
        "{found:#?}"
    );
}

#[test]
fn nested_conditional_attributes_are_expanded() {
    // Defect: `cfg_attr(a, cfg_attr(b, ignore))` hides an ignored test from N6, or a nested `test` or
    // `should_panic` is missed or excuses a test from asserting.
    let sample = r"
#[test]
#[cfg_attr(unix, cfg_attr(not(windows), ignore))]
fn nested_ignore() {
    @SPEC SVC-001.1
    assert!(true);
}

#[test]
#[cfg_attr(unix, expect(dead_code), cfg_attr(not(windows), ignore))]
fn nested_ignore_with_others() {
    @SPEC SVC-001.1
    assert!(true);
}

#[cfg_attr(unix, cfg_attr(all(), test))]
fn nested_test() {
    @SPEC SVC-001.1
}

#[test]
#[cfg_attr(unix, cfg_attr(not(windows), should_panic))]
fn nested_panic() {
    @SPEC SVC-001.1
    run();
}
";
    let found = problems_in(sample);
    assert_eq!(found.len(), 4, "{found:#?}");
    for (name, rule) in [
        ("nested_ignore", "N6"),
        ("nested_ignore_with_others", "N6"),
        ("nested_test", "N7"),
        ("nested_panic", "N7"),
    ] {
        let hit = found
            .iter()
            .any(|p| p.contains(&format!(" {name} ")) && p.contains(rule));
        assert!(hit, "{name}: {found:#?}");
    }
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
