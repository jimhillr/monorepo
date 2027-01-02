//! `chores screenshots publish`: put the screenshots where the PR
//! description can show them, without them ever reaching `main` (forge
//! decision 0013).
//!
//! It adds two commits to the current branch with git plumbing: one that
//! adds the PNG files under [`SHOTS_DIR`], and one that takes them back out, so
//! the branch's tree, the working tree and the squash commit the gate lands
//! are all unchanged. The description links the images at the first
//! commit, which the forge keeps with the PR (`refs/pull/<n>/head`,
//! `refs/merge-requests/<n>/head`) after the branch is deleted. Nothing
//! else hosts them, so no new vendor, bucket or branch.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

/// Where the PNG files sit in the screenshots commit.
pub const SHOTS_DIR: &str = ".pr-screenshots";

fn git(repo: &Path, args: &[&str], index: Option<&Path>, input: Option<&[u8]>) -> Result<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo).args(args);
    if let Some(i) = index {
        cmd.env("GIT_INDEX_FILE", i);
    }
    cmd.stdin(if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    })
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    let mut child = cmd.spawn().context("running git")?;
    if let (Some(bytes), Some(mut stdin)) = (input, child.stdin.take()) {
        stdin.write_all(bytes)?;
    }
    let out = child.wait_with_output()?;
    if !out.status.success() {
        bail!(
            "git {}: {}",
            args.first().copied().unwrap_or_default(),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The forge a remote URL points at, and the repo's `owner/name` there.
#[derive(Debug, PartialEq, Eq)]
pub struct Forge {
    pub gitlab: bool,
    pub host: String,
    pub repo: String,
}

/// Reads `https://host/owner/name(.git)`, `git@host:owner/name.git`, and
/// the cloud proxy's `http://proxy@127.0.0.1:port/git/owner/name`, which is
/// always GitHub. Secret management's relay is no forge: [`is_relay`].
pub fn forge(url: &str) -> Option<Forge> {
    let url = url.trim().trim_end_matches('/').trim_end_matches(".git");
    let rest = url
        .split_once("://")
        .map_or_else(|| url.split_once('@').map_or(url, |(_, r)| r), |(_, r)| r);
    let rest = rest
        .rsplit_once('@')
        .map_or(rest, |(_, r)| r)
        .replacen(':', "/", 1);
    let host = rest.split('/').next()?.to_string();
    let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() < 3 {
        return None;
    }
    let repo = parts[parts.len() - 2..].join("/");
    let gitlab = host.contains("gitlab");
    let host = if gitlab || host.contains("github") {
        host
    } else {
        "github.com".to_string()
    };
    Some(Forge { gitlab, host, repo })
}

/// Whether a remote is the relay (`/git/monorepo.git` to fetch,
/// `/git/push/<branch>.git` to push), which names no forge in its address.
pub fn is_relay(url: &str, relay: &str) -> bool {
    let relay = relay.trim_end_matches('/');
    url.trim()
        .strip_prefix(relay)
        .is_some_and(|path| path.starts_with("/git/"))
}

/// The repo on the forge the relay picked for a branch: GitHub, unless it
/// says GitLab.
pub fn behind_relay(picked: Option<&str>) -> Option<Forge> {
    let name = if picked == Some("gitlab") {
        "gitlab"
    } else {
        "github"
    };
    let (_, url) = crate::creds::REMOTES.iter().find(|(n, _)| *n == name)?;
    forge(url)
}

impl Forge {
    /// A link to `path` at `commit` that the forge renders as an image in a
    /// description, public or private.
    pub fn image_url(&self, commit: &str, path: &str) -> String {
        if self.gitlab {
            format!("https://{}/{}/-/raw/{commit}/{path}", self.host, self.repo)
        } else {
            format!(
                "https://{}/{}/blob/{commit}/{path}?raw=true",
                self.host, self.repo
            )
        }
    }
}

/// One screenshot file, from its `<page>--<viewport>--<state>.png` name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shot {
    pub page: String,
    pub viewport: String,
    pub state: String,
    pub file: String,
}

pub fn parse_name(file: &str) -> Option<Shot> {
    let stem = file.strip_suffix(".png")?;
    let mut parts = stem.split("--");
    let (page, viewport, state) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || !matches!(state, "before" | "after") {
        return None;
    }
    Some(Shot {
        page: page.into(),
        viewport: viewport.into(),
        state: state.into(),
        file: file.into(),
    })
}

/// The screenshots in `dir`, sorted by name.
pub fn shots_in(dir: &Path) -> Result<Vec<Shot>> {
    let mut out: Vec<Shot> = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter_map(|n| parse_name(&n))
        .collect();
    out.sort_by(|a, b| a.file.cmp(&b.file));
    Ok(out)
}

/// The `## Screenshots` section body: one row per page and viewport,
/// before beside after. `url` turns a file name into its link.
pub fn render(shots: &[Shot], url: impl Fn(&str) -> String) -> String {
    let mut rows: Vec<(String, String)> = shots
        .iter()
        .map(|s| (s.page.clone(), s.viewport.clone()))
        .collect();
    rows.dedup();
    let cell = |page: &str, viewport: &str, state: &str| {
        shots
            .iter()
            .find(|s| s.page == page && s.viewport == viewport && s.state == state)
            .map_or_else(
                || "(none)".to_string(),
                |s| format!("![{page} {viewport} {state}]({})", url(&s.file)),
            )
    };
    let mut s = String::from("| Page | Before | After |\n| --- | --- | --- |\n");
    for (page, viewport) in rows {
        let _ = writeln!(
            s,
            "| {page}, {viewport} | {} | {} |",
            cell(&page, &viewport, "before"),
            cell(&page, &viewport, "after")
        );
    }
    s
}

/// Add the screenshots commit and the commit that takes them back out on
/// top of `HEAD`; returns the screenshots commit. Moves the current branch
/// only if `HEAD` hasn't moved meanwhile, and touches no working file.
pub fn commit_shots(repo: &Path, dir: &Path, shots: &[Shot]) -> Result<String> {
    if shots.is_empty() {
        bail!(
            "no screenshots in {}; run `chores screenshots capture` first",
            dir.display()
        );
    }
    let head = git(repo, &["rev-parse", "HEAD"], None, None)?;
    let index: PathBuf =
        std::env::temp_dir().join(format!("jimhillr-screenshots-{}.index", std::process::id()));
    let ix = Some(index.as_path());
    let run = || -> Result<String> {
        git(repo, &["read-tree", &head], ix, None)?;
        for s in shots {
            let path = dir.join(&s.file);
            let blob = git(
                repo,
                &["hash-object", "-w", &path.to_string_lossy()],
                None,
                None,
            )?;
            let info = format!("100644,{blob},{SHOTS_DIR}/{}", s.file);
            git(
                repo,
                &["update-index", "--add", "--cacheinfo", &info],
                ix,
                None,
            )?;
        }
        git(repo, &["write-tree"], ix, None)
    };
    let tree = run();
    let _ = std::fs::remove_file(&index);
    let tree = tree?;
    let added = git(
        repo,
        &[
            "commit-tree",
            &tree,
            "-p",
            &head,
            "-m",
            "Add screenshots for the PR description\n\nThe next commit takes them back out, so they never reach main\n(forge decision 0013).",
        ],
        None,
        None,
    )?;
    let head_tree = format!("{head}^{{tree}}");
    let message =
        format!("Take the PR screenshots back out\n\nThe description links them at {added}.");
    let removed = git(
        repo,
        &["commit-tree", &head_tree, "-p", &added, "-m", &message],
        None,
        None,
    )?;
    git(
        repo,
        &[
            "update-ref",
            "-m",
            "chores screenshots publish",
            "HEAD",
            &removed,
            &head,
        ],
        None,
        None,
    )?;
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remotes_name_their_forge() {
        let gh = Forge {
            gitlab: false,
            host: "github.com".into(),
            repo: "jimhillr/monorepo".into(),
        };
        for url in [
            "https://github.com/jimhillr/monorepo",
            "https://github.com/jimhillr/monorepo.git",
            "git@github.com:jimhillr/monorepo.git",
            "http://local_proxy@127.0.0.1:41234/git/jimhillr/monorepo",
        ] {
            assert_eq!(forge(url).as_ref(), Some(&gh), "{url}");
        }
        let gl = forge("https://oauth2:x@gitlab.com/jim.hill.r/monorepo.git");
        assert_eq!(
            gl.map(|f| f.image_url("abc", ".pr-screenshots/a.png")),
            Some("https://gitlab.com/jim.hill.r/monorepo/-/raw/abc/.pr-screenshots/a.png".into())
        );
        assert_eq!(
            gh.image_url("abc", ".pr-screenshots/a.png"),
            "https://github.com/jimhillr/monorepo/blob/abc/.pr-screenshots/a.png?raw=true"
        );
    }

    #[test]
    fn the_relay_stands_for_the_forge_it_picked() {
        let base = "https://relay.example/";
        for url in [
            "https://relay.example/git/monorepo.git",
            "https://relay.example/git/push/claude/x.git",
        ] {
            assert!(is_relay(url, base), "{url}");
        }
        assert!(!is_relay("https://github.com/jimhillr/monorepo.git", base));
        assert!(!is_relay(
            "https://relay.example.org/git/monorepo.git",
            base
        ));
        let link = |picked| behind_relay(picked).map(|f| f.image_url("abc", "a.png"));
        let github = "https://github.com/jimhillr/monorepo/blob/abc/a.png?raw=true";
        for picked in [None, Some("github")] {
            assert_eq!(link(picked).as_deref(), Some(github));
        }
        assert_eq!(
            link(Some("gitlab")).as_deref(),
            Some("https://gitlab.com/jim.hill.r/monorepo/-/raw/abc/a.png")
        );
    }

    #[test]
    fn renders_before_beside_after() {
        let shots: Vec<Shot> = [
            "home--desktop--after.png",
            "home--desktop--before.png",
            "home--phone--after.png",
            "notes.txt",
            "home--phone--sideways.png",
        ]
        .iter()
        .filter_map(|n| parse_name(n))
        .collect();
        assert_eq!(shots.len(), 3);
        let md = render(&shots, |f| format!("u/{f}"));
        assert_eq!(
            md,
            "| Page | Before | After |\n| --- | --- | --- |\n\
             | home, desktop | ![home desktop before](u/home--desktop--before.png) | \
             ![home desktop after](u/home--desktop--after.png) |\n\
             | home, phone | (none) | ![home phone after](u/home--phone--after.png) |\n"
        );
    }

    fn sh(dir: &Path, args: &[&str]) -> String {
        git(dir, args, None, None).unwrap_or_else(|e| panic!("git {args:?}: {e:#}"))
    }

    #[test]
    fn the_branch_tree_is_unchanged_and_the_shots_stay_reachable() {
        let tmp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let repo = tmp.path().join("repo");
        let shots_dir = tmp.path().join("shots");
        std::fs::create_dir_all(&repo).unwrap_or_else(|e| panic!("{e}"));
        std::fs::create_dir_all(&shots_dir).unwrap_or_else(|e| panic!("{e}"));
        sh(&repo, &["init", "--quiet", "-b", "work"]);
        sh(&repo, &["config", "user.name", "Claude"]);
        sh(&repo, &["config", "user.email", "noreply@anthropic.com"]);
        std::fs::write(repo.join("a.txt"), "a").unwrap_or_else(|e| panic!("{e}"));
        sh(&repo, &["add", "a.txt"]);
        sh(&repo, &["commit", "--quiet", "-m", "a"]);
        let before = sh(&repo, &["rev-parse", "HEAD^{tree}"]);
        std::fs::write(shots_dir.join("home--phone--after.png"), b"png")
            .unwrap_or_else(|e| panic!("{e}"));
        let shots = shots_in(&shots_dir).unwrap_or_default();
        let added = commit_shots(&repo, &shots_dir, &shots).unwrap_or_else(|e| panic!("{e:#}"));
        assert_eq!(sh(&repo, &["rev-parse", "HEAD^{tree}"]), before);
        assert_eq!(sh(&repo, &["rev-parse", "HEAD^"]), added);
        assert_eq!(
            sh(
                &repo,
                &[
                    "show",
                    &format!("{added}:.pr-screenshots/home--phone--after.png")
                ]
            ),
            "png"
        );
        assert_eq!(sh(&repo, &["status", "--porcelain"]), "");
    }
}
