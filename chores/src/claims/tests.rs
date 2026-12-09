//! The `chores claims` commands end to end, against a bare "forge" repo in
//! a temp dir. The holder and remote are passed in, so no test touches the
//! process environment or `$HOME`.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;

fn sh(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A bare forge and one clone of it whose `origin` points at the forge.
fn forge() -> (tempfile::TempDir, PathBuf) {
    let t = tempfile::tempdir().unwrap();
    let bare = t.path().join("forge.git");
    std::fs::create_dir_all(&bare).unwrap();
    sh(&bare, &["init", "--quiet", "--bare"]);
    let repo = t.path().join("clone");
    std::fs::create_dir_all(&repo).unwrap();
    sh(&repo, &["init", "--quiet"]);
    sh(&repo, &["config", "user.name", "Claude"]);
    sh(&repo, &["config", "user.email", "noreply@anthropic.com"]);
    sh(&repo, &["remote", "add", "origin", bare.to_str().unwrap()]);
    (t, repo)
}

fn on(repo: &Path) -> Branch<'_> {
    Branch {
        repo,
        remote: "origin",
    }
}

fn ask<'a>(project: &'a str, item: &'a str) -> Ask<'a> {
    Ask {
        project,
        item,
        label: "claude: test",
        link: "https://example.com/t",
        kind: "agent",
    }
}

#[test]
fn claim_writes_a_live_claim_with_its_lease() {
    let (_t, repo) = forge();
    claim(
        &on(&repo),
        &ask(" pane ", "pane/issues/a.md "),
        "h1".into(),
        2,
        30,
    )
    .unwrap();
    let got = on(&repo).read().unwrap();
    assert_eq!(got.len(), 1);
    let c = &got[0];
    assert_eq!((c.holder.as_str(), c.project.as_str()), ("h1", "pane"));
    assert_eq!(c.item, "pane/issues/a.md");
    assert_eq!(c.expires_at - c.claimed_at, 30 * 60);
    assert!(c.live(now()));
}

#[test]
fn claim_refuses_an_item_someone_else_holds() {
    let (_t, repo) = forge();
    let b = on(&repo);
    claim(&b, &ask("pane", "pane/issues/a.md"), "h1".into(), 2, 30).unwrap();
    let err = claim(&b, &ask("pane", "pane/issues/a.md"), "h2".into(), 2, 30).unwrap_err();
    assert!(err.to_string().contains("is claimed by"), "{err}");
    // A different item on the same project is fine under the cap.
    claim(&b, &ask("pane", "pane/issues/b.md"), "h2".into(), 2, 30).unwrap();
    assert_eq!(b.read().unwrap().len(), 2);
}

#[test]
fn claim_again_replaces_the_holders_earlier_claim() {
    let (_t, repo) = forge();
    let b = on(&repo);
    claim(&b, &ask("pane", ""), "h1".into(), 1, 30).unwrap();
    claim(&b, &ask("cookbook", ""), "h1".into(), 1, 30).unwrap();
    let got = b.read().unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].project, "cookbook");
}

#[test]
fn renew_pushes_the_lease_out_and_needs_a_claim() {
    let (_t, repo) = forge();
    let b = on(&repo);
    let err = renew(&b, "h1", 60).unwrap_err();
    assert!(err.to_string().contains("claim is gone"), "{err}");
    claim(&b, &ask("pane", ""), "h1".into(), 2, 5).unwrap();
    renew(&b, "h1", 90).unwrap();
    let c = &b.read().unwrap()[0];
    assert!(c.expires_at >= now() + 89 * 60, "{c:?}");
}

#[test]
fn release_removes_only_the_holders_claim() {
    let (_t, repo) = forge();
    let b = on(&repo);
    claim(&b, &ask("pane", ""), "h1".into(), 2, 30).unwrap();
    claim(&b, &ask("pane", ""), "h2".into(), 2, 30).unwrap();
    release(&b, "h1").unwrap();
    let got = b.read().unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].holder, "h2");
    list(&b, false).unwrap();
    list(&b, true).unwrap();
}

#[test]
fn list_works_before_anyone_claims() {
    let (_t, repo) = forge();
    list(&on(&repo), false).unwrap();
    list(&on(&repo), true).unwrap();
}

#[test]
fn mine_finds_only_this_holder() {
    let c = Claim {
        holder: "h1".into(),
        ..Claim::default()
    };
    assert_eq!(mine(std::slice::from_ref(&c), "h1").unwrap(), c);
    assert!(mine(&[c], "h2").is_err());
}

#[test]
fn the_environment_names_the_remote_first() {
    let (_t, repo) = forge();
    assert_eq!(pick_remote(&repo, Some("gl".into())), "gl");
    assert_eq!(pick_remote(&repo, None), "origin");
    sh(
        &repo,
        &["remote", "add", "github", "https://example.com/r.git"],
    );
    assert_eq!(pick_remote(&repo, None), "github");
}

#[test]
fn the_holder_comes_from_env_then_cache_then_a_new_one() {
    let t = tempfile::tempdir().unwrap();
    let cache = t.path().join("deep/claims-holder");
    assert_eq!(
        pick_holder(Some("env-h".into()), Some(&cache), "agent", false).unwrap(),
        "env-h"
    );
    let err = pick_holder(None, Some(&cache), "agent", false).unwrap_err();
    assert!(err.to_string().contains("holds no claim"), "{err}");
    let made = pick_holder(None, Some(&cache), "tool", true).unwrap();
    assert!(made.starts_with("tool-"), "{made}");
    assert_eq!(std::fs::read_to_string(&cache).unwrap(), made);
    // The cached id is reused, whatever the kind.
    assert_eq!(
        pick_holder(None, Some(&cache), "agent", false).unwrap(),
        made
    );
    // No cache path still makes an id, it just isn't kept.
    assert!(
        pick_holder(None, None, "person", true)
            .unwrap()
            .starts_with("person-")
    );
}

#[test]
fn live_filters_read_the_branch() {
    let (_t, repo) = forge();
    claim(
        &on(&repo),
        &ask("pane", "pane/issues/a.md"),
        "h1".into(),
        2,
        30,
    )
    .unwrap();
    let f = model::filters(&on(&repo).read().unwrap(), now());
    assert_eq!(live_filters(&repo).unwrap(), f);
}
