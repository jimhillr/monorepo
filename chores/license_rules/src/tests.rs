use std::collections::BTreeMap;

use crate::assets::matches;
use crate::audit::judge;
use crate::npm;
use crate::policy::{Owes, Policy};
use crate::spdx::parse;
use crate::{Lockfiles, Package, Repo, audit};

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
    let pkgs = npm::packages(
        r#"{"lockfileVersion":3,"packages":{
        "":{"name":"app"},
        "node_modules/a":{"version":"1.0.0","license":"MIT"},
        "node_modules/a/node_modules/@s/b":{"version":"2.0.0","license":{"type":"ISC"},"dev":true},
        "packages/local":{"link":true}}}"#,
    )
    .unwrap();
    assert_eq!(pkgs.len(), 2);
    assert_eq!((pkgs[0].name.as_str(), pkgs[0].shipped), ("a", true));
    assert_eq!(pkgs[1].name, "@s/b");
    assert_eq!(pkgs[1].license.as_deref(), Some("ISC"));
    assert!(!pkgs[1].shipped);
}

/// A repo in memory: paths and their text.
pub(crate) struct Files {
    text: BTreeMap<String, String>,
    tracked: Vec<String>,
}

impl Files {
    pub(crate) fn new(files: &[(&str, &str)]) -> Self {
        let text: BTreeMap<String, String> = files
            .iter()
            .map(|(p, t)| ((*p).to_string(), (*t).to_string()))
            .collect();
        let tracked = text.keys().cloned().collect();
        Self { text, tracked }
    }
}

impl Repo for Files {
    fn tracked(&self) -> &[String] {
        &self.tracked
    }

    fn read(&self, path: &str) -> anyhow::Result<Option<String>> {
        Ok(self.text.get(path).cloned())
    }

    fn has(&self, path: &str) -> bool {
        self.text.contains_key(path)
    }
}

/// The whole audit, with the lockfile's crates handed in.
#[test]
fn an_audit_finds_what_the_caller_reads_and_what_it_cant() {
    let repo = Files::new(&[
        (
            "standards/licenses.toml",
            "asset_extensions = [\"ttf\"]\n[allowed]\nMIT = \"notice\"\n",
        ),
        ("a/Cargo.lock", ""),
        ("b/Cargo.lock", ""),
        ("b/font.ttf", ""),
        (
            "a/docs/licenses.toml",
            "[[exception]]\npackage = \"gone\"\nlicense = \"MIT\"\nreason = \"x\"\n",
        ),
    ]);
    let crates = |license: &str| {
        vec![Package {
            ecosystem: "cargo",
            name: "one".into(),
            version: "1.0.0".into(),
            license: Some(license.into()),
            shipped: true,
            built_by: vec!["a".into()],
        }]
    };
    let locks = Lockfiles::every(repo.tracked());
    let found = audit(&repo, &locks, &mut |lock| match lock {
        "a/Cargo.lock" => Ok(crates("GPL-3.0-only")),
        _ => anyhow::bail!("out of date"),
    })
    .unwrap();
    let said: Vec<(&str, &str)> = found
        .findings
        .iter()
        .map(|f| (f.code, f.what.as_str()))
        .collect();
    assert_eq!(
        said,
        [
            ("LIC-001", "a/Cargo.lock: one@1.0.0"),
            ("LIC-006", "b/Cargo.lock"),
            ("LIC-003", "b/font.ttf"),
            ("LIC-005", "gone"),
        ]
    );
    assert_eq!(found.errors(), 3);
    assert!(audit(&Files::new(&[]), &locks, &mut |_| Ok(crates("MIT"))).is_err());
}

/// What LIC-007 says of one crate with a license only Jim approved.
fn approved(exception: &str, built_by: &[&str], flags: &str) -> Vec<String> {
    let exception = format!(
        "[[exception]]\npackage = \"one\"\nlicense = \"MIT AND NCSA\"\nreason = \"x\"\n{exception}"
    );
    let repo = Files::new(&[
        (
            "standards/licenses.toml",
            "asset_extensions = []\n[allowed]\nMIT = \"notice\"\n",
        ),
        ("a/Cargo.lock", ""),
        ("a/docs/licenses.toml", &exception),
        ("b/.cargo/config.toml", flags),
    ]);
    let found = audit(&repo, &Lockfiles::every(repo.tracked()), &mut |_| {
        Ok(vec![Package {
            ecosystem: "cargo",
            name: "one".into(),
            version: "1.0.0".into(),
            license: Some("MIT AND NCSA".into()),
            shipped: true,
            built_by: built_by.iter().map(ToString::to_string).collect(),
        }])
    })
    .unwrap();
    assert!(found.entries.iter().all(|e| !e.shipped));
    found
        .findings
        .iter()
        .map(|f| format!("{} {}", f.code, f.what))
        .collect()
}

#[test]
fn an_approved_license_holds_only_while_nothing_builds_the_package() {
    let ok = "approved = \"Jim, 2026-12-29\"\nnever_built = true\n";
    let one = "LIC-007 a/Cargo.lock: one@1.0.0";
    assert_eq!(approved(ok, &[], ""), Vec::<String>::new());
    assert_eq!(approved(ok, &["app"], ""), [one]);
    assert_eq!(
        approved(ok, &[], "rustflags = [\"--cfg\", \"fuzzing\"]"),
        ["LIC-007 b/.cargo/config.toml"]
    );
    // An approval has to say so, and saying so approves nothing.
    assert_eq!(approved("approved = \"Jim, 2026-12-29\"\n", &[], ""), [one]);
    assert_eq!(
        approved("never_built = true\n", &[], ""),
        ["LIC-001 a/Cargo.lock: one@1.0.0"]
    );
}
