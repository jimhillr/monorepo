# forge decision 0018: Gate-landed changes show Merged, with the same SHAs and no second CI wait

- Status: Proposed. Accepted when Jim approves the PR that adds it.
- Date: 2026-12-20
- Deciders: Jim
- Asked by: Jim, 2026-12-20 17:39 UTC: "I know we had a todo to make it
  so a pr that gets merged by the gate shows as merged in GitHub and
  gitlab rather than closed. Is that possible?" Then 17:40 UTC, on the
  first idea (write the trailers on the branch, run CI again, then
  fast-forward main): "Wait shas aren't identical today? That is an
  absolutely critical requirement. But I don't want to have to wait for
  ci a second time."
- Research: [Merged, not closed](../research/2026-12-merged-not-closed.md)
  (2026-12-05), which built the mechanism below behind `SHOW_MERGED` and
  left it off.
- Related: forge [0007](0007-gate-pushes-to-both-forges.md) (the gate
  builds one landing commit and pushes the same bytes to both forges),
  [0011](0011-stacked-pull-requests.md), [0016](0016-signed-ci-results.md)
  and [0017](0017-the-gate-starts-the-run-it-trusts.md) (which run the
  gate trusts before main moves).

## Context

The gate lands a change by building its own commit (the approved tree on
top of main, with the `Approved-by:` audit trailers) and pushing that
commit to `main` on GitHub and GitLab. Both forges then hold the same
SHA: on 2026-12-20 17:45 UTC main was `f5e666d` on both. Then the gate
comments on the pull request or MR and closes it, so both forges show
**Closed**.

A forge shows a change **Merged** only when it merged it itself, or when
it sees the change's head commit on the target branch. The landing commit
is new, so neither forge links it to the change. It matters past looks:
pane's Acknowledge page finds what Jim has to read with GitHub's
`is:pr is:merged` search, so it misses every gate-landed pull request.

Jim's constraints:

1. Main's SHA stays identical on both forges. Not negotiable.
2. No second wait for CI after approval.
3. The gate stays the only writer of `main`, and the landing commit stays
   the gate-built commit with its trailers (decisions 0001 and 0007).

## Options considered

| Option | Same SHA on both forges | Second CI wait | Verdict |
| --- | --- | --- | --- |
| A. Move the change's branch to the landing commit in the same atomic push as main | Yes, unchanged | None | **Chosen** |
| B. Write the trailer commit on the branch, run CI on it, then fast-forward main | Yes | Yes, a full run after approval | Ruled out by Jim (17:40 UTC) |
| C. Same as B, but accept the earlier CI result because the tree is identical | Yes | None | Not needed: A gets Merged without any CI question |
| D. Landing commit as a merge commit whose second parent is the approved head | Yes | None | No: every branch commit (no trailers, agent-written messages) joins main's history, and both forges must already hold all of them |
| E. Let each forge's merge button or API merge it | No: each forge makes its own commit | None | No: breaks constraint 1 and decision 0007 |
| F. Keep closing; add a `landed` label | Unchanged | None | Fallback only: the state still says Closed |

Option C is worth spelling out, because Jim has said before that he
dislikes reusing checks across a rebase that changes content. Option A
reuses nothing new: the gate decides to land on exactly the evidence it
uses today, and moving the branch happens *after* that decision, in the
landing push itself. The branch move is not CI evidence for anything.

## Decision

1. **One atomic push per forge moves main and the change's branch
   together.** On the forge the change was opened on, the gate's landing
   push sends two ref updates with git's `atomic` capability: `main` from
   the old main to the landing commit (as today), and the change's source
   branch from the approved head to the same landing commit. The other
   forge gets main alone, as today. The forge then finds the change's
   head on main and marks it Merged, by the gate, with the landing commit
   as its merge commit.
2. **The landing commit doesn't change.** Same bytes, same trailers, same
   SHA on both forges, built exactly as decision 0007 says. Only the
   branch, which is about to be deleted anyway, now points at it.
3. **No new CI wait, and no reused result.** The gate lands on the same
   evidence as today: under decision 0007 the approved head's green
   checks, and once decision 0017 is built, the run it starts on the
   landing commit itself. To be explicit about trees: when main hasn't
   moved since the branch's base, the landing commit's tree is
   byte-for-byte the approved head's tree; when main has moved, the gate
   already merges the two trees path by path today, and that is what
   0017's run on the landing commit covers. This decision changes
   neither case.
4. **Safe fallback.** If a forge refuses the two-ref push (the author
   pushed after approval, the branch is gone, `atomic` unsupported), the
   gate pushes main alone and closes the change, exactly as today. Only
   main's own answer can stop a landing, never the branch's. Only a branch
   in this repository is moved, never a fork's and never `main`.
