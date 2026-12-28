//! The coordinator lands a lease itself (forge decision 0007): it builds the
//! landing commit from the lease and pushes the same bytes to main on every
//! forge that is up, with no CI runner.
//!
//! Pure: [`crate::land_glue`] fetches, pushes and reports. The steps are:
//!
//! 1. Read the approved head's history, commits only, up to
//!    [`WALK_DEPTH`] deep, from any forge (GitLab's git first, else
//!    GitHub's commit list, `crate::github_api`), and check that the lease's main
//!    is the head or one of its ancestors ([`base`]). Then the squash's
//!    tree is the head's tree, which both forges already have because
//!    agents push branches to both. If main moved since the branch's base,
//!    the glue fetches main's history too, finds the [`merge_base`], and
//!    merges the three trees path by path (`crate::trees`), holding the
//!    change when both sides changed the same file.
//! 2. Build the commit with [`landing_commit`]: tree, parent main, the
//!    lease's author, committer, dates and message, through `forge_commit`
//!    so `chores land` makes the same bytes.
//! 3. Move each forge's main to it from the old main ([`update`]): on
//!    GitLab a git push of that one commit; on GitHub the API makes each
//!    new object, checked to be git's own ID, then moves main without force
//!    (forge decision 0019: no git to GitHub from Cloudflare). A forge
//!    missing objects gets them read from the other forge and sent along.
//!    Right before the first main moves, every forge that approved the
//!    change is asked whether it is still open, out of draft and at the
//!    approved head (`crate::withdrawn`); if not, nothing is written.
//! 4. Read each answer with [`outcome`]: landed, missing objects, diverged
//!    (stop everything) or failed (try again on the next run).
//! 5. With `SHOW_MERGED` on, the change's own forge also moves its source
//!    branch to the landing commit ([`branch_update`]), so the forge shows
//!    the pull request merged: in the same atomic push as main on GitLab
//!    when it is the last forge to take main (refused: main is pushed
//!    alone), and on GitHub by a second ref call once main moved on every
//!    forge, only while the branch is still the approved head. Before any
//!    of this, everything a forge lacks is read (reads before writes), so a
//!    run that stops early moves no main.

use forge_commit::sign::Signer;

use crate::coord::{Lease, Report as LeaseReport};
use crate::wire::{Id, Kind, Object, Report, Update, WireError, hex, parse_id};
use crate::withdrawn::Withdrawn;
use std::collections::{HashMap, HashSet};

/// The ref every landing moves.
pub const MAIN: &str = "refs/heads/main";

/// How many commits of the head's history a land fetches to find main.
/// A branch further from main than this is held: update it onto main.
/// GitLab's git sends them in one fetch (commits only); GitHub's commit
/// list sends [`API_PAGE`] a call, so a walk there takes up to three calls,
/// and only a branch over 100 commits takes more than one. It was 100
/// until #1881 (104 commits, Dec 22, 2026) couldn't meet main.
pub const WALK_DEPTH: u32 = 300;

/// The most commits GitHub's commit list sends in one call.
pub const API_PAGE: u32 = 100;

/// Calls one walk of GitHub's commit list may take.
#[must_use]
pub const fn api_pages() -> u32 {
    WALK_DEPTH.div_ceil(API_PAGE)
}

/// The agent string in every git request.
pub const AGENT: &str = "jimhillr-gate";

/// A commit's tree and parents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub tree: String,
    pub parents: Vec<String>,
}

/// Reads the `tree` and `parent` lines of a commit object.
#[must_use]
pub fn header(data: &[u8]) -> Option<Header> {
    let text = std::str::from_utf8(data.split(|b| *b == 0).next()?).ok()?;
    let mut tree = None;
    let mut parents = vec![];
    for line in text.lines() {
        if line.is_empty() {
            break;
        }
        if let Some(t) = line.strip_prefix("tree ") {
            tree = Some(t.to_string());
        } else if let Some(p) = line.strip_prefix("parent ") {
            parents.push(p.to_string());
        }
    }
    Some(Header {
        tree: tree?,
        parents,
    })
}

/// One commit of a history: its ID, tree and parents. Read from fetched
/// commit objects ([`nodes`]) or from GitHub's commit list, which carries
/// no object bytes (`crate::github_api`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub header: Header,
}

/// The commits among fetched objects.
#[must_use]
pub fn nodes(objects: &[Object]) -> Vec<Node> {
    objects
        .iter()
        .filter(|o| o.kind == Kind::Commit)
        .filter_map(|o| {
            Some(Node {
                id: hex(&o.id()),
                header: header(&o.data)?,
            })
        })
        .collect()
}

