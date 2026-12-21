//! Stacked pull requests (forge decision 0011): a branch built on another
//! open change's branch, each targeting main.
//!
//! Pure. Two jobs, both from the head's history the landing already
//! fetches (commits only), so a stack costs no extra reads:
//!
//! - [`stacked_on`] finds the open changes below a head: other open heads
//!   in its history above main. The coordinator holds the head until they
//!   land, so a stack lands bottom first whatever order it was approved in.
//! - [`stack_base`] picks the merge base for a head whose lower change
//!   already landed. The gate squashes, so main has the lower change's
//!   tree but not its commits, and the newest commit both histories share
//!   is the stack's old fork point: merging from there sees the lower
//!   change's lines twice. The lower change's head is a better base: its
//!   changes are all in main already (the gate landed them), so from it
//!   the head brings only its own changes. No agent has to merge main
//!   into the branch, so its checks and approvals stand.

use crate::land::Node;
use std::collections::{HashMap, HashSet};

/// Each fetched commit's parents, by ID.
fn graph(commits: &[Node]) -> HashMap<String, Vec<String>> {
    commits
        .iter()
        .map(|n| (n.id.clone(), n.header.parents.clone()))
        .collect()
}

/// Every fetched commit reachable from `start`, `start` included, without
/// walking past a commit in `stops`.
fn reach(g: &HashMap<String, Vec<String>>, start: &str, stops: &HashSet<&str>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = vec![];
    let mut todo = vec![start.to_string()];
    while let Some(id) = todo.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        if id != start && stops.contains(id.as_str()) {
            continue;
        }
        if let Some(parents) = g.get(&id) {
            todo.extend(parents.iter().cloned());
            out.push(id);
        }
    }
    out
}

/// The open changes `head` is stacked on: heads in `open` (other open
/// pull requests and MRs into main, not yet landed) found in its history,
/// walking down to `main` or a change the gate already landed (`landed`).
/// Sorted, so the same history always gives the same answer.
#[must_use]
pub fn stacked_on(
    commits: &[Node],
    head: &str,
    main: &str,
    open: &[String],
    landed: &[String],
) -> Vec<String> {
    let g = graph(commits);
    let stops: HashSet<&str> = landed.iter().map(String::as_str).chain([main]).collect();
    let mut out: Vec<String> = reach(&g, head, &stops)
        .into_iter()
        .filter(|id| id != head && open.contains(id))
        .collect();
    out.sort();
    out
}

/// The merge base for `head`: the newest of `shared` (the newest commit
/// both histories share, when the fetch found one) and the landed heads in
/// its history. `landed` holds (head, the main commit it became), and
/// `commits` both histories. A landed head whose main commit is already in
/// `shared`'s history adds nothing (the branch merged main since), so
/// `shared` is kept; otherwise the newest such head wins, newest meaning
/// no other one has it in its history. `None` when there is no candidate.
#[must_use]
pub fn stack_base(
    commits: &[Node],
    head: &str,
    shared: Option<&str>,
    landed: &[(String, String)],
) -> Option<String> {
    let g = graph(commits);
    let none = HashSet::new();
    let history: HashSet<String> = reach(&g, head, &none).into_iter().collect();
    let in_shared: HashSet<String> = shared
        .map(|s| {
            reach(&g, s, &none)
                .into_iter()
                .chain([s.to_string()])
                .collect()
        })
        .unwrap_or_default();
    let heads: Vec<String> = landed
        .iter()
        .filter(|(h, sha)| h != head && history.contains(h) && !in_shared.contains(sha))
        .map(|(h, _)| h.clone())
        .collect();
    let mut below: HashSet<String> = HashSet::new();
    for h in &heads {
        below.extend(reach(&g, h, &none).into_iter().skip(1));
    }
    heads
        .into_iter()
        .find(|h| !below.contains(h))
        .or_else(|| shared.map(str::to_string))
}