5. **No CI runs on the moved branch.** A branch moved onto main could
   start pull request CI on a change that has already landed:
   - GitLab: `.gitlab-ci.yml` skips any MR pipeline whose head commit
     carries the gate's `Approved-by:` trailer. An author can't use this
     to dodge CI: no pipeline means no green `checks` bridge, and the gate
     never lands without one.
   - GitHub: Pull Request CI skips every job, `CI result` included, when
     the pull request's head is main's own commit (head SHA equals base
     SHA). A skip there means no `CI result`, which never reads as a pass.
6. **Closing checks first.** The closing minute still posts the landing
   note, but reads the change first and skips the close when the forge
   already shows it merged (a merged change can't be closed).
7. **Both forges at once, behind one switch.** `SHOW_MERGED = "1"` in
   `forge/merger/wrangler.toml` turns it on for GitHub pull requests and
   GitLab MRs. `"0"` restores today's close with one line.

## Trial

GitHub doesn't document that a pushed head counts as merged (GitLab
does), so the first landings are the test
([to-do](../../issues/show-merged-trial.md)):

1. The next landing on each forge shows **Merged** by the gate, with the
   merge commit equal to main on both forges.
2. No Pull Request CI run or MR pipeline does work on the moved head.
3. Pane's Acknowledge page lists the landed pull request.

If a forge leaves the change open or closed instead, the fallback above
already closed it, so nothing breaks. Record what the forge did in the
research note and set `SHOW_MERGED = "0"` if it misbehaves.

### Amendment: on GitHub the branch moves before main (2026-12-23)

Asked for by: Jim, 2026-12-23 04:24 UTC: "i would like us to return to
the problem of PRs being labeled as closed even when they are merged."

What the trial found: since the gate writes GitHub through its REST API
([0019](0019-github-inside-its-documented-limits.md), #1811), the atomic
push became two ref calls, main first and the branch second. Every GitHub
landing since stayed Closed. Measured on #1916 (landed as `8295c84`) and
#1954 (`fbfcce1`): the gate App's `pull_request` `closed` webhook carried
the landing commit as the head and `merged: false`. So the branch did
move, and GitHub didn't count it: GitHub marks a pull request merged when
a push to its base brings in its head, not when the head moves onto a
commit the base already has.

So, on GitHub only:

1. The branch moves from the approved head to the landing commit first,
   then the gate reads the pull request (up to `HEAD_WAIT_READS`, 4, a
   second apart) until it shows that head, then main moves. Main's push
   now brings the pull request's head, and GitHub marks it merged.
2. If main doesn't take the commit (it moved, a rule refused it, no
   answer and main isn't there), the branch goes back to the approved
   head while it is still on the landing commit. The `Default` ruleset
   dismisses stale approvals on push, so after such a failure Jim may need
   to approve again; main moving between the gate's read and its write a
   second later is the only common cause, and then the change is rebuilt
   anyway.
3. GitHub goes first (it may refuse by its own rules), so the pull request
   shows merged once GitHub's main has the change, even if GitLab then
   fails and waits for a catch-up. The coordinator still keeps the change
   in its ledger until every forge's main has it; the split stays loud in
   the log as before.
4. The moved branch starts no CI: Pull Request CI and the other pull
   request workflows skip any event whose sender is `jimhillr-gate[bot]`.
   Only the gate's App sends as that bot, and it writes no branch except
   this one. A skipped `CI result` never reads as a pass (the gate needs
   `success`), so this can't be used to land unchecked work.
5. GitLab is unchanged: one atomic git push of main and the branch.

Cost at scale: $0 Now, at 5x and at 100x; up to 6 more GitHub reads and
writes per landing (2 of them only on failure), inside forge decision
0019's budget (`LEASE_WORST` 130). No CI minutes on the moved branch.
Claude Code effort: this PR and checking the next three landings.

## Cost at scale

| | Now (about 20 landings a day) | 5x the projects | 100x the projects |
| --- | --- | --- | --- |
| Money a month | $0 | $0 | $0 |
| Tightest free limit | Workers Free 50 subrequests a run: +1 read per closed change, at most 3 a run | Same per run | Same per run; more closing minutes a day |
| CI minutes | 0 when the skips work; at worst one near-empty run per landing (the diff to main is empty) | Same per landing | Same per landing |
| Claude Code effort | This PR, about one thread-hour, and the trial | No change | No change |

## Risk changes

End users: none. Nothing deployed changes; main gets the same commits.
The gate now also writes the source branch of a change it lands, only
from the approved head to the landing commit, and only in the same
atomic push as main.

## Downsides

- GitHub's "merged by push" behaviour is undocumented and could change.
  The fallback is today's close.
- The change's timeline shows the gate force-pushing the branch before
  the merge. That is accurate: the branch now holds what landed.
- A later push to a merged branch no longer has the approved head to
  build on; nobody should push to a landed branch anyway.