fn by_id(commits: &[Node]) -> HashMap<String, Header> {
    commits
        .iter()
        .map(|n| (n.id.clone(), n.header.clone()))
        .collect()
}

/// Leases one run may land, one after another, while its subrequests
/// last: a failed or quick lease no longer costs the next one a run.
pub const LEASES_PER_RUN: u32 = 3;
/// The most one lease is planned to use: lease and report, two forges'
/// main reads and pushes, GitHub's object, commit and branch calls (the
/// move, [`HEAD_WAIT_READS`] reads of the pull request, a move back), the
/// head's history (up to [`api_pages`] calls on GitHub), a swap (main's
/// history and 8 tree rounds) and objects for a forge missing them, read one GitHub API call per changed tree and
/// new file before any main moves (a 36-file change took about 80), then
/// the list of changed files (9 calls to GitLab's git). A
/// lease past this stops at the run's budget while it still reads, so
/// nothing moved, and is tried again.
pub const LEASE_WORST: u32 = 140;
/// Reads of the pull request, a second apart, while GitHub takes in its
/// moved branch before main moves (`SHOW_MERGED`, forge decision 0018).
pub const HEAD_WAIT_READS: u32 = 4;
/// The gate's own cap on one run's subrequests. Workers Paid (on since
/// 2026-12-15) allows 10,000 an invocation; Workers Free allowed 50, which
/// a change only GitHub holds could outrun while GitLab was sent its new
/// trees and files one API read each (2026-12-21: #1831 landed on GitHub
/// alone and every later landing waited on a catch-up that never fit). 250
/// keeps one run's GitHub reads under the 300 points a minute of forge
/// decision 0019.
pub const SUBREQUESTS: u32 = 250;

/// Whether another lease fits this run: under [`LEASES_PER_RUN`], with
/// room left for a worst-case lease.
#[must_use]
pub fn another(done: u32, used: u32) -> bool {
    done < LEASES_PER_RUN && used + LEASE_WORST <= SUBREQUESTS
}

/// Where the head stands against the lease's main.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Base {
    /// Main is the head or an ancestor of it: the squash's tree is the
    /// head's.
    OnMain { tree: String },
    /// The whole history was read and main isn't in it: main moved.
    Moved,
    /// The walk reached commits the fetch didn't send (deeper than
    /// [`WALK_DEPTH`]) without finding main.
    TooDeep,
    /// The fetch didn't send the head commit itself.
    NoHead,
}

/// Walks the head's history in `commits` (a depth-limited fetch) looking
/// for `main`.
#[must_use]
pub fn base(commits: &[Node], head: &str, main: &str) -> Base {
    let by_id = by_id(commits);
    let Some(top) = by_id.get(head) else {
        return Base::NoHead;
    };
    let mut seen = HashSet::new();
    let mut todo = vec![head.to_string()];
    let mut cut = false;
    while let Some(id) = todo.pop() {
        if id == main {
            return Base::OnMain {
                tree: top.tree.clone(),
            };
        }
        if !seen.insert(id.clone()) {
            continue;
        }
        match by_id.get(&id) {
            Some(h) => todo.extend(h.parents.iter().cloned()),
            None => cut = true,
        }
    }
    if cut { Base::TooDeep } else { Base::Moved }
}

/// The newest commit in the head's history that is also in main's, from
/// two depth-limited fetches: the base a tree swap merges from. `None`
/// when neither history reaches the other within the fetched depth.
#[must_use]
pub fn merge_base(
    head_commits: &[Node],
    main_commits: &[Node],
    head: &str,
    main: &str,
) -> Option<String> {
    let mut graph = by_id(head_commits);
    graph.extend(by_id(main_commits));
    let ancestors = |start: &str| -> Vec<String> {
        // Breadth first, so nearer commits come first.
        let mut order = vec![];
        let mut seen = HashSet::new();
        let mut queue = std::collections::VecDeque::from([start.to_string()]);
        while let Some(id) = queue.pop_front() {
            if !seen.insert(id.clone()) {
                continue;
            }
            if let Some(h) = graph.get(&id) {
                queue.extend(h.parents.iter().cloned());
            }
            order.push(id);
        }
        order
    };
    let of_main: HashSet<String> = ancestors(main).into_iter().collect();
    // Every commit both histories share, nearest the head first.
    let common: Vec<String> = ancestors(head)
        .into_iter()
        .filter(|id| of_main.contains(id) && graph.contains_key(id))
        .collect();
    // The best one is a shared commit no other shared commit descends
    // from, as `git merge-base` picks. The nearest by distance is not
    // enough: a branch that merged main in reaches an old fork point and
    // the merged main commit at the same depth, and the old fork point
    // makes changes the branch already took from main look like conflicts.
    let mut below: HashSet<String> = HashSet::new();
    for c in &common {
        // What is already below has its ancestors below too: skip it.
        if !below.contains(c) {
            below.extend(ancestors(c).into_iter().skip(1));
        }
    }
    common.into_iter().find(|id| !below.contains(id))
}

