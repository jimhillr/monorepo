//! The checkout: a shallow fetch of one commit into a bare repository, in
//! Rust (gitoxide), so the image needs no git binary and no shell.
//!
//! Read-only by construction: it only fetches, into a folder under `/tmp`
//! that the run deletes afterwards. A token, when the ask has one, is
//! handed to the HTTP transport as a credential and never put in the URL.

use std::num::NonZeroU32;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use gix::ObjectId;
use gix::bstr::ByteSlice;
use operate_job_runner::run::is_commit_id;

/// The local branch the fetched commit is written to.
const LOCAL: &str = "refs/heads/run";

/// Every branch, kept apart from [`LOCAL`], and every tag.
const EVERYTHING: [&str; 2] = [
    "+refs/heads/*:refs/remotes/origin/*",
    "+refs/tags/*:refs/tags/*",
];

/// The user name a forge token goes with over HTTPS (GitHub's
/// `x-access-token`; GitLab accepts any user name with a token).
const TOKEN_USER: &str = "x-access-token";

/// Fetches `rev` (a full commit id, or a branch, which the ask's check
/// keeps to the step's own) from `source` into a new
/// bare repository at `dir`, `depth` commits deep (when `None`, all of history,
/// with every other branch and tag), and returns the repository and the commit's id.
///
/// # Errors
///
/// When the fetch fails (no such commit, the source refuses, the network
/// is down) or the commit can't be found afterwards.
pub fn fetch(
    source: &str,
    rev: &str,
    depth: Option<u32>,
    token: Option<&str>,
    dir: &Path,
) -> Result<(gix::Repository, ObjectId), String> {
    let repo = gix::init_bare(dir).map_err(|e| format!("making the repository: {e}"))?;
    let mut specs = vec![if is_commit_id(rev) {
        format!("+{rev}:{LOCAL}")
    } else {
        format!("+refs/heads/{rev}:{LOCAL}")
    }];
    if depth.is_none() {
        specs.extend(EVERYTHING.map(str::to_string));
    }
    let remote = repo
        .remote_at(source)
        .map_err(|e| format!("the source {source}: {e}"))?
        .with_refspecs(
            specs.iter().map(String::as_str),
            gix::remote::Direction::Fetch,
        )
        .map_err(|e| format!("the refspec: {e}"))?;
    let mut connection = remote
        .connect(gix::remote::Direction::Fetch)
        .map_err(|e| format!("connecting to {source}: {e}"))?;
    if let Some(token) = token.filter(|t| !t.is_empty()) {
        let token = token.to_string();
        connection = connection.with_credentials(move |action| match action {
            gix::credentials::helper::Action::Get(ctx) => {
                Ok(Some(gix::credentials::protocol::Outcome {
                    credentials: gix::sec::identity::Credentials::UsernamePassword {
                        username: TOKEN_USER.to_string(),
                        password: token.clone(),
                        oauth_refresh_token: None,
                    },
                    next: ctx.into(),
                }))
            }
            _ => Ok(None),
        });
    }
    let mut prepare = connection
        .prepare_fetch(
            gix::progress::Discard,
            gix::remote::ref_map::Options::default(),
        )
        .map_err(|e| format!("asking {source} for {rev}: {e}"))?;
    if let Some(depth) = depth.and_then(NonZeroU32::new) {
        prepare = prepare.with_shallow(gix::remote::fetch::Shallow::DepthAtRemote(depth));
    }
    prepare
        .receive(gix::progress::Discard, &AtomicBool::new(false))
        .map_err(|e| format!("fetching {rev}: {e}"))?;
    let id = repo
        .find_reference(LOCAL)
        .map_err(|e| format!("{rev} wasn't fetched: {e}"))?
        .peel_to_id()
        .map_err(|e| format!("{rev} wasn't fetched: {e}"))?
        .detach();
    if is_commit_id(rev) && id != *rev {
        return Err(format!("asked for {rev}, fetched {id}"));
    }
    Ok((repo, id))
}

