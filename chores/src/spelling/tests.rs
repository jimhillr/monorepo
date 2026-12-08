use std::collections::BTreeMap;

use super::*;

fn typo(path: &str, word: &str) -> Typo {
    Typo {
        path: path.into(),
        line_num: 1,
        word: word.into(),
        corrections: vec!["fixed".into()],
    }
}

#[test]
fn project_is_the_top_level_directory() {
    assert_eq!(project_of("sparkhill/blue_eel/src/x.rs"), "sparkhill");
    assert_eq!(project_of("./bear_down/README.md"), "bear_down");
    assert_eq!(project_of("AGENTS.md"), ".");
}

#[test]
fn parses_typos_json_lines() {
    let out = r#"{"type":"binary_file","path":"./a.png"}
{"type":"typo","path":"./sparkhill/x.md","line_num":3,"byte_offset":4,"typo":"wrongword","corrections":["rightword"]}
"#;
    let found = typos::parse(out);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, "sparkhill/x.md");
    assert_eq!(found[0].word, "wrongword");
    assert_eq!(found[0].corrections, vec!["rightword"]);
}

#[test]
fn project_words_allow_any_case() {
    let w = ProjectWords::parse("words = [\"Zork\"]\n");
    assert!(w.allows("zork"));
    assert!(w.allows("ZORK"));
    assert!(!w.allows("badword"));
    assert!(ProjectWords::parse("wurds = 1").broken);
}

#[test]
fn classifies_errors_pending_and_allowed() {
    let mut projects = BTreeMap::new();
    projects.insert("a".to_string(), ProjectWords::parse("words = [\"zork\"]"));
    projects.insert(
        "b".to_string(),
        ProjectWords::parse("pending = \"issues/spelling-cleanup.md\""),
    );
    projects.insert(
        "c".to_string(),
        ProjectWords::parse("pending = \"issues/spelling-cleanup.md\""),
    );
    let found = vec![
        typo("a/font.rs", "zork"),
        typo("a/ui.rs", "badword"),
        typo("b/ui.rs", "otherword"),
        typo("README.md", "typoword"),
    ];
    let report = classify(found, &projects);
    let errors: Vec<&str> = report.errors.iter().map(|t| t.path.as_str()).collect();
    assert_eq!(errors, vec!["a/ui.rs", "README.md"]);
    assert_eq!(report.pending["b"].len(), 1);
    assert_eq!(report.clean_but_pending, vec!["c"]);
    assert!(!report.ok());
}

#[test]
fn clean_repo_passes() {
    let report = classify(vec![], &BTreeMap::new());
    assert!(report.ok());
    assert!(render(&report, false).contains("0 error(s)"));
}