/// A commit's tree, from the fetched commits.
#[must_use]
pub fn tree_of(commits: &[Node], id: &str) -> Option<String> {
    commits
        .iter()
        .find(|n| n.id == id)
        .map(|n| n.header.tree.clone())
}

/// The landing commit for `lease` with `tree`: parent the lease's main.
///
/// # Errors
///
/// A bad SHA, date, name or email in the lease, which `forge_commit`
/// refuses.
pub fn landing_commit(
    lease: &Lease,
    tree: &str,
    signer: Option<&Signer>,
) -> Result<Object, String> {
    let person = |name: &str, email: &str, date: &str| -> Result<forge_commit::Person, String> {
        Ok(forge_commit::Person {
            name: name.to_string(),
            email: email.to_string(),
            when: forge_commit::parse_date(date).map_err(|e| e.to_string())?,
        })
    };
    let c = forge_commit::Commit {
        tree: tree.to_string(),
        parents: vec![lease.main_sha.clone()],
        author: person(&lease.author_name, &lease.author_email, &lease.author_date)?,
        committer: person(
            &lease.committer_name,
            &lease.committer_email,
            &lease.committer_date,
        )?,
        message: lease.message.clone(),
    };
    let mut data = forge_commit::commit_bytes(&c).map_err(|e| e.to_string())?;
    if let Some(s) = signer {
        data = s
            .sign_commit(&data)
            .ok_or("the landing commit can't be signed")?;
    }
    Ok(Object {
        kind: Kind::Commit,
        data,
    })
}

/// The ref update that moves main from `old` to `new`, refused by the
/// forge unless its main is still `old`.
///
/// # Errors
///
/// `old` or `new` isn't a full SHA.
pub fn update(old: &str, new: &str) -> Result<Update, WireError> {
    Ok(Update {
        old: parse_id(old)?,
        new: parse_id(new)?,
        name: MAIN.to_string(),
    })
}

/// The update that moves the change's source branch on `forge` from the
/// approved head to the landing commit `new`, sent in the same atomic push
/// as main (`SHOW_MERGED`). The forge then finds the pull request's head on
/// main and shows it merged, not closed. `None` when the lease names no
/// branch there or the branch is main itself.
#[must_use]
pub fn branch_update(lease: &Lease, forge: &str, new: &str) -> Option<Update> {
    let branch = lease.branches.get(forge)?;
    let name = format!("refs/heads/{branch}");
    if name == MAIN {
        return None;
    }
    Some(Update {
        old: parse_id(&lease.head_sha).ok()?,
        new: parse_id(new).ok()?,
        name,
    })
}

/// What one forge did with a push.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Main is the new commit.
    Landed,
    /// The forge lacks objects the commit needs: send them and push again.
    Missing(String),
    /// Main isn't the old commit: never push over it, stop all landings.
    Diverged(String),
    /// The forge read the push and declined main by its own rules (a
    /// ruleset, a hook, a permission), with its reason and messages. It
    /// will decline it again: never land the change on another forge
    /// alone (2026-12-08: GitLab took #1193, GitHub declined it, and main
    /// split until a person stepped in).
    Refused(String),
    /// Anything else (an outage, an answer we can't read): try again on
    /// the next run.
    Failed(String),
    /// Nothing was written: the change was pulled back since the gate read
    /// its approval (`crate::withdrawn`).
    Withdrawn(Vec<Withdrawn>),
    /// Nothing was written: whether the change still stands couldn't be
    /// read. Never land it unasked.
    Unasked(String),
}

