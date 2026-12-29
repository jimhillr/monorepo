use license_rules::Repo;

use super::changed_lockfiles;
use super::sources::cargo_from_json;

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

/// `a` uses `shared` by path; nothing else does.
struct Manifests;

impl Repo for Manifests {
    fn tracked(&self) -> &[String] {
        &[]
    }

    fn read(&self, path: &str) -> anyhow::Result<Option<String>> {
        let deps = match path {
            "a/Cargo.toml" => "[dependencies]\nshared = { path = \"../shared\" }",
            "b/x/Cargo.toml" | "shared/Cargo.toml" => "",
            _ => return Ok(None),
        };
        Ok(Some(format!("[package]\nname = \"it\"\n{deps}\n")))
    }

    fn has(&self, _: &str) -> bool {
        false
    }
}

#[test]
fn base_picks_changed_projects_or_all_when_the_policy_changes() {
    let locks = vec!["a/Cargo.lock".to_string(), "b/x/Cargo.lock".to_string()];
    let pick = |changed: &[&str]| {
        changed_lockfiles(
            &Manifests,
            &locks,
            &changed.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(),
        )
    };
    assert_eq!(pick(&["b/x/Cargo.toml"]), ["b/x/Cargo.lock"]);
    assert_eq!(pick(&["shared/Cargo.toml"]), ["a/Cargo.lock"]);
    assert_eq!(pick(&["shared/src/lib.rs"]), Vec::<String>::new());
    assert_eq!(pick(&["a/README.md"]), Vec::<String>::new());
    assert_eq!(pick(&["standards/licenses.toml"]).len(), 2);
    assert_eq!(pick(&["chores/license_rules/src/audit.rs"]).len(), 2);
}

#[test]
fn a_crate_only_a_fuzzer_builds_is_built_by_nobody() {
    let by = |target: &str, source: &str| {
        let json = format!(
            r#"{{"workspace_members": ["me"],
              "packages": [
                {{"id":"me","name":"me","version":"0.1.0","license":null,"source":{source}}},
                {{"id":"fuzz","name":"fuzz","version":"1.0.0","license":"NCSA","source":"registry+x"}}
              ],
              "resolve": {{"nodes": [
                {{"id":"me","deps":[{{"pkg":"fuzz","dep_kinds":[{{"kind":null,"target":{target}}}]}}]}},
                {{"id":"fuzz","deps":[]}}
              ]}}}}"#
        );
        let pkgs = cargo_from_json(&json).unwrap();
        let fuzz = pkgs.into_iter().find(|p| p.name == "fuzz").unwrap();
        (fuzz.shipped, fuzz.built_by)
    };
    let fuzzing = r#""cfg(fuzzing)""#;
    assert_eq!(by(fuzzing, r#""registry+x""#), (false, vec![]));
    assert_eq!(
        by("null", r#""registry+x""#),
        (true, vec!["me".to_string()])
    );
    // One of our own crates that asks for it always counts.
    assert_eq!(by(fuzzing, "null"), (false, vec!["me".to_string()]));
}
