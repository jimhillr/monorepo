//! Whether a package can end up in something we build (LIC-007).
//!
//! A lockfile also names crates nobody builds: one that a crate asks for only
//! while it is being fuzzed, under `cfg(fuzzing)`, or only for its own tests.
//! `cargo` never compiles those into a program that uses the crate, so their
//! licenses ask nothing of what we ship. This reads that from the manifests,
//! and takes every case it isn't sure of as built.

use std::collections::BTreeSet;

use anyhow::Result;
use toml::{Table, Value};

use crate::Repo;

/// The target that only a fuzzer turns on (`cargo fuzz`, with `--cfg
/// fuzzing`).
pub const FUZZING: &str = "cfg(fuzzing)";

/// The crates a published manifest asks for only while fuzzing or for its own
/// tests, by package name.
#[must_use]
pub fn left_out(manifest: &Table) -> BTreeSet<String> {
    let mut built = BTreeSet::new();
    let mut unbuilt = BTreeSet::new();
    let targets = manifest
        .get("target")
        .and_then(Value::as_table)
        .into_iter()
        .flatten()
        .filter_map(|(on, table)| Some((on.trim() == FUZZING, table.as_table()?)));
    for (fuzzing, table) in std::iter::once((false, manifest)).chain(targets) {
        for (kind, dev) in [
            ("dependencies", false),
            ("build-dependencies", false),
            ("build_dependencies", false),
            ("dev-dependencies", true),
            ("dev_dependencies", true),
        ] {
            for (key, spec) in table
                .get(kind)
                .and_then(Value::as_table)
                .into_iter()
                .flatten()
            {
                let name = spec.get("package").and_then(Value::as_str).unwrap_or(key);
                let names = if fuzzing || dev {
                    &mut unbuilt
                } else {
                    &mut built
                };
                names.insert(name.to_string());
            }
        }
    }
    unbuilt.difference(&built).cloned().collect()
}

/// The tracked files that turn `cfg(fuzzing)` on for a build, which would
/// build in what [`left_out`] leaves out.
///
/// # Errors
///
/// When a file can't be read.
pub fn turned_on(repo: &dyn Repo) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for path in repo.tracked().iter().filter(|p| sets_flags(p)) {
        let text = repo.read(path)?.unwrap_or_default();
        // The flag and its value may be two items of a list, or two lines.
        let words: Vec<&str> = text
            .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
            .filter(|w| !w.is_empty())
            .collect();
        if words.windows(2).any(|w| w == ["--cfg", "fuzzing"]) {
            out.push(path.clone());
        }
    }
    Ok(out)
}

/// The kinds of file that can hold compiler flags for a build.
fn sets_flags(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let ends = |with: &str| name.ends_with(with);
    ends(".toml")
        || ends(".yml")
        || ends(".yaml")
        || ends(".sh")
        || name.contains("Dockerfile")
        || path.contains(".cargo/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Files;

    fn out(manifest: &str) -> Vec<String> {
        left_out(&toml::from_str(manifest).unwrap())
            .into_iter()
            .collect()
    }

    #[test]
    fn only_fuzzing_and_test_dependencies_are_left_out() {
        // As rav1e 0.8.1 has it.
        let fuzz = "[target.\"cfg(fuzzing)\".dependencies.libfuzzer-sys]\nversion = \"0.4\"\n";
        assert_eq!(out(fuzz), ["libfuzzer-sys"]);
        assert_eq!(out("[dev-dependencies]\na = \"1\"\n"), ["a"]);
        assert_eq!(
            out("[target.'cfg(fuzzing)'.dependencies]\nx = { package = \"a\", version = \"1\" }\n"),
            ["a"]
        );
        for built in [
            "[dependencies]\na = \"1\"\n",
            "[build-dependencies]\na = \"1\"\n",
            "[target.'cfg(unix)'.dependencies]\na = \"1\"\n",
            "[target.'cfg(any(fuzzing, unix))'.dependencies]\na = \"1\"\n",
        ] {
            assert!(out(built).is_empty(), "{built}");
        }
    }

    #[test]
    fn a_dependency_asked_for_both_ways_is_built() {
        let both = "[target.'cfg(fuzzing)'.dependencies]\na = \"1\"\n[dependencies]\na = { version = \"1\", optional = true }\n";
        assert!(out(both).is_empty());
    }

    #[test]
    fn a_build_that_turns_fuzzing_on_is_named() {
        let repo = Files::new(&[
            (
                "a/.cargo/config.toml",
                "rustflags = [\"--cfg\", \"fuzzing\"]",
            ),
            ("a/build.sh", "RUSTFLAGS='--cfg=fuzzing' cargo build"),
            (
                "a/mise.toml",
                "run = \"cargo fuzz run x\" # not --cfg engine",
            ),
            ("a/docs/notes.md", "--cfg fuzzing"),
        ]);
        assert_eq!(
            turned_on(&repo).unwrap(),
            ["a/.cargo/config.toml", "a/build.sh"]
        );
    }
}