/// Reads a forge's answer to a push of `u`.
#[must_use]
pub fn outcome(answer: &Result<Report, WireError>, u: &Update) -> Outcome {
    let r = match answer {
        Ok(r) => r,
        Err(e) => return Outcome::Failed(e.to_string()),
    };
    if r.all_ok(std::slice::from_ref(u)) {
        return Outcome::Landed;
    }
    let Some(why) = r.refusal() else {
        // An answer that names no refusal: read it as a glitch, and retry.
        return Outcome::Failed(format!("{} not in the report", u.name));
    };
    let lower = why.to_ascii_lowercase();
    let said = r.said();
    // A forge that checks objects as it unpacks (GitLab) dies in
    // index-pack when the pack names a blob it lacks, such as a GitHub-only
    // branch's new files: "unpack index-pack abnormal exit". Sending the
    // missing objects is the cure; a pack still refused after that fails.
    if lower.contains("missing")
        || lower.contains("connectivity")
        || lower.contains("bad object")
        || lower.contains("index-pack")
    {
        Outcome::Missing(why)
    } else if [
        "fetch first",
        "non-fast-forward",
        "stale info",
        "failed to update ref",
        "cannot lock ref",
    ]
    .iter()
    .any(|k| lower.contains(k))
    {
        Outcome::Diverged(why)
    } else if said.is_empty() {
        Outcome::Refused(why)
    } else {
        Outcome::Refused(format!("{why} (the forge said: {said})"))
    }
}

/// What a forge's main, read just before the push, already says: `Landed`
/// when it is the new commit (the GitLab push mirror or an earlier run got
/// there first), and `None` otherwise, so the push goes ahead.
///
/// A main that is neither the old nor the new commit is not trusted: right
/// after a push, GitHub's ref advertisement can lag by seconds and still
/// show an older landing (2026-12-01, lease 111 stopped the gate on a split
/// that wasn't there). The push names the old main, so the forge itself
/// refuses it when main really moved, and [`outcome`] calls that diverged.
#[must_use]
pub fn before_push(now: Option<&str>, _old: &str, new: &str) -> Option<Outcome> {
    (now == Some(new)).then_some(Outcome::Landed)
}

/// The objects to push: the landing commit first, then any the forge was
/// missing, without repeats.
#[must_use]
pub fn objects(commit: Object, extra: Vec<Object>) -> Vec<Object> {
    let mut seen: HashSet<Id> = HashSet::new();
    let mut out = Vec::with_capacity(extra.len() + 1);
    for o in std::iter::once(commit).chain(extra) {
        if seen.insert(o.id()) {
            out.push(o);
        }
    }
    out
}