/// The commit `id` as `git log -1` prints it (medium format).
///
/// # Errors
///
/// When the commit can't be read.
pub fn log_one(repo: &gix::Repository, id: ObjectId) -> Result<String, String> {
    let commit = repo
        .find_commit(id)
        .map_err(|e| format!("reading {id}: {e}"))?;
    let decoded = commit.decode().map_err(|e| format!("decoding {id}: {e}"))?;
    let author = decoded
        .author()
        .map_err(|e| format!("reading {id}'s author: {e}"))?;
    let time = author
        .time()
        .map_err(|e| format!("reading {id}'s time: {e}"))?;
    let mut out = format!(
        "commit {id}\nAuthor: {} <{}>\nDate:   {}\n\n",
        author.name.to_str_lossy(),
        author.email.to_str_lossy(),
        time.format_or_unix(gix::date::time::format::DEFAULT),
    );
    for line in decoded.message.to_str_lossy().lines() {
        if line.is_empty() {
            out.push('\n');
        } else {
            out.push_str("    ");
            out.push_str(line);
            out.push('\n');
        }
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::PathBuf;

    use operate_job_runner::run::MAIN;

    use super::*;

    /// A repository with two commits, made with the git CLI, and its
    /// newest commit's id. The step tests run on it too.
    #[expect(
        clippy::disallowed_types,
        clippy::disallowed_methods,
        reason = "the test makes a throwaway repository under the temp folder"
    )]
    pub(crate) fn origin(name: &str) -> (PathBuf, String) {
        let dir = std::env::temp_dir().join(format!("job-runner-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| {
            // A commit hook exports the author of the commit being made, which
            // would win over user.name.
            let out = std::process::Command::new("git")
                .env_remove("GIT_AUTHOR_NAME")
                .env_remove("GIT_AUTHOR_EMAIL")
                .env_remove("GIT_AUTHOR_DATE")
                .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
                .args([
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "init.defaultBranch=main",
                ])
                .args(args)
                .current_dir(&dir)
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap()
        };
        git(&["init", "-q"]);
        git(&["commit", "-q", "--allow-empty", "-m", "first"]);
        git(&["commit", "-q", "--allow-empty", "-m", "second\n\nbody line"]);
        let head = git(&["rev-parse", "HEAD"]).trim().to_string();
        (dir, head)
    }

    fn checkout(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("job-runner-co-{name}-{}", std::process::id()))
    }

    #[test]
    fn fetches_a_commit_by_id_and_logs_it_like_git() {
        let (origin, head) = origin("by-id");
        let to = checkout("by-id");
        let _ = remove(&to);
        let (repo, id) = fetch(origin.to_str().unwrap(), &head, Some(1), None, &to).unwrap();
        assert_eq!(id.to_string(), head);
        let log = log_one(&repo, id).unwrap();
        assert!(
            log.starts_with(&format!(
                "commit {head}\nAuthor: Test <test@example.com>\nDate:   "
            )),
            "{log}"
        );
        assert!(log.ends_with("\n\n    second\n\n    body line\n"), "{log}");
    }

    #[test]
    fn fetches_main() {
        let (origin, head) = origin("main");
        let to = checkout("main");
        let _ = remove(&to);
        let (_, id) = fetch(origin.to_str().unwrap(), MAIN, Some(1), None, &to).unwrap();
        assert_eq!(id.to_string(), head);
    }

    /// A secret on another branch, or under a tag only, is still public.
    #[test]
    fn all_of_history_is_every_branch_and_tag() {
        use crate::history::tests::{commit, git};
        let (origin, head) = origin("everything");
        git(&origin, &["checkout", "-q", "-b", "side"]);
        let side = commit(&origin, "side.txt", "side", "side");
        git(&origin, &["checkout", "-q", "--detach"]);
        let tagged = commit(&origin, "tag.txt", "tag", "tag");
        git(&origin, &["tag", "only-here"]);
        git(&origin, &["checkout", "-q", "main"]);
        let from = origin.to_str().unwrap();
        let has = |repo: &gix::Repository, id: &str| {
            repo.find_commit(ObjectId::from_hex(id.as_bytes()).unwrap())
                .is_ok()
        };
        let to = checkout("everything");
        let _ = remove(&to);
        let (repo, id) = fetch(from, MAIN, None, None, &to).unwrap();
        assert_eq!(id.to_string(), head);
        assert!(has(&repo, &side) && has(&repo, &tagged));

        let to = checkout("only-main");
        let _ = remove(&to);
        let (repo, _) = fetch(from, MAIN, Some(1), None, &to).unwrap();
        assert!(!has(&repo, &side) && !has(&repo, &tagged));
    }

    #[test]
    fn a_missing_commit_is_an_error() {
        let (origin, _) = origin("missing");
        let to = checkout("missing");
        let _ = remove(&to);
        let missing = "0123456789abcdef0123456789abcdef01234567";
        assert!(fetch(origin.to_str().unwrap(), missing, Some(1), None, &to).is_err());
    }

    #[expect(clippy::disallowed_methods, reason = "clears a test folder")]
    fn remove(dir: &std::path::Path) -> std::io::Result<()> {
        std::fs::remove_dir_all(dir)
    }
}
