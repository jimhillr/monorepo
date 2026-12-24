//! Each rule fails on what it is for and passes on the fix.

use std::fs;

use super::check;

const DEPLOYS: [(&str, &str); 7] = [
    ("bear/docs/project.toml", "plane = \"product\"\n"),
    (
        "bear/site/wrangler.toml",
        "name = \"bear\"\npages_build_output_dir = \"dist\"\n",
    ),
    (
        "bear/live/wrangler.toml",
        "name = \"live\"\n[[d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"bear\"\n",
    ),
    ("account/docs/project.toml", "plane = \"shared\"\n"),
    ("account/wrangler.toml", "name = \"account\"\n"),
    ("pane/docs/project.toml", "plane = \"dev\"\n"),
    (
        "pane/wrangler.toml",
        "name = \"pane\"\n[[services]]\nbinding = \"ACCOUNT\"\nservice = \"account\"\n",
    ),
];

/// A file that says why each of bear's parts exists.
const WHYS: &str = r#"
[[part]]
name = "bear"
why = "The site."
[[part]]
name = "live"
why = "Live scores."
[[part]]
name = "d1:bear"
why = "Keeps the odds."
[[outside]]
id = "scores"
label = "Scores"
vendor = "Scores Inc"
"#;

/// The findings with these files beside [`DEPLOYS`], as `rule message`.
fn found(files: &[(&str, &str)]) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    for (rel, text) in DEPLOYS.iter().chain(files) {
        let path = dir.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let (findings, _) = check(dir.path()).unwrap();
    findings
        .iter()
        .map(|f| format!("{} {}", f.rule, f.message))
        .collect()
}

/// The findings when bear's file is [`WHYS`] and `more`.
fn with(more: &str, files: &[(&str, &str)]) -> Vec<String> {
    let file = format!("{WHYS}{more}");
    let mut all = files.to_vec();
    all.push(("bear/docs/system.toml", &file));
    found(&all)
}

/// Asserts exactly one finding, of `rule`, that says `part`.
#[track_caller]
fn one(findings: &[String], rule: &str, part: &str) {
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert!(
        findings[0].starts_with(rule) && findings[0].contains(part),
        "{findings:?}"
    );
}

const NONE: [String; 0] = [];

fn call(from: &str, to: &str, more: &str) -> String {
    format!("[[call]]\nfrom = \"{from}\"\nto = \"{to}\"\n{more}\n")
}

#[test]
fn a_project_with_no_file_passes() {
    assert_eq!(found(&[]), NONE);
    // Even one whose binding breaks SYS-003.
    let bound = "name = \"api\"\n[[services]]\nbinding = \"P\"\nservice = \"pane\"\n";
    assert_eq!(found(&[("bear/api/wrangler.toml", bound)]), NONE);
}

#[test]
fn sys_001_names_are_parts_or_outside() {
    assert_eq!(with(&call("live", "scores", ""), &[]), NONE);
    assert_eq!(with(&call("bear", "live", ""), &[]), NONE);
    one(
        &with(&call("live", "nope", ""), &[]),
        "SYS-001",
        "`nope`: no deploy file declares it",
    );
    one(
        &with("[[part]]\nname = \"gone\"\nwhy = \"x\"\n", &[]),
        "SYS-001",
        "part `gone`",
    );
}

#[test]
fn sys_001_a_new_part_is_only_for_new_calls() {
    let todo = [("bear/issues/x.md", "")];
    let marks = "target = \"new\"\ntodo = \"bear/issues/x.md\"\n";
    let part = format!("[[part]]\nname = \"push\"\n{marks}");
    let planned = format!("{part}{}", call("live", "push", marks));
    assert_eq!(with(&planned, &todo), NONE);
    let today = format!("{part}{}", call("live", "push", ""));
    one(&with(&today, &todo), "SYS-001", "`push`");
}

#[test]
fn sys_001_each_thing_is_described_once() {
    let twice = "[[part]]\nname = \"pages:bear\"\nwhy = \"Again.\"\n";
    one(&with(twice, &[]), "SYS-001", "already has a [[part]]");
    let scores = "[[outside]]\nid = \"scores\"\nlabel = \"S\"\n";
    one(&with(scores, &[]), "SYS-001", "two [[outside]] entries");
    let ours = "[[outside]]\nid = \"pane\"\nlabel = \"P\"\n";
    one(&with(ours, &[]), "SYS-001", "is a part we deploy");
}

#[test]
fn sys_001_a_file_reads_and_is_the_projects_own() {
    one(
        &with("[[calls]]\n", &[]),
        "SYS-001",
        "unknown field `calls`",
    );
    let nested = [("bear/live/docs/system.toml", "")];
    one(&found(&nested), "SYS-001", "only bear/docs/system.toml");
}

