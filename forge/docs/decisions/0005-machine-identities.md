# 0005. Three machine identities, the same on every forge

- Status: Accepted (Jim, decision card, 2026-11-29 03:07 UTC: "Accept, make GitHub Apps now")
- Date: 2026-11-29
- Deciders: Jim
- Asked by: Jim, 2026-11-29: "we should make it so that the agent commits are the same across forges. monorepo-agent should probably be jimhillr-agt. Then there is the jimhillr-reviewer which should probably be the user for doing the final merge right?" Then: "Is there a reason we wouldn't use a github app for jimhillr-agt as well? ... Using the user was the whole reason we got into this mess in the first place." And: "don't use the built in connectors and just do something else."
- Number: project-local, like the other forge decisions.
- Plan: [2026-11-machine-identities.md](../plans/2026-11-machine-identities.md)
- Related: forge [0001](0001-provider-agnostic-processes.md) (points 2, 6 and 7), the [gate merges on approval](../plans/2026-11-gate-merges-on-approval.md) plan and the merger in GitLab MR !50; secrets [0001](../../../secrets/docs/decisions/0001-secrets-domain.md) and its plan section 4.8 (agent sessions' credentials); repo decision 0014 (the reviewer account) and 0010 (credential second approval).

## Context

- GitHub suspended the `jimhillr-agt` **user** account on 2026-11-28. Every agent write, the Claude connection and the planned reviewer all hung off user accounts.
- GitHub's terms allow one free machine account per person. GitHub Apps aren't accounts, so they don't count toward it.
- On GitLab, agents write as a project access token bot (`monorepo-agent`, a `project_<id>_bot_<hash>` user). Its name and commits look nothing like GitHub's.
- The gate (forge 0001 point 2) merges with its own Maintainer token, so a third machine actor already exists, unnamed.
- Each actor had a different name on each host, so the history and the audit read differently depending on where you look. Main is mirrored byte for byte, so the git author line must be one string anyway.

## Decision

1. **Three machine identities, with the same name on every forge.** Jim is only ever the approver.

   | Identity | Does | Never does |
   | --- | --- | --- |
   | `jimhillr-agt` | Pushes `claude/*` branches, opens and updates MRs, comments, reads | Approves, merges, pushes main, changes settings |
   | `jimhillr-reviewer` | Approves only the MRs its written rules allow (decision 0014's rules) | Writes code, merges, approves its own or anything outside its rules |
   | `jimhillr-gate` | Posts the `jimhillr/gate` status, rebases, merges, pushes main to mirrors, writes the `Approved-by:` trailers | Approves, writes code on a branch |

   No identity can do another's job, so a merge always needs two separate keys: an approval (Jim's, or the reviewer's within its rules) and the gate's merge. A leaked agent key can't approve or merge, and a leaked gate key can't approve.

2. **How each forge holds them.**
   - **GitHub:** three GitHub Apps, owned by Jim's own account `jimhillr` and installed only on `jimhillr/monorepo`. No machine user accounts. They show as `jimhillr-agt[bot]`, `jimhillr-reviewer[bot]` and `jimhillr-gate[bot]`. The agent App is named `jimhillr-agt-app` (so `jimhillr-agt-app[bot]`) for now, because the suspended `jimhillr-agt` user still holds the name and can't be deleted until GitHub lifts the suspension (Jim, 2026-11-29). The identity is still `jimhillr-agt` everywhere else, including git authorship.
   - **GitLab.com:** three project service accounts in `jim.hill.r/monorepo` (Free since GitLab 18.11, up to 100 per top-level namespace, no seat). They replace the `monorepo-agent` project access token and the planned `forge-gate-merge` token. Roles: agt and reviewer Developer, gate Maintainer.
   - **Forgejo (ours):** three plain bot users made by the instance's own setup, with no human step.

3. **One git identity per role, independent of any forge.** Every agent commit is authored and committed as `jimhillr-agt <agt@jimhillr.com>`, and every commit the gate lands is committed as `jimhillr-gate <jimhillr-gate@jimhillr.com>` (the App's exact name, Jim, 2026-12-24, [decision 0022](0022-gate-signs-with-one-ssh-key.md)). The addresses need no mailbox. They never name a forge, so a mirror or a host change can't make the history read differently. The local `Co-Authored-By: Claude` trailer stays. Jim appears only in `Approved-by:` trailers (MR !50's rule, unchanged).

4. **No built-in forge connector for agents.** Claude cloud sessions don't use the GitHub connection to clone or write. A session holds one `JIMHILLR_AGENT_KEY` and swaps it at the secrets broker for a short-lived `jimhillr-agt` token for the host it needs (GitHub App installation token, 1 hour; GitLab service account token, revoked at session end). `chores creds` is git's credential helper and the token source for API calls, exactly as GitLab work runs today. A setup step clones the repo at session start. What the project loses is listed in the plan, section 6.

5. **Approvals are counted by the gate, not by each forge.** On GitHub the ruleset drops "required approvals" and requires the `jimhillr/gate` status with the `jimhillr-gate` App as its only allowed source, so no other identity can fake it. That matches GitLab Free, which has no required approvals, and means it doesn't matter whether GitHub counts an App's review. `reviewers.toml` lists the agt and gate identities on every host under `never`, and gives `jimhillr-reviewer` one narrow role, `auto-reviewer`, which covers only what decision 0014's rules allow and never a red, cost, credential or protected-path change.

6. **Keys stay out of reach.** The App private keys and the GitLab service account roots live only in the broker's Secrets Store (secrets 0001), never in git, state, an env var or an agent session. The gate and reviewer Workers sign their own short-lived tokens from keys held as their own Worker secrets until the broker is live. Making each App, and moving its key, is a credential change under decision 0010.

7. **Not a way around the suspension.** The Apps belong to Jim's own, unsuspended account, carry names that say plainly who they are, and run under the write budgets (5 threads, 20 new PRs a day, 150 writes an hour per identity, a full stop on any rate-limit answer) from their first call. The split into three is by job, not to multiply quota: the budgets apply per identity and the agt App carries all agent writes alone. Jim chose to make the GitHub Apps now, without waiting for GitHub's answer to the appeal (2026-11-29). Jim, 03:06 UTC: "I want to focus on getting the github apps up an running and the ability to push to both forges simultaneously so that we can get back to moving fast." The write budgets still apply per identity (plan section 8).

This amends forge 0001 point 6 ("one machine account per host") to "one agent identity per host, plus the reviewer and gate, each in the form the host allows for machines", and replaces the `jimhillr-automation` App in 0001's phase 2 with the reviewer and gate Apps.

## Consequences

- History, MR authorship and audit trailers read the same on GitHub, GitLab and Forgejo.
- No user account is left for GitHub to suspend. Losing the agt App stops agent writes but not approvals or merges, and the reverse.
- Agent writes to GitHub wait for the broker's agent-session phase (secrets phase 2). Until then GitHub stays a read-only mirror, as it is now.
- MR !50's merger switches from the `forge-gate-merge` project token to the `jimhillr-gate` service account's token and sets the gate identity as committer. Its `is_machine` list gains the new names. That's a follow-up to !50, not a change to it.
- The suspended `jimhillr-agt` user account is no longer needed for anything. Whether to keep appealing is Jim's call.

## Cost at scale

$0 now, at 5x and at 100x projects. GitHub Apps and GitLab service accounts are free and their number doesn't grow with projects (three identities total). The broker's extra mints fit Workers Free: about 1 mint per session per hour, under 5,000 requests a day even at 100x. Build effort is about 4 to 6 thread days, spread over the phases in the plan.

## Downsides

- Agents can't write to GitHub until the broker exists. That's already true while the user account is suspended.
- The broker becomes a hard dependency for every agent session, so its outage stops agent writes on every host (fail closed, which is safe).
- GitLab service account tokens can't be shorter than a day, so a leaked one is open until the session-end revoke. The broker logs and pages on unusual use.
- Some built-in Claude features go away (plan section 6): the repository setting's automatic clone, the built-in GitHub PR tools and PR activity notifications.
- GitLab's docs don't say whether project service accounts work in a personal namespace. The runbook's first step settles it, and the fallback is project access tokens with the same names.
