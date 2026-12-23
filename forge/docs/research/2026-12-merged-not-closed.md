# Merged, not closed: how gate-landed changes can show as merged (2026-12-05)

> 2026-12-20: option A, for both forges and turned on, is proposed in
> [forge decision 0018](../decisions/0018-gate-landed-changes-show-merged.md).
> It also adds the GitLab MR branch and the CI skips this note left for
> later. The trial is [show-merged-trial](../../issues/show-merged-trial.md).
>
> 2026-12-23: GitHub didn't count a branch moved onto main *after* main
> moved (#1916 stayed Closed), so the gate now moves the branch first and
> main second ([amendment](../decisions/0018-gate-landed-changes-show-merged.md#amendment-on-github-the-branch-moves-before-main-2026-12-23)).

Jim asked that pull requests the gate lands show **Merged** instead of
**Closed** on both GitHub and GitLab. Today the gate
([forge decision 0007](../decisions/0007-gate-pushes-to-both-forges.md),
[`forge/merger`](../../merger/README.md)) builds its own squash commit,
pushes it to main on both forges, then comments and closes the pull
request. A forge only says "merged" when it did the merge or when it can
see the pull request's head commit on the target branch. The squash commit
is a new commit, so neither forge connects it to the pull request.

It matters beyond looks: pane's Acknowledge page finds what Jim has to read
with GitHub's `is:pr is:merged` search
([`pane/model/src/acks.rs`](../../../pane/model/src/acks.rs)), so every
gate-landed pull request is missing from it today.

## How each forge decides "merged"

- **GitHub** marks a pull request merged when its head commit becomes
  reachable from the base branch through a push, as when someone
  fast-forwards main to the branch by hand. GitHub's docs don't spell this
  out (the [merge docs](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/merging-a-pull-request)
  only cover the merge button), so it needs a trial before we rely on it.
- **GitLab** marks a merge request merged when all its commits are in the
  target branch, however they got there
  ([gitlab#436061](https://gitlab.com/gitlab-org/gitlab/-/issues/436061),
  [gitlab#24206](https://gitlab.com/gitlab-org/gitlab/-/work_items/24206)).

Either way, the head commit has to end up on main.

## Options

| Option | Same SHA on both forges | Main history | Cost | Verdict |
| --- | --- | --- | --- | --- |
| A. Move the branch to the landing commit in the same atomic push as main | Yes | Unchanged: one gate commit per change | $0, no extra request | **Chosen**, behind `SHOW_MERGED` |
| B. Landing commit with the head as a second parent (a merge commit) | Yes | Every branch commit lands on main, without trailers | $0, but branch objects must reach both forges | No |
| C. Let the change's forge merge it (merge API), then copy that commit to the other forge | Yes, after copying | Forge-made commits, the forge's committer and dates | $0 | No: undoes decision 0007's gate-built, deterministic commit |
| D. Keep closing, add a `landed` label | Not affected | Unchanged | $0 | Fallback only: the state still says Closed |

### A. Move the branch with main (chosen)

The gate already pushes with git's receive-pack, naming the old value of
every ref it moves. On the change's own forge it now sends two updates in
one request with git's `atomic` capability:

1. `refs/heads/main`: old main to the landing commit (as today).
2. `refs/heads/<source branch>`: the approved head to the landing commit.

The landing commit's tree is exactly what was approved, so the branch ends
with the same files. The forge then finds the pull request's head on main
and marks it merged, by the gate's identity, with `merge_commit_sha` the
landing commit. The other forge gets the same commit on main, as today.

Safety:

- **Atomic**: the forge takes both updates or neither. If anything is
  refused (the author pushed again after the approval, the branch was
  deleted, the forge doesn't support `atomic`), the gate pushes main alone,
  exactly as before, and the pull request is closed as before. Only main's
  own answer to that plain push can stop the gate, never the branch's.
- A failed request (timeout) is not retried at once: the next run reads
  main first, as for any push.
- Only a branch in this repository is moved, never a fork's, and never
  `main`.
- The closing minute reads the pull request before closing it: a merged
  one gets the note and no close (a merged pull request can't be closed).
- Rulesets cover only the default branch, so the gate App's
  `contents: write` token can move a source branch.

Side effects to watch in the trial:

- The timeline shows `jimhillr-gate force-pushed the branch`, then the
  merge. That is accurate: the branch now holds the commit that landed.
- GitHub may send a `pull_request` `synchronize` event for the new head and
  start pull request workflows on a pull request that is already merged.
  Actions minutes are free on this public repository; if the runs show up,
  a one-line `if:` on the gate-committed head skips them.
- Dependabot stops updating a branch someone else pushed to, which doesn't
  matter once it is merged.
- `Pull request closed cleanup` still runs, since a merge is a close.

### GitLab MRs: same mechanism, later

New changes go to GitHub, so the first step covers GitHub only. On GitLab
the same two-ref push would also start a branch pipeline for the moved
branch, which costs GitLab CI minutes. Before turning it on for MRs, either
send the branch update as a second push with the `ci.skip` push option
(not atomic, so a failure leaves main landed and the MR closed as today) or
add a `.gitlab-ci.yml` workflow rule that skips branch pipelines whose head
is a gate commit. That waits on GitLab CI coming back from its temporary
pause (queued item 2, moving forge-ci's config into the monorepo).

## What the code does now

In the pull request that adds this note (`forge/merger`):

- The GitHub read records each pull request's source branch when it is in
  this repository (`hub::same_repo_branch`), and the lease carries it
  (`Lease::branches`).
- With `SHOW_MERGED = "1"`, the landing push to GitHub moves main and the
  branch atomically (`land::branch_update`, `wire::push_request`'s `atomic`
  capability), falling back to main alone.
- The closing minute skips the close for a merged pull request
  (`hub::is_merged`).
- `SHOW_MERGED` ships as `"0"`. Nothing changes until it is turned on.

## Trial and rollback

1. A one-line pull request sets `SHOW_MERGED = "1"`, which Jim approves.
2. The next GitHub landing should show **Merged** by `jimhillr-gate[bot]`,
   with `merged_at` set and `merge_commit_sha` equal to the main commit on
   both forges. Check the merger's log for `took main and ... together`.
3. Check the pull request's Actions runs after the merge, and add the skip
   above if any started.
4. If GitHub refuses the two-ref push, or shows the pull request open,
   setting `"0"` again restores today's behaviour. Nothing else depends on
   it.

## Cost at scale

| | Now (about 20 landings a day) | 5x the projects | 100x the projects |
| --- | --- | --- | --- |
| Money | $0 | $0 | $0 |
| Tightest free limit | Workers Free 50 subrequests a run: +1 read per closed pull request, at most 3 more a run | Same per run | Same per run; closing more pull requests a day only takes more closing minutes |
| Actions minutes | 0, or one pull request CI run per landing if `synchronize` fires (free on a public repository) | Same per landing | Same per landing |
| Claude Code effort | This change, about one thread-hour; the trial and GitLab phase about one more | No change | No change |

## Downsides

- GitHub's "merged by push" behaviour isn't documented, so it could change.
  The fallback is today's close, and pane would miss those pull requests
  again.
- The gate now writes source branches as well as main. It only ever moves a
  branch from the approved head to a commit with the same tree.
- A second identity in the merge timeline: the force-push and the merge
  both show `jimhillr-gate`, which reads as the gate taking over the branch.