#[test]
fn sys_002_every_deployed_part_says_why() {
    assert_eq!(with("", &[]), NONE);
    let blank = WHYS.replace("Keeps the odds.", " ");
    one(
        &found(&[("bear/docs/system.toml", &blank)]),
        "SYS-002",
        "`d1:bear`",
    );
    let left_out = "[[part]]\nname = \"bear\"\nwhy = \"The site.\"\n";
    let findings = found(&[("bear/docs/system.toml", left_out)]);
    assert_eq!(findings.len(), 2, "{findings:?}");
    assert!(findings.iter().all(|f| f.starts_with("SYS-002")));
}

#[test]
fn sys_002_a_shared_part_says_why_once() {
    let bucket =
        |name: &str| format!("name = \"{name}\"\n[[r2_buckets]]\nbucket_name = \"files\"\n");
    let (a, b) = (bucket("a"), bucket("b"));
    let why = |name: &str| format!("[[part]]\nname = \"{name}\"\nwhy = \"x\"\n");
    let a_file = format!("{}{}", why("a"), why("files"));
    let mut files = vec![
        ("a/wrangler.toml", a.as_str()),
        ("b/wrangler.toml", b.as_str()),
        ("a/docs/system.toml", a_file.as_str()),
    ];
    let b_file = why("b");
    files.push(("b/docs/system.toml", &b_file));
    assert_eq!(found(&files), NONE);
}

#[test]
fn sys_003_nothing_calls_into_the_dev_plane() {
    assert_eq!(with(&call("live", "account", ""), &[]), NONE);
    assert_eq!(with(&call("pane", "live", ""), &[]), NONE, "dev may call");
    let bad = with(&call("live", "pane", ""), &[]);
    one(&bad, "SYS-003", "from `live` to `pane` goes into the dev");
    let leaving = "target = \"leaving\"\ntodo = \"bear/issues/x.md\"";
    let todo = [("bear/issues/x.md", "")];
    let bad = with(&call("live", "pane", leaving), &todo);
    one(&bad, "SYS-003", "`pane`");
}

#[test]
fn sys_003_covers_service_bindings() {
    let api = |service: &str| {
        format!("name = \"api\"\n[[services]]\nbinding = \"B\"\nservice = \"{service}\"\n")
    };
    let why = "[[part]]\nname = \"api\"\nwhy = \"x\"\n";
    let run = |service: &str| with(why, &[("bear/api/wrangler.toml", &api(service))]);
    assert_eq!(run("account"), NONE);
    one(&run("pane"), "SYS-003", "in bear/api/wrangler.toml");
}

#[test]
fn sys_003_skips_what_only_infra_declares() {
    let tf = r#"{"resource": {"cloudflare_r2_bucket": {"files": {"name": "files"}}}}"#;
    let infra = [("infra/out/cloudflare/main.tf.json", tf)];
    assert_eq!(with(&call("live", "files", ""), &infra), NONE);
}

#[test]
fn sys_004_a_target_has_its_todo() {
    let marked = |more: &str| call("live", "scores", &format!("target = \"changing\"\n{more}"));
    let linked = marked("todo = \"bear/issues/x.md\"");
    assert_eq!(with(&linked, &[("bear/issues/x.md", "")]), NONE);
    one(&with(&marked(""), &[]), "SYS-004", "no `todo`");
    one(&with(&linked, &[]), "SYS-004", "if the work landed");
    let not_one = marked("todo = \"bear/docs/project.toml\"");
    one(&with(&not_one, &[]), "SYS-004", "bear/docs/project.toml");
    let part = "[[part]]\nname = \"push\"\ntarget = \"new\"\n";
    one(&with(part, &[]), "SYS-004", "part `push`");
}

#[test]
fn sys_005_decisions_and_surfaces_exist() {
    let file = WHYS.replace(
        "why = \"Live scores.\"",
        "why = \"x\"\ndecisions = [\"bear/docs/decisions/1.md\"]\nsurface = \"live\"",
    );
    let system = ("bear/docs/system.toml", file.as_str());
    let decision = ("bear/docs/decisions/1.md", "");
    let model = ("bear/docs/threat.toml", "[[surface]]\nname = \"live\"\n");
    let own = ("bear/docs/risks/surfaces/live.toml", "name = \"live\"\n");
    assert_eq!(found(&[system, decision, model]), NONE);
    assert_eq!(found(&[system, decision, own]), NONE);
    one(&found(&[system, model]), "SYS-005", "no decision at");
    one(&found(&[system, decision]), "SYS-005", "no surface `live`");
}