/// An `Authorization: Basic` value for git over HTTPS: GitHub takes
/// `x-access-token` and an App token, GitLab `oauth2` and a project token.
#[must_use]
pub fn basic_auth(user: &str, password: &str) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let raw = format!("{user}:{password}").into_bytes();
    let mut out = String::from("Basic ");
    for chunk in raw.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ABC[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The report for a landing that stopped before it wrote to any main: the
/// turn ends now, the next change lands, and this one is tried again after a
/// wait ([`crate::coord::unfinished_wait_ms`]).
#[must_use]
pub fn unfinished(lease: &Lease, why: &str) -> LeaseReport {
    LeaseReport {
        lease_id: lease.lease_id,
        error: Some(format!("{}{why}", crate::coord::UNFINISHED)),
        ..Default::default()
    }
}

/// The report for a landing that ended at the last look before the first
/// main, with nothing written: the change was pulled back, or its forge
/// couldn't say. `None` for any other outcome.
#[must_use]
pub fn stopped_short(lease: &Lease, out: &Outcome) -> Option<LeaseReport> {
    match out {
        Outcome::Withdrawn(w) => Some(LeaseReport {
            lease_id: lease.lease_id,
            withdrawn: w.clone(),
            ..Default::default()
        }),
        Outcome::Unasked(why) => Some(unfinished(
            lease,
            &format!(
                "it couldn't be checked to still be up for landing ({why}); no forge's main moved"
            ),
        )),
        _ => None,
    }
}

/// The report for a landing or catch-up of `new`: the forges it landed on,
/// and a stop if any diverged. `None` when it was sent and no forge said it
/// landed: a push whose answer was lost may still have moved a main, so
/// nothing else lands until the lease runs out, and the forges' mains are
/// read again meanwhile.
#[must_use]
pub fn summary(
    lease: &Lease,
    new: String,
    landed: Vec<String>,
    diverged: &[String],
) -> Option<LeaseReport> {
    if !diverged.is_empty() {
        return Some(LeaseReport {
            lease_id: lease.lease_id,
            new_sha: (!landed.is_empty()).then_some(new),
            forges: landed,
            error: Some(format!("diverged: {}", diverged.join(", "))),
            ..Default::default()
        });
    }
    if landed.is_empty() {
        return None;
    }
    // A forge that failed is behind now: the next run catches it up.
    Some(LeaseReport {
        lease_id: lease.lease_id,
        new_sha: Some(new),
        forges: landed,
        error: None,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_run_takes_leases_while_a_worst_case_one_fits() {
        assert!(another(0, 3));
        assert!(another(1, SUBREQUESTS - LEASE_WORST));
        assert!(!another(1, SUBREQUESTS - LEASE_WORST + 1));
        assert!(!another(LEASES_PER_RUN, 0));
    }

    /// A chain of `len` commits on top of `main`, newest first.
    fn chain(len: usize, main: &str) -> Vec<Node> {
        let id = |i: usize| format!("{i:040x}");
        (1..=len)
            .rev()
            .map(|i| Node {
                id: id(i),
                header: Header {
                    tree: TREE.into(),
                    parents: vec![if i == 1 { main.into() } else { id(i - 1) }],
                },
            })
            .chain(std::iter::once(Node {
                id: main.into(),
                header: Header {
                    tree: TREE.into(),
                    parents: vec![],
                },
            }))
            .collect()
    }

    #[test]
    fn a_branch_of_104_commits_meets_main() {
        // #1881, Dec 22, 2026: 104 commits from main, past the old 100.
        let walk: Vec<Node> = chain(104, MAIN_SHA)
            .into_iter()
            .take(WALK_DEPTH as usize)
            .collect();
        let head = format!("{:040x}", 104);
        assert_eq!(
            base(&walk, &head, MAIN_SHA),
            Base::OnMain { tree: TREE.into() }
        );
        let cut: Vec<Node> = chain(104, MAIN_SHA).into_iter().take(100).collect();
        assert_eq!(base(&cut, &head, MAIN_SHA), Base::TooDeep);
    }

    #[test]
    fn a_github_walk_takes_at_most_three_calls() {
        assert_eq!(api_pages(), 3);
        assert!(WALK_DEPTH <= api_pages() * API_PAGE);
    }
    use super::*;
    use crate::coord::{COMMITTER_EMAIL, COMMITTER_NAME, LeaseKind};
    use crate::wire::parse_report;

    const MAIN_SHA: &str = "d6df0a28abea92f8469aa84f43f649386d678d67";
    const TREE: &str = "d2af11f7adf3b490a0b55100b9d931094e57ad55";

    fn lease() -> Lease {
        Lease {
            lease_id: 7,
            kind: LeaseKind::Land,
            runner: "coordinator".into(),
            head_sha: "1111111111111111111111111111111111111111".into(),
            main_sha: MAIN_SHA.into(),
            author_name: "Claude".into(),
            author_email: "noreply@anthropic.com".into(),
            author_date: "2025-11-30T01:00:00Z".into(),
            committer_name: COMMITTER_NAME.into(),
            committer_email: COMMITTER_EMAIL.into(),
            committer_date: "2025-11-30T01:00:00Z".into(),
            message: "forge: a change (!1)\n\nApproved-by: Jim\n".into(),
            forges: vec!["github".into(), "gitlab".into()],
            forge_main: std::collections::BTreeMap::new(),
            branches: std::collections::BTreeMap::new(),
            approved_on: std::collections::BTreeMap::new(),
            open_heads: vec![],
            landed: vec![],
            fold: false,
            taken_at: 0,
            expires_at: 0,
        }
    }

    #[test]
    fn only_a_last_look_that_says_no_stops_a_landing_short() {
        let gone = vec![Withdrawn {
            forge: "github".into(),
            why: "#12 is a draft".into(),
        }];
        let r = stopped_short(&lease(), &Outcome::Withdrawn(gone.clone())).unwrap();
        assert_eq!((r.lease_id, r.new_sha, r.error), (7, None, None));
        assert_eq!(r.withdrawn, gone);
        // A forge that can't say: tried again after a wait, never landed.
        let r = stopped_short(&lease(), &Outcome::Unasked("HTTP 502".into())).unwrap();
        assert!(crate::coord::unfinished(&r.error.unwrap()));
        for o in [Outcome::Landed, Outcome::Failed("x".into())] {
            assert!(stopped_short(&lease(), &o).is_none());
        }
    }

    fn commit(tree: &str, parents: &[&str], n: u32) -> Object {
        let parents = parents
            .iter()
            .map(|p| ["parent ", p, "\n"].concat())
            .collect::<String>();
        let s = format!(
            "tree {tree}\n{parents}author A <a@b> {n} +0000\ncommitter A <a@b> {n} +0000\n\nc{n}\n"
        );
        Object {
            kind: Kind::Commit,
            data: s.into_bytes(),
        }
    }

    fn id(o: &Object) -> String {
        hex(&o.id())
    }

    #[test]
    fn reads_headers() {
        let c = commit(TREE, &[MAIN_SHA, TREE], 1);
        let h = header(&c.data).unwrap();
        assert_eq!(h.tree, TREE);
        assert_eq!(h.parents, [MAIN_SHA, TREE]);
        // A message line that looks like a header is not one.
        let tricky = Object {
            kind: Kind::Commit,
            data: format!("tree {TREE}\nauthor A <a@b> 1 +0000\n\nparent {MAIN_SHA}\n")
                .into_bytes(),
        };
        assert!(header(&tricky.data).unwrap().parents.is_empty());
        assert!(header(b"parent x\n").is_none());
    }

    #[test]
    fn finds_main_in_the_history() {
        let root = commit(TREE, &[], 1);
        let main = commit(TREE, &[&id(&root)], 2);
        let a = commit(TREE, &[&id(&main)], 3);
        let b = commit("4b825dc642cb6eb9a060e54bf8d69288fbee4904", &[&id(&a)], 4);
        let all = [root.clone(), main.clone(), a.clone(), b.clone()];
        assert_eq!(
            base(&nodes(&all), &id(&b), &id(&main)),
            Base::OnMain {
                tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904".into()
            }
        );
        // The head is main itself (nothing to squash, but well defined).
        assert_eq!(
            base(&nodes(&all), &id(&main), &id(&main)),
            Base::OnMain { tree: TREE.into() }
        );
        // Main moved: another commit no one's history has.
        let other = commit(TREE, &[&id(&main)], 5);
        assert_eq!(base(&nodes(&all), &id(&b), &id(&other)), Base::Moved);
        // Shallow: the fetch stopped before main.
        assert_eq!(
            base(&nodes(&[a.clone(), b.clone()]), &id(&b), &id(&root)),
            Base::TooDeep
        );
        assert_eq!(base(&nodes(&[a]), &id(&b), &id(&main)), Base::NoHead);
    }

    #[test]
    fn finds_the_merge_base_when_main_moved() {
        let root = commit(TREE, &[], 1);
        let base = commit(TREE, &[&id(&root)], 2);
        let b1 = commit(TREE, &[&id(&base)], 3);
        let b2 = commit(MAIN_SHA, &[&id(&b1)], 4);
        let m1 = commit(TREE, &[&id(&base)], 5);
        let m2 = commit(TREE, &[&id(&m1)], 6);
        let heads = [b2.clone(), b1, base.clone(), root.clone()];
        let mains = [m2.clone(), m1, base.clone(), root];
        assert_eq!(base_of(&heads, &mains, &b2, &m2), Some(id(&base)));
        assert_eq!(tree_of(&nodes(&heads), &id(&b2)).as_deref(), Some(MAIN_SHA));
        // Histories that never meet within what was fetched.
        assert_eq!(base_of(&heads[..2], &mains[..2], &b2, &m2), None);
    }

    #[test]
    fn merge_base_is_the_merged_main_not_the_old_fork_point() {
        // PR 1299 on 2026-12-08: the branch forked at `fork`, then merged
        // main (`m1`) in through a side branch, at the same depth as the
        // fork point. The base must be `m1`, or the change main made
        // between `fork` and `m1` looks like a conflict.
        let fork = commit(TREE, &[], 1);
        let m1 = commit(TREE, &[&id(&fork)], 2);
        let b1 = commit(TREE, &[&id(&fork)], 3);
        let b2 = commit(TREE, &[&id(&b1)], 4);
        let s1 = commit(TREE, &[&id(&b1), &id(&m1)], 5);
        let s2 = commit(TREE, &[&id(&s1)], 6);
        let head = commit(TREE, &[&id(&b2), &id(&s2)], 7);
        let main = commit(TREE, &[&id(&m1)], 8);
        let heads = [head.clone(), b2, s2, s1, b1, m1.clone(), fork.clone()];
        let mains = [main.clone(), m1.clone(), fork];
        assert_eq!(base_of(&heads, &mains, &head, &main), Some(id(&m1)));
    }

    fn base_of(h: &[Object], m: &[Object], head: &Object, main: &Object) -> Option<String> {
        merge_base(&nodes(h), &nodes(m), &id(head), &id(main))
    }

    #[test]
    fn walks_merges_from_main() {
        // The branch merged main in: main is reachable through the second parent.
        let root = commit(TREE, &[], 1);
        let side = commit(TREE, &[&id(&root)], 2);
        let main = commit(TREE, &[&id(&root)], 3);
        let merge = commit(TREE, &[&id(&side), &id(&main)], 4);
        let all = [root, side, main.clone(), merge.clone()];
        assert!(matches!(
            base(&nodes(&all), &id(&merge), &id(&main)),
            Base::OnMain { .. }
        ));
    }

    #[test]
    fn builds_the_commit_from_the_lease() {
        let c = landing_commit(&lease(), TREE, None).unwrap();
        let want = format!(
            "tree {TREE}\nparent {MAIN_SHA}\nauthor Claude <noreply@anthropic.com> 1764464400 +0000\n\
             committer {COMMITTER_NAME} <{COMMITTER_EMAIL}> 1764464400 +0000\n\nforge: a change (!1)\n\nApproved-by: Jim\n"
        );
        assert_eq!(String::from_utf8(c.data.clone()).unwrap(), want);
        // Same lease, same bytes.
        assert_eq!(landing_commit(&lease(), TREE, None).unwrap(), c);
        let mut bad = lease();
        bad.author_date = "yesterday".into();
        assert!(landing_commit(&bad, TREE, None).is_err());
        assert!(landing_commit(&lease(), "abc", None).is_err());
    }

    /// Signed, the commit is the same one with a `gpgsig` header, so a
    /// retried lease still gives one SHA and GitHub's API can make it.
    #[test]
    fn a_signed_landing_is_the_same_commit_with_a_signature() {
        let key = Signer::from_seed(&[7; 32]);
        let plain = landing_commit(&lease(), TREE, None).unwrap();
        let signed = landing_commit(&lease(), TREE, Some(&key)).unwrap();
        let again = landing_commit(&lease(), TREE, Some(&key)).unwrap();
        assert_eq!(signed, again);
        assert_ne!(id(&signed), id(&plain));
        let (_, body) = crate::github_api::commit_body(&signed.data).unwrap();
        let signature = body["signature"].as_str().unwrap();
        assert_eq!(
            forge_commit::with_signature(&plain.data, signature),
            Some(signed.data)
        );
    }

    /// The commit matches `git commit-tree` byte for byte. Skipped where git
    /// isn't installed.
    #[test]
    fn git_makes_the_same_commit() {
        use std::process::Command;
        if Command::new("git").arg("--version").output().is_err() {
            return;
        }
        let c = landing_commit(&lease(), TREE, None).unwrap();
        let dir = std::env::temp_dir().join(format!("jimhillr-land-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(&dir)
                .status()
                .unwrap()
                .success()
        );
        let out = Command::new("git")
            .args(["hash-object", "-t", "commit", "--literally", "--stdin"])
            .current_dir(&dir)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                use std::io::Write;
                child.stdin.take().unwrap().write_all(&c.data)?;
                child.wait_with_output()
            })
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), id(&c));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn report(lines: &[&str]) -> Result<Report, WireError> {
        let mut out: Vec<u8> = lines
            .iter()
            .flat_map(|l| crate::wire::pkt_line(l.as_bytes()).unwrap())
            .collect();
        out.extend_from_slice(crate::wire::FLUSH);
        parse_report(&out)
    }

    #[test]
    fn the_branch_moves_from_the_approved_head_to_the_landing_commit() {
        let mut l = lease();
        let new = "2222222222222222222222222222222222222222";
        assert_eq!(branch_update(&l, "github", new), None, "no branch named");
        l.branches.insert("github".into(), "claude/fix-it".into());
        let u = branch_update(&l, "github", new).unwrap();
        assert_eq!(u.name, "refs/heads/claude/fix-it");
        assert_eq!(hex(&u.old), l.head_sha);
        assert_eq!(hex(&u.new), new);
        assert_eq!(branch_update(&l, "gitlab", new), None, "other forge");
        l.branches.insert("github".into(), "main".into());
        assert_eq!(branch_update(&l, "github", new), None, "never main");
    }

    #[test]
    fn main_taken_in_an_atomic_push_is_a_landing_even_if_the_branch_was_not() {
        let new = "2222222222222222222222222222222222222222";
        let u = update(MAIN_SHA, new).unwrap();
        // An atomic forge refuses both; the glue then pushes main alone.
        let both = report(&[
            "unpack ok\n",
            "ng refs/heads/main atomic push failure\n",
            "ng refs/heads/claude/x stale info\n",
        ]);
        assert_ne!(outcome(&both, &u), Outcome::Landed);
        // A forge that took main but not the branch still landed.
        let main_only = report(&[
            "unpack ok\n",
            "ok refs/heads/main\n",
            "ng refs/heads/claude/x stale info\n",
        ]);
        assert_eq!(outcome(&main_only, &u), Outcome::Landed);
    }

    #[test]
    fn reads_outcomes() {
        let u = update(MAIN_SHA, TREE).unwrap();
        assert_eq!(
            outcome(&report(&["unpack ok\n", "ok refs/heads/main\n"]), &u),
            Outcome::Landed
        );
        for (lines, want) in [
            (
                vec!["unpack ok\n", "ng refs/heads/main fetch first\n"],
                "diverged",
            ),
            (
                vec!["unpack ok\n", "ng refs/heads/main non-fast-forward\n"],
                "diverged",
            ),
            (
                vec!["unpack ok\n", "ng refs/heads/main stale info\n"],
                "diverged",
            ),
            (
                vec![
                    "unpack ok\n",
                    "ng refs/heads/main missing necessary objects\n",
                ],
                "missing",
            ),
            (
                vec![
                    "unpack index-pack abnormal exit\n",
                    "ng refs/heads/main unpacker error\n",
                ],
                "missing",
            ),
            (
                vec![
                    "unpack ok\n",
                    "ng refs/heads/main protected branch hook declined\n",
                ],
                "refused",
            ),
            (vec!["unpack ok\n"], "failed"),
        ] {
            let got = match outcome(&report(&lines), &u) {
                Outcome::Landed => "landed",
                Outcome::Missing(_) => "missing",
                Outcome::Diverged(_) => "diverged",
                Outcome::Refused(_) => "refused",
                Outcome::Failed(_) => "failed",
                Outcome::Withdrawn(_) | Outcome::Unasked(_) => "never an answer to a push",
            };
            assert_eq!(got, want, "{lines:?}");
        }
        let refused = parse_report(b"ERR branch deletion is not allowed\n");
        assert!(matches!(outcome(&refused, &u), Outcome::Failed(_)));
    }

    #[test]
    fn objects_are_deduplicated_commit_first() {
        let c = commit(TREE, &[], 1);
        let t = Object {
            kind: Kind::Tree,
            data: vec![],
        };
        let all = objects(c.clone(), vec![t.clone(), c.clone(), t.clone()]);
        assert_eq!(all, vec![c, t]);
    }

    #[test]
    fn reads_main_before_pushing() {
        assert_eq!(before_push(Some("c1"), "m0", "c1"), Some(Outcome::Landed));
        // A stale or moved main is left to the forge's own compare-and-swap.
        assert_eq!(before_push(Some("x"), "m0", "c1"), None);
        assert_eq!(before_push(Some("m0"), "m0", "c1"), None);
        assert_eq!(before_push(None, "m0", "c1"), None);
    }

    #[test]
    fn summaries() {
        let l = lease();
        let both = vec!["github".to_string(), "gitlab".to_string()];
        let r = summary(&l, "c1".into(), both.clone(), &[]).unwrap();
        assert_eq!(
            (r.new_sha.as_deref(), r.forges, r.error),
            (Some("c1"), both, None)
        );
        // One forge down: report the other; the ledger catches the first up.
        let r = summary(&l, "c1".into(), vec!["gitlab".into()], &[]).unwrap();
        assert_eq!(r.forges, ["gitlab"]);
        // Nothing landed: no report, the lease runs out.
        assert!(summary(&l, "c1".into(), vec![], &[]).is_none());
        // Diverged: a stop, with what did land.
        let r = summary(
            &l,
            "c1".into(),
            vec!["gitlab".into()],
            &["github (fetch first)".into()],
        )
        .unwrap();
        assert_eq!(r.new_sha.as_deref(), Some("c1"));
        assert!(r.error.unwrap().starts_with("diverged: github"));
        let r = summary(&l, "c1".into(), vec![], &["github (stale info)".into()]).unwrap();
        assert_eq!(r.new_sha, None);
    }

    #[test]
    fn basic_auth_is_base64() {
        assert_eq!(
            basic_auth("Aladdin", "open sesame"),
            "Basic QWxhZGRpbjpvcGVuIHNlc2FtZQ=="
        );
        assert_eq!(basic_auth("a", "b"), "Basic YTpi");
        assert_eq!(basic_auth("ab", "c"), "Basic YWI6Yw==");
        assert_eq!(basic_auth("ab", "cd"), "Basic YWI6Y2Q=");
    }

    #[test]
    fn updates_name_main() {
        let u = update(MAIN_SHA, TREE).unwrap();
        assert_eq!(u.name, MAIN);
        assert_eq!(hex(&u.old), MAIN_SHA);
        assert!(update("main", TREE).is_err());
    }
}
