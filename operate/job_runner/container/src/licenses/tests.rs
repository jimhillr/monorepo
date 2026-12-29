//! The audit over a repository made here, with licenses handed in, and the
//! reading of an archive as crates.io serves it.

use std::io::Write;

use super::*;
use crate::zizmor::tests::{clean, commit};

const POLICY: &str = "asset_extensions = [\"ttf\"]\n[allowed]\nMIT = \"notice\"\n";
const MANIFEST: &str =
    "[package]\nname = \"app\"\nversion = \"0.1.0\"\n[dependencies]\none = \"1\"\n";
const LOCK: &str = "[[package]]\nname = \"app\"\nversion = \"0.1.0\"\ndependencies = [\"one\"]\n\
    [[package]]\nname = \"one\"\nversion = \"1.2.0\"\n\
    source = \"registry+https://github.com/rust-lang/crates.io-index\"\n";

struct Says(Result<Option<&'static str>, &'static str>);

impl Licenses for Says {
    fn license(&self, _: &Crate) -> Result<Published> {
        self.0
            .map(|l| Published {
                license: l.map(str::to_string),
                ..Published::default()
            })
            .map_err(|e| anyhow!(e))
    }
}

fn files(manifest: &str) -> [(&str, &str); 3] {
    [
        ("standards/licenses.toml", POLICY),
        ("app/Cargo.toml", manifest),
        ("app/Cargo.lock", LOCK),
    ]
}

fn check(name: &str, manifest: &str, says: &Says) -> Result<Said> {
    let (dir, repo, id) = commit(name, &files(manifest));
    let audit = audit(&Commit::open(&repo, id)?, says);
    let _ = clean(&dir);
    audit.map(|a| said(&a))
}

#[test]
fn an_allowed_license_passes_and_another_is_named() {
    let ok = check("lic-ok", MANIFEST, &Says(Ok(Some("MIT")))).unwrap();
    assert_eq!((ok.exit_code, ok.found.len()), (0, 0));
    assert!(ok.log.contains("1 packages and assets checked, 0 errors"));

    let bad = check("lic-bad", MANIFEST, &Says(Ok(Some("GPL-3.0-only")))).unwrap();
    assert_eq!(bad.exit_code, FOUND);
    assert_eq!(bad.found, ["LIC-001 app/Cargo.lock: one@1.2.0"]);
    assert!(bad.log.contains("`GPL-3.0-only` isn't allowed"));

    let none = check("lic-none", MANIFEST, &Says(Ok(None))).unwrap();
    assert_eq!(none.found, ["LIC-002 app/Cargo.lock: one@1.2.0"]);
}

#[test]
fn a_lockfile_behind_its_manifest_is_found() {
    let newer = MANIFEST.replace("one = \"1\"", "one = \"1\"\ntwo = \"2\"");
    let old = check("lic-old", &newer, &Says(Ok(Some("MIT")))).unwrap();
    assert_eq!(old.found, ["LIC-006 app/Cargo.lock"]);
    assert!(
        old.log
            .contains("app needs two, which it lacks; run `cargo update"),
        "{}",
        old.log
    );
}

#[test]
fn a_license_nobody_could_read_is_not_a_pass() {
    let e = check("lic-down", MANIFEST, &Says(Err("HTTP 503")))
        .err()
        .unwrap();
    assert_eq!(
        e.to_string(),
        "couldn't read the license of 1 crate(s): one 1.2.0: HTTP 503"
    );
}

/// An archive as `cargo package` makes one, `Cargo.lock` first.
fn archive(lock: &[u8]) -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());
    for (name, data) in [
        ("one-1.2.0/Cargo.lock", lock),
        (
            "one-1.2.0/Cargo.toml",
            b"[package]\nlicense = \"MIT OR Apache-2.0\"\n",
        ),
        ("one-1.2.0/src/lib.rs", b"//! x\n"),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_cksum();
        tar.append_data(&mut header, name, data).unwrap();
    }
    let mut zip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::none());
    zip.write_all(&tar.into_inner().unwrap()).unwrap();
    zip.finish().unwrap()
}

#[test]
fn a_license_is_read_from_the_start_of_an_archive() {
    let one = ("one".to_string(), "1.2.0".to_string());
    let short = archive(b"x");
    let text = manifest(&short[..short.len() / 2 + 512], &one).unwrap();
    assert_eq!(
        declared(&text).unwrap().license.as_deref(),
        Some("MIT OR Apache-2.0")
    );
    // A long file ahead of it: the first bytes don't reach the manifest.
    let long = archive(&vec![b'x'; 100_000]);
    assert!(manifest(&long[..50_000], &one).is_none());
    assert!(manifest(&long, &one).is_some());
    let other = ("two".to_string(), "1.2.0".to_string());
    assert!(manifest(&long, &other).is_none());
    assert!(manifest(b"<html>", &one).is_none());
}

#[test]
fn a_manifest_without_a_license_says_none() {
    assert_eq!(
        declared("[package]\nlicense-file = \"L\"\n")
            .unwrap()
            .license,
        None
    );
    assert_eq!(
        declared("[project]\nlicense = \"MIT\"\n")
            .unwrap()
            .license
            .as_deref(),
        Some("MIT")
    );
    assert!(declared("not toml").is_err());
}

/// A crate that asks for `fuzzer` the way `of` says, and `fuzzer` itself.
struct Fuzzed(&'static str);

impl Licenses for Fuzzed {
    fn license(&self, of: &Crate) -> Result<Published> {
        declared(match of.0.as_str() {
            "one" => self.0,
            _ => "[package]\nlicense = \"MIT AND NCSA\"\n",
        })
    }
}

#[test]
fn a_crate_approved_for_a_lockfile_is_named_once_something_builds_it() {
    let lock = LOCK.replace(
        "version = \"1.2.0\"\n",
        "version = \"1.2.0\"\ndependencies = [\"fuzzer\"]\n",
    ) + "[[package]]\nname = \"fuzzer\"\nversion = \"0.4.0\"\n\
        source = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
    let files = [
        ("standards/licenses.toml", POLICY),
        ("app/Cargo.toml", MANIFEST),
        ("app/Cargo.lock", lock.as_str()),
        (
            "app/docs/licenses.toml",
            "[[exception]]\npackage = \"fuzzer\"\nlicense = \"MIT AND NCSA\"\nreason = \"x\"\n\
             approved = \"Jim, 2026-12-29\"\nnever_built = true\n",
        ),
    ];
    let found = |name: &str, one: &'static str| {
        let (dir, repo, id) = commit(name, &files);
        let audit = audit(&Commit::open(&repo, id).unwrap(), &Fuzzed(one)).unwrap();
        let _ = clean(&dir);
        said(&audit).found
    };
    let fuzzing = "[package]\nlicense = \"MIT\"\n[target.\"cfg(fuzzing)\".dependencies.fuzzer]\nversion = \"0.4\"\n";
    assert_eq!(found("lic-fuzz", fuzzing), Vec::<String>::new());
    let always = "[package]\nlicense = \"MIT\"\n[dependencies.fuzzer]\nversion = \"0.4\"\n";
    assert_eq!(
        found("lic-built", always),
        ["LIC-007 app/Cargo.lock: fuzzer@0.4.0"]
    );
}
