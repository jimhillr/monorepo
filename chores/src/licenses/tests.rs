use super::assets::matches;
use super::policy::{Owes, Policy};
use super::sources::{cargo_from_json, npm};
use super::spdx::parse;
use super::{changed_lockfiles, judge};

fn policy() -> Policy {
    Policy::parse(
        r#"
asset_extensions = ["woff2", "ttf"]
skip_dirs = ["athenaeum", "fixtures"]
[allowed]
"0BSD" = "nothing"
MIT = "notice"
"Apache-2.0" = "notice-file"
"Apache-2.0 WITH LLVM-exception" = "notice-file"
"MPL-2.0" = "source"
"OFL-1.1" = "notice"
"#,
    )
    .unwrap()
}

#[test]
fn or_takes_the_cheapest_allowed_branch() {
    let p = policy();
    assert_eq!(judge(&p, "MIT OR Apache-2.0", false), Ok(Owes::Notice));
    assert_eq!(judge(&p, "MIT/Apache-2.0", false), Ok(Owes::Notice));
    assert_eq!(
        judge(&p, "Apache-2.0 OR GPL-2.0-only", false),
        Ok(Owes::NoticeFile)
    );
    assert_eq!(
        judge(&p, "0BSD OR MIT OR Apache-2.0", false),
        Ok(Owes::Nothing)
    );
}

#[test]
fn and_owes_everything() {
    let p = policy();
    assert_eq!(
        judge(&p, "(MIT OR Apache-2.0) AND MPL-2.0", false),
        Ok(Owes::Source)
    );
    assert!(judge(&p, "MIT AND GPL-3.0-only", false).is_err());
}

#[test]
fn with_falls_back_to_the_plain_license() {
    let p = policy();
    assert_eq!(
        judge(&p, "Apache-2.0 WITH LLVM-exception", false),
        Ok(Owes::NoticeFile)
    );
    assert_eq!(
        judge(&p, "MIT WITH Some-exception", false),
        Ok(Owes::Notice)
    );
    assert!(judge(&p, "GPL-2.0-only WITH Classpath-exception-2.0", false).is_err());
}

#[test]
fn denied_and_unreadable_licenses_fail() {
    let p = policy();
    assert_eq!(judge(&p, "BUSL-1.1", false).unwrap_err().0, "LIC-001");
    assert_eq!(judge(&p, "BUSL-1.1", true), Ok(Owes::Notice));
    assert_eq!(
        judge(&p, "SEE LICENSE IN LICENSE", false).unwrap_err().0,
        "LIC-002"
    );
    assert_eq!(judge(&p, "UNLICENSED", false).unwrap_err().0, "LIC-002");
    assert!(parse("(MIT").is_none());
    assert!(parse("").is_none());
}

#[test]
fn asset_patterns_match_within_a_segment() {
    assert!(matches(
        "fonts/atkinson-*.woff2",
        "fonts/atkinson-latin-400.woff2"
    ));
    assert!(!matches("fonts/*.woff2", "fonts/sub/a.woff2"));
    assert!(matches("a.ttf", "a.ttf"));
    assert!(!matches("a.ttf", "b.ttf"));
}

#[test]
fn npm_lockfiles_name_licenses_and_dev() {
    let pkgs = npm(r#"{"lockfileVersion":3,"packages":{
        "":{"name":"app"},
        "node_modules/a":{"version":"1.0.0","license":"MIT"},
        "node_modules/a/node_modules/@s/b":{"version":"2.0.0","license":{"type":"ISC"},"dev":true},
        "packages/local":{"link":true}}}"#)
    .unwrap();
    assert_eq!(pkgs.len(), 2);
    assert_eq!((pkgs[0].name.as_str(), pkgs[0].shipped), ("a", true));
    assert_eq!(pkgs[1].name, "@s/b");
    assert_eq!(pkgs[1].license.as_deref(), Some("ISC"));
    assert!(!pkgs[1].shipped);
}

#[test]
fn cargo_ships_only_normal_dependencies_and_skips_our_crates() {
    let json = r#"{
      "workspace_members": ["me"],
      "packages": [
        {"id":"me","name":"me","version":"0.1.0","license":null,"source":null},
        {"id":"lib","name":"lib","version":"1.0.0","license":"MIT","source":"registry+x"},
        {"id":"deep","name":"deep","version":"1.0.0","license":"MIT","source":"registry+x"},
        {"id":"test","name":"test","version":"1.0.0","license":"MIT","source":"registry+x"}
      ],
      "resolve": {"nodes": [
        {"id":"me","deps":[{"pkg":"lib","dep_kinds":[{"kind":null}]},{"pkg":"test","dep_kinds":[{"kind":"dev"}]}]},
        {"id":"lib","deps":[{"pkg":"deep","dep_kinds":[{"kind":null}]}]},
        {"id":"deep","deps":[]},
        {"id":"test","deps":[]}
      ]}}"#;
    let pkgs = cargo_from_json(json).unwrap();
    let shipped: Vec<(&str, bool)> = pkgs.iter().map(|p| (p.name.as_str(), p.shipped)).collect();
    assert_eq!(shipped, [("lib", true), ("deep", true), ("test", false)]);
}

#[test]
fn base_picks_changed_projects_or_all_when_the_policy_changes() {
    let locks = vec!["a/Cargo.lock".to_string(), "b/x/Cargo.lock".to_string()];
    let pick = |changed: &[&str]| {
        changed_lockfiles(
            &locks,
            &changed.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
        )
    };
    assert_eq!(pick(&["b/x/Cargo.toml"]), ["b/x/Cargo.lock"]);
    assert_eq!(pick(&["a/README.md"]), Vec::<String>::new());
    assert_eq!(pick(&["standards/licenses.toml"]).len(), 2);
}