/// What a stacked change is told, once per head, while it waits for the
/// changes below it (`lower`, their references).
#[must_use]
pub fn stacked_note(lower: &[String]) -> String {
    let list = lower.join(", ");
    format!(
        "**This change is stacked on {list}, so the gate lands it right after \
         {}.**\n\n\
         Its branch has their commits, and a stack lands bottom first, \
         whatever order it was approved in. Your approval here stands: once \
         the change below lands, this one lands against it with no update or \
         new CI run. To land this one now with the changes below it inside, \
         a reviewer (Jim) adds the `merge-next` label here, and the gate then \
         closes {list} as landed with it.\n\n\
         ---\n_Generated by the jimhillr-gate coordinator_",
        if lower.len() == 1 { "it" } else { "they do" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::nodes;
    use crate::wire::{Kind, Object, hex};

    const TREE: &str = "d2af11f7adf3b490a0b55100b9d931094e57ad55";

    fn commit(parents: &[&str], n: u32) -> Object {
        let parents = parents
            .iter()
            .map(|p| ["parent ", p, "\n"].concat())
            .collect::<String>();
        let s = format!(
            "tree {TREE}\n{parents}author A <a@b> {n} +0000\ncommitter A <a@b> {n} +0000\n\nc{n}\n"
        );
        Object {
            kind: Kind::Commit,
            data: s.into_bytes(),
        }
    }

    fn id(o: &Object) -> String {
        hex(&o.id())
    }

    /// main m0; lower branch a1-a2 on m0; upper b1 on a2; another open
    /// change elsewhere.
    fn stack() -> (Vec<Object>, [String; 4]) {
        let m0 = commit(&[], 0);
        let a1 = commit(&[&id(&m0)], 1);
        let a2 = commit(&[&id(&a1)], 2);
        let b1 = commit(&[&id(&a2)], 3);
        let ids = [id(&m0), id(&a1), id(&a2), id(&b1)];
        (vec![m0, a1, a2, b1], ids)
    }

    #[test]
    fn an_open_lower_head_in_the_history_is_a_stack() {
        let (c, [m0, a1, a2, b1]) = stack();
        let open = vec![a2.clone(), b1.clone(), "f".repeat(40)];
        assert_eq!(
            stacked_on(&nodes(&c), &b1, &m0, &open, &[]),
            vec![a2.clone()]
        );
        // The lower change itself stands alone.
        assert!(stacked_on(&nodes(&c), &a2, &m0, &open, &[]).is_empty());
        // A commit below main never counts, even if something names it.
        assert!(stacked_on(&nodes(&c), &b1, &a1, std::slice::from_ref(&m0), &[]).is_empty());
    }

    #[test]
    fn a_landed_lower_change_no_longer_holds_the_upper_one() {
        let (c, [m0, a1, a2, b1]) = stack();
        // a1 was its own pull request and landed; a2 is still open.
        let open = vec![a2.clone(), b1.clone()];
        assert_eq!(
            stacked_on(&nodes(&c), &b1, &m0, &open, std::slice::from_ref(&a1)),
            vec![a2.clone()]
        );
        // Once a2 has landed too, nothing holds b1, and a stale open entry
        // below a landed head is never reached.
        assert!(stacked_on(&nodes(&c), &b1, &m0, std::slice::from_ref(&a1), &[a2]).is_empty());
    }

    #[test]
    fn the_landed_lower_head_is_the_base_not_the_old_fork_point() {
        let (c, [m0, a1, a2, b1]) = stack();
        let l = |h: &str| (h.to_string(), "9".repeat(40));
        assert_eq!(
            stack_base(&nodes(&c), &b1, Some(&m0), &[l(&a1), l(&a2)]),
            Some(a2.clone())
        );
        assert_eq!(stack_base(&nodes(&c), &b1, None, &[l(&a1)]), Some(a1));
        // No landed head in the history: the shared commit, as before.
        assert_eq!(
            stack_base(&nodes(&c), &b1, Some(&m0), &[l(&"e".repeat(40))]),
            Some(m0.clone())
        );
        assert_eq!(stack_base(&nodes(&c), &b1, None, &[]), None);
    }

    #[test]
    fn a_branch_that_merged_main_after_the_landing_keeps_the_shared_base() {
        // a2 landed as main commit m1 (a squash on m0); then the upper
        // branch merged main in.
        let (mut c, [m0, _a1, a2, b1]) = stack();
        let m1 = commit(&[&m0], 9);
        let merged = commit(&[&b1, &id(&m1)], 10);
        let (m1_id, top) = (id(&m1), id(&merged));
        c.extend([m1, merged]);
        let landed = [(a2.clone(), m1_id.clone())];
        assert_eq!(
            stack_base(&nodes(&c), &top, Some(&m1_id), &landed),
            Some(m1_id.clone())
        );
        // Merged before the landing (main at m0): the landed head wins.
        assert_eq!(stack_base(&nodes(&c), &top, Some(&m0), &landed), Some(a2));
    }
}
