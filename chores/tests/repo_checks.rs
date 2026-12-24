//! The audit's file checks end to end (`chores diagrams`, `private-ready`,
//! `skills`): what fails, and that a baseline hides only what it lists.

mod common;

use common::Repo;

const BARE_DIAGRAM: &str = "# Flow\n\n```mermaid\nflowchart LR\n  a --> b\n```\n";

#[test]
fn a_diagram_without_caption_or_description_fails() {
    let repo = Repo::new();
    repo.write("docs/flow.md", BARE_DIAGRAM);
    repo.stage();
    let ran = repo.chores(&["diagrams"]);
    assert!(!ran.ok);
    assert!(
        ran.stdout.contains("error[DIA-201] docs/flow.md:3"),
        "{}",
        ran.stdout
    );
    assert!(
        ran.stdout.contains("error[DIA-205] docs/flow.md:3"),
        "{}",
        ran.stdout
    );
    assert!(
        ran.stdout.contains("2 error(s), 0 baselined"),
        "{}",
        ran.stdout
    );
}

#[test]
fn the_diagram_baseline_covers_todays_findings_and_no_new_ones() {
    let repo = Repo::new();
    repo.write("standards/README.md", "");
    repo.write("docs/old.md", BARE_DIAGRAM);
    repo.write("docs/old.svg", "<svg/>");
    repo.stage();
    assert!(repo.chores(&["diagrams", "--write-baseline"]).ok);
    let baseline = repo.read("standards/diagrams-baseline.toml");
    assert_eq!(baseline.matches("[[entry]]").count(), 3, "{baseline}");
    let ran = repo.chores(&["diagrams"]);
    assert!(ran.ok, "{}", ran.stdout);
    assert!(ran.stdout.contains("ok (3 baselined"), "{}", ran.stdout);

    repo.write("docs/new.md", BARE_DIAGRAM);
    repo.stage();
    let ran = repo.chores(&["diagrams"]);
    assert!(!ran.ok);
    assert!(ran.stdout.contains("docs/new.md"));
    assert!(!ran.stdout.contains("docs/old.md"), "{}", ran.stdout);
}

#[test]
fn a_drawing_in_docs_needs_its_source() {
    let repo = Repo::new();
    repo.write("docs/no-source.svg", "<svg/>");
    repo.write("docs/empty.excalidraw.svg", "<svg/>");
    // Each of these can be edited again, or isn't a drawing in docs.
    repo.write(
        "docs/drawn.svg",
        "<svg><!-- payload-type:excalidraw --></svg>",
    );
    repo.write(
        "docs/scene.excalidraw.svg",
        "<svg><!-- excalidraw --></svg>",
    );
    repo.write("docs/from-mermaid.svg", "<svg/>");
    repo.write("docs/from-mermaid.mmd", "flowchart LR");
    repo.write("docs/favicon.svg", "<svg/>");
    repo.write("web/logo.svg", "<svg/>");
    repo.stage();
    let ran = repo.chores(&["diagrams", "--json"]);
    assert!(!ran.ok);
    let report: serde_json::Value = serde_json::from_str(&ran.stdout).unwrap();
    let mut found: Vec<(&str, &str)> = report["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e["file"].as_str().unwrap(), e["rule"].as_str().unwrap()))
        .collect();
    found.sort_unstable();
    assert_eq!(
        found,
        [
            ("docs/empty.excalidraw.svg", "DIA-301"),
            ("docs/no-source.svg", "DIA-302"),
        ]
    );
}

#[test]
fn a_crowded_diagram_only_warns() {
    let repo = Repo::new();
    let edges: String = (0..21)
        .map(|i| format!("  n{i} --> n{}\n", i + 1))
        .collect();
    repo.write(
        "docs/big.md",
        &format!("Every step.\n\n```mermaid\nflowchart LR\n  accTitle: Steps\n  accDescr: All of them.\n{edges}```\n"),
    );
    repo.stage();
    let ran = repo.chores(&["diagrams"]);
    assert!(ran.ok, "{}", ran.stdout);
    assert!(
        ran.stdout.contains("warning[DIA-202] docs/big.md"),
        "{}",
        ran.stdout
    );
}

#[test]
fn a_deployed_app_may_not_depend_on_public_github() {
    let repo = Repo::new();
    let api = "const A: &str = \"https://api.github.com/repos/x/y\";\n";
    let link = "const L: &str = \"https://github.com/jimhillr/monorepo\";\n";
    repo.write("bear_down/web/src/main.rs", &format!("{api}{link}"));
    // Pane's reader can open the private repo; the rest never ship.
    repo.write("pane/web/src/main.rs", link);
    repo.write("bear_down/web/src/page_tests.rs", link);
    repo.write("chores/src/main.rs", api);
    repo.stage();
    let ran = repo.chores(&["private-ready"]);
    assert!(!ran.ok);
    let out = &ran.stdout;
    assert!(
        out.contains("error[PRV-001] bear_down/web/src/main.rs:1"),
        "{out}"
    );
    assert!(
        out.contains("error[PRV-002] bear_down/web/src/main.rs:2"),
        "{out}"
    );
    assert!(
        out.contains("private-ready: 2 error(s), 0 baselined"),
        "{out}"
    );
}

#[test]
fn the_private_ready_baseline_covers_todays_findings_and_no_new_ones() {
    let repo = Repo::new();
    let link = "const L: &str = \"https://github.com/jimhillr/monorepo\";\n";
    repo.write("standards/README.md", "");
    repo.write("cookbook/web/src/old.rs", link);
    repo.stage();
    assert!(repo.chores(&["private-ready", "--write-baseline"]).ok);
    let ran = repo.chores(&["private-ready"]);
    assert!(ran.ok, "{}", ran.stdout);
    assert!(ran.stdout.contains("ok (1 baselined)"), "{}", ran.stdout);

    repo.write("cookbook/web/src/new.rs", link);
    repo.stage();
    let ran = repo.chores(&["private-ready", "--json"]);
    assert!(!ran.ok);
    let report: serde_json::Value = serde_json::from_str(&ran.stdout).unwrap();
    assert_eq!(report["errors"].as_array().unwrap().len(), 1);
    assert_eq!(report["errors"][0]["file"], "cookbook/web/src/new.rs");
    assert_eq!(report["baselined"], 1);
}

#[test]
fn skills_are_checked_where_every_agent_reads_them() {
    let repo = Repo::new();
    let good = "---\nname: tidy\ndescription: >\n  Tidies\n  things.\n---\n";
    repo.write(".agents/skills/tidy/SKILL.md", good);
    std::fs::create_dir(repo.root().join(".claude")).unwrap();
    let link = repo.root().join(".claude/skills");
    std::os::unix::fs::symlink("../.agents/skills", &link).unwrap();
    let ran = repo.chores(&["skills"]);
    assert!(ran.ok, "{}", ran.stderr);
    assert_eq!(ran.stdout, "skills: ok\n");

    // A copy, or a link elsewhere, would drift from `.agents/skills`.
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink("../elsewhere", &link).unwrap();
    std::fs::create_dir(repo.root().join(".agents/skills/empty")).unwrap();
    repo.write(".agents/skills/other/SKILL.md", good);
    let ran = repo.chores(&["skills"]);
    assert!(!ran.ok);
    assert!(
        ran.stderr.contains("found: '../elsewhere'"),
        "{}",
        ran.stderr
    );
    assert!(
        ran.stderr.contains("empty: missing required SKILL.md"),
        "{}",
        ran.stderr
    );
    assert!(
        ran.stderr.contains("does not match directory name `other`"),
        "{}",
        ran.stderr
    );
}
