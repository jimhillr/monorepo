//! The zizmor step (SEC-005): writes the commit's GitHub Actions workflows
//! and `.github/zizmor.yml` out of the bare checkout and runs zizmor over
//! them, with the flags of `standards/scripts/workflows-check.sh --all`:
//! offline, our config, medium and high findings.
//!
//! The one program is the static binary the image carries, run with a fixed
//! argument list and an empty environment, never through a shell. Nothing
//! in a workflow is run: zizmor only reads the files.

use std::path::{Path, PathBuf};

use gix::ObjectId;
use gix::bstr::ByteSlice;

/// Where the image keeps zizmor (`Dockerfile`).
pub const PROGRAM: &str = "/zizmor";

const WORKFLOWS: &str = ".github/workflows";
const CONFIG: &str = ".github/zizmor.yml";

/// Audits every workflow in the commit `id`, with its files written under
/// `dir`. Answers zizmor's exit code and what it printed.
///
/// # Errors
///
/// When the commit has no workflows or no config, a file can't be written,
/// or `program` can't be run or is killed. None of these is an audit that
/// passed.
#[expect(
    clippy::disallowed_types,
    reason = "runs the image's own zizmor binary, fixed arguments, over the run's folder"
)]
pub fn run(
    repo: &gix::Repository,
    id: ObjectId,
    dir: &Path,
    program: &Path,
) -> Result<(i32, String), String> {
    let config = write_out(repo, id, dir)?;
    let out = std::process::Command::new(program)
        .args(["--offline", "--no-progress", "--min-severity", "medium"])
        .args(["--format", "plain", "--config", CONFIG])
        .args(&config)
        .env_clear()
        .current_dir(dir)
        .output()
        .map_err(|e| format!("starting {}: {e}", program.display()))?;
    let code = out.status.code().ok_or("it was killed")?;
    let mut log = format!("zizmor on {} workflow(s) (SEC-005)\n", config.len());
    log.push_str(&String::from_utf8_lossy(&out.stdout));
    log.push_str(&String::from_utf8_lossy(&out.stderr));
    Ok((code, log))
}

/// Writes the config and every workflow under `dir`, and answers the
/// workflows' paths from there.
#[expect(
    clippy::disallowed_methods,
    reason = "writes the workflows into the run's own folder under /tmp/runs"
)]
fn write_out(repo: &gix::Repository, id: ObjectId, dir: &Path) -> Result<Vec<PathBuf>, String> {
    let tree = repo
        .find_commit(id)
        .map_err(|e| format!("reading {id}: {e}"))?
        .tree()
        .map_err(|e| format!("reading {id}'s files: {e}"))?;
    let entry = |path: &str| {
        tree.lookup_entry_by_path(path)
            .map_err(|e| format!("reading {path}: {e}"))?
            .ok_or_else(|| format!("{id} has no {path}"))
    };
    let config = entry(CONFIG)?
        .object()
        .map_err(|e| format!("reading {CONFIG}: {e}"))?;
    std::fs::create_dir_all(dir.join(WORKFLOWS)).map_err(|e| format!("making a folder: {e}"))?;
    std::fs::write(dir.join(CONFIG), &config.data).map_err(|e| format!("writing: {e}"))?;

    let workflows = entry(WORKFLOWS)?
        .object()
        .map_err(|e| format!("reading {WORKFLOWS}: {e}"))?
        .try_into_tree()
        .map_err(|e| format!("reading {WORKFLOWS}: {e}"))?;
    let mut paths = Vec::new();
    for file in workflows.iter() {
        let file = file.map_err(|e| format!("reading {WORKFLOWS}: {e}"))?;
        let name = file
            .filename()
            .to_str()
            .map_err(|_| "a workflow's name isn't UTF-8")?;
        // Regular files only: a symlink is a blob too, and never followed.
        if !file.mode().is_blob() || !is_workflow(name) {
            continue;
        }
        let blob = file
            .object()
            .map_err(|e| format!("reading {WORKFLOWS}/{name}: {e}"))?;
        let path = Path::new(WORKFLOWS).join(name);
        std::fs::write(dir.join(&path), &blob.data).map_err(|e| format!("writing {name}: {e}"))?;
        paths.push(path);
    }
    if paths.is_empty() {
        return Err(format!("{id} has no workflows in {WORKFLOWS}"));
    }
    Ok(paths)
}

