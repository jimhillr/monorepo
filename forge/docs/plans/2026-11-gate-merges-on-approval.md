# Plan: Jim approves, the gate merges

Jim, 2026-11-28: "I want humans job to be approving PRs not merging them. Basically I can approve the PR and it's changes, but our processes should be the thing actually verifying all checks are done and it can merge." He chose this plan over tapping GitLab's "Set to auto-merge" himself.

This plan extends [decision 0001](../decisions/0001-provider-agnostic-processes.md) point 2 (the gate "merges on the primary") and [phase 2](../issues/forge-phase-2-gate-deployed.md). It doesn't change any accepted decision.

## Why GitLab can't do it alone

- On GitLab Free, approvals don't block merges. Required approvals are a paid feature, so GitLab's own auto-merge would merge a green MR that nobody approved.
- Auto-merge, like a merge, needs merge rights on `main`. Only Jim (Maintainer) has them, and the agent's token is Developer on purpose (conformance cases 1 and 2).

So the rule "approved by a reviewer, and every check green" has to live in our process. That's the gate, which already counts approvals the same way (forge patch 0006, `forge/gate`).

## The flow

1. An agent opens an MR and keeps it green. It never merges.
2. Jim reviews it and taps **Approve** in GitLab. That's his only step.
3. The gate gets the approval from the MR webhook, or from its 5-minute poll if the webhook is missed.
4. The gate checks every condition below against the MR's current head commit.
5. If all of them pass, the gate merges with `PUT /projects/:id/merge_requests/:iid/merge`, passing `sha=<head>` and `squash=true`. If the head moved since the checks ran, GitLab refuses the merge, so nothing unchecked lands.
6. If the MR is behind `main` (fast-forward only, decision 0001 point 7), the gate rebases it first, waits for the new pipeline, and goes back to step 4.
7. After the merge, the gate pushes `main` to the mirrors (phase 3) and records the merge in D1 for pane's acknowledgement queue.

## Conditions the gate checks before it merges

- The approval counts under `reviewers.toml`: the reviewer holds every role the changed paths need, it's their latest approve or unapprove, and machine accounts never count.
- **The approval covers this content.** An approval counts for the head commit it was given on. A rebase the gate made itself keeps the approval only if the MR's diff is unchanged (the same `git patch-id`). Any other new commit drops it, and Jim approves again.
- The pipeline for the head commit succeeded. Every required job passed, including `jimhillr-gate`, ci, the scans and the drift check. Skipped or manual required jobs count as not passed.
- The MR is not a draft, has no unresolved threads, and has no `do-not-merge` label.
- Nothing in [unblock levels](../roadmap.md) forbids it. For example, on GitLab level 1 the gate merges only MRs whose every file is docs, plans or issue files, and otherwise leaves the MR for later with a comment.
- The gate is inside its write budget (`gate_writes_per_hour`) and has no `stops` row from a rate-limit response.

If any condition fails, the gate doesn't merge. It sets the `jimhillr/gate` status to say which condition failed, and checks again on the next event or poll.

## Credentials

- A new GitLab project access token, `forge-gate-merge`, with the **Maintainer** role and the `api` scope. Only the deployed gate Worker holds it, as a Wrangler secret. It's never a CI variable, never on an agent's machine, and never in git or tf state (secrets rule).
- GitLab Free can't limit a Maintainer token to merges only, so the Worker's code is the limit: it calls merge and rebase, and nothing else that writes to `main`. Conformance case 13 (below) proves it.
- Creating it is a credential change, so Jim approves it under decision 0010, along with the gate deploy itself. It goes in `standards/docs/secret-rotation.md` with a 365-day expiry.
- On GitHub the same role goes to the `jimhillr-gate` GitHub App, and on GitLab the token moves to the `jimhillr-gate` service account. On Forgejo it's the `jimhillr-gate` bot user ([decision 0005](../decisions/0005-machine-identities.md)).

## Conformance case 13: the gate merges only what it should

On the sandbox:

- A green MR with no approval stays open after two polls.
- A green MR approved on an older head commit, with a different diff now, stays open.
- A red MR with Jim's approval stays open.
- A green, approved MR merges within one poll, as one squashed `Title (!N)` commit.
- A green, approved MR that's behind `main` is rebased and then merged, without a second approval.

## Steps

1. Done here: this plan, plus the phase-2 issue [forge-phase-2-gate-merges-on-approval.md](../issues/forge-phase-2-gate-merges-on-approval.md).
2. Phase 0, local: add the merge and rebase calls and the patch-id rule to `forge/gate`, and run case 13 against the sandbox under `wrangler dev` with Jim's own sandbox merge for the positive cases. It merges nothing real.
3. Phase 2: Jim creates `forge-gate-merge` and approves the deploy. Then the gate merges on GitLab, first for docs-only MRs at level 1 and then for code at level 2.
4. Then retire the manual merge step: the forge user guide says "tap Approve", and pane's Approve page links to GitLab's approve button.

## Until then

Jim merges GitLab MRs by hand, or taps "Set to auto-merge" once "Pipelines must succeed" is on (Settings > Merge requests). Agents still never merge.

## Cost

$0 now. The gate runs on the Workers free tier (100k requests a day). At 5x it's still free, with about 150 MRs a day and a 5-minute poll, which is under 2k requests a day. At 100x it's about 15k MRs a day and around 100k requests a day, which needs Workers Paid at $5 a month.