/// A plain file name ending in `.yml` or `.yaml`: git allows no `/` in a
/// tree entry, and this refuses one anyway.
fn is_workflow(name: &str) -> bool {
    !name.contains(['/', '\\'])
        && Path::new(name)
            .extension()
            .is_some_and(|x| x == "yml" || x == "yaml")
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A repository with one commit holding `files`, and that commit.
    pub(crate) fn commit(
        name: &str,
        files: &[(&str, &str)],
    ) -> (PathBuf, gix::Repository, ObjectId) {
        let dir = std::env::temp_dir().join(format!("job-runner-zz-{name}-{}", std::process::id()));
        let _ = clean(&dir);
        let repo = gix::init_bare(dir.join("repo")).unwrap();
        let empty = repo.empty_tree().id;
        let mut editor = repo.edit_tree(empty).unwrap();
        for (path, text) in files {
            let blob = repo.write_blob(text).unwrap();
            editor
                .upsert(*path, gix::object::tree::EntryKind::Blob, blob)
                .unwrap();
        }
        let tree = editor.write().unwrap();
        let who = gix::actor::SignatureRef {
            name: "Test".into(),
            email: "test@example.com".into(),
            time: "0 +0000",
        };
        let id = repo
            .commit_as(
                who,
                who,
                "refs/heads/run",
                "files",
                tree,
                Vec::<ObjectId>::new(),
            )
            .unwrap()
            .detach();
        (dir, repo, id)
    }

    #[expect(clippy::disallowed_methods, reason = "deletes the test's folder")]
    pub(crate) fn clean(dir: &Path) -> std::io::Result<()> {
        std::fs::remove_dir_all(dir)
    }

    /// A stand-in for zizmor that prints its arguments and exits as told.
    #[expect(
        clippy::disallowed_methods,
        reason = "writes a throwaway script under the temp folder"
    )]
    fn stand_in(dir: &Path, exit: i32) -> PathBuf {
        use std::os::unix::fs::PermissionsExt as _;
        let path = dir.join("zizmor");
        std::fs::write(&path, format!("#!/bin/sh\necho \"$@\"\nexit {exit}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    #[expect(clippy::disallowed_methods, reason = "reads the files the step wrote")]
    fn audits_the_workflows_and_nothing_else() {
        let (dir, repo, id) = commit(
            "all",
            &[
                (CONFIG, "rules: {}\n"),
                (".github/workflows/a.yml", "name: a\n"),
                (".github/workflows/b.yaml", "name: b\n"),
                (".github/workflows/README.md", "no\n"),
                ("src/c.yml", "no\n"),
            ],
        );
        let files = dir.join("files");
        let (code, log) = run(&repo, id, &files, &stand_in(&dir, 14)).unwrap();
        assert_eq!(code, 14);
        assert_eq!(
            log,
            "zizmor on 2 workflow(s) (SEC-005)\n--offline --no-progress --min-severity medium --format plain --config .github/zizmor.yml .github/workflows/a.yml .github/workflows/b.yaml\n"
        );
        let text = std::fs::read_to_string(files.join(".github/workflows/a.yml")).unwrap();
        assert_eq!(text, "name: a\n");
        assert!(!files.join("src").exists());
        clean(&dir).unwrap();
    }

    #[test]
    fn no_workflows_no_config_or_no_zizmor_is_never_a_pass() {
        let (dir, repo, id) = commit("bare", &[(".github/workflows/a.yml", "name: a\n")]);
        let why = run(&repo, id, &dir.join("files"), &stand_in(&dir, 0)).unwrap_err();
        assert!(why.ends_with("has no .github/zizmor.yml"), "{why}");
        clean(&dir).unwrap();

        let (dir, repo, id) = commit(
            "none",
            &[(CONFIG, "rules: {}\n"), (".github/workflows/x.md", "x\n")],
        );
        let why = run(&repo, id, &dir.join("files"), &stand_in(&dir, 0)).unwrap_err();
        assert!(why.contains("has no workflows"), "{why}");
        clean(&dir).unwrap();

        let (dir, repo, id) = commit(
            "gone",
            &[(CONFIG, "rules: {}\n"), (".github/workflows/a.yml", "a\n")],
        );
        let why = run(&repo, id, &dir.join("files"), &dir.join("absent")).unwrap_err();
        assert!(why.starts_with("starting "), "{why}");
        clean(&dir).unwrap();
    }

    /// The daily audit and the hooks and PR CI run the same zizmor.
    #[test]
    fn the_image_carries_the_version_the_hooks_run() {
        let script = include_str!("../../../../standards/scripts/workflows-check.sh");
        let version = script
            .lines()
            .find_map(|l| l.strip_prefix("ZIZMOR_VERSION="))
            .unwrap();
        let image = include_str!("../Dockerfile");
        assert!(
            image.contains(&format!(
                "/zizmor-{version}-py3-none-musllinux_1_2_x86_64.whl /zizmor.zip"
            )),
            "container/Dockerfile must install zizmor {version}"
        );
        assert!(image.contains(&format!("--from=zizmor /zizmor {PROGRAM}\n")));
    }
}
