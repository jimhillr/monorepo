# Plan: machine identities for every forge

- Date: 2026-11-29
- Requested by: Jim
- Decision: [0005](../decisions/0005-machine-identities.md)
- Status: design. Nothing here is built yet. Jim, 2026-11-29: "Let's finish the design and then open human issues to set up the app per the design."

## 1. The three identities

| | `jimhillr-agt` | `jimhillr-reviewer` | `jimhillr-gate` |
| --- | --- | --- | --- |
| Job | Author code, open and update MRs | Approve what decision 0014's rules allow | Status, rebase, merge, mirror, audit trailers |
| Git author/committer | `jimhillr-agt <agt@jimhillr.com>` | makes no commits | committer `jimhillr-gate <gate@jimhillr.com>` |
| Held by | Agent sessions, through secret management | The reviewer Worker (`forge/reviewer`, phase 4) | The gate Worker (`forge/merger` today, `forge/gate` later) |
| Counts as an approver | Never | Only for the `auto-reviewer` role | Never |
| Can merge | No | No | Yes, and nothing else can |

Jim approves. Jim never authors, commits or merges agent work, and agents never hold Jim's token (MR !50's AGENTS.md rule).

The commit addresses are on `jimhillr.com`, which we own, so they stay ours whichever forge we use. They need no mailbox. If a forge ever needs to verify one, Cloudflare Email Routing can forward it for $0.

## 2. Per forge

### 2.1 GitHub: three Apps

**Name for now:** the agent App is `jimhillr-agt-app`, made by Jim on 2026-11-29, because GitHub App names share a namespace with user names and the suspended `jimhillr-agt` user still holds that one. Rename the App to `jimhillr-agt` once GitHub lifts the suspension and the user is deleted. Nothing checks the App's slug: secret management uses its App ID, and git authorship stays `jimhillr-agt <agt@jimhillr.com>`.

Owned by Jim's personal account `jimhillr`, private, installed on `jimhillr/monorepo` only.

| App | Repository permissions | Events |
| --- | --- | --- |
| `jimhillr-agt` | Contents write, Pull requests write, Issues write, Checks read, Commit statuses read, Actions read, Metadata read. **No** Administration, Workflows, Secrets or Environments. | none |
| `jimhillr-reviewer` | Pull requests write, Contents read, Checks read, Commit statuses read, Metadata read | none (the Worker polls) |
| `jimhillr-gate` | Contents write, Pull requests write, Commit statuses write, Checks write, Metadata read | Pull request, Pull request review, Check suite, Status, to the gate's webhook URL |

- **Agents can't change CI.** No Workflows permission, so a push that edits `.github/workflows/` is refused for the agt App. CI changes come through the generated files and decision 0004's flow: `chores forge render` writes them, and the gate (which has Contents write but runs only main's code) lands them after Jim's review. If that turns out to need the Workflows permission on the gate App, it's added there only.
- **Ruleset changes** (in `infra/src/stacks/github.rs`, decision 0007, applied by `infra-apply` as a credential change): main requires the `jimhillr/gate` status with the `jimhillr-gate` App as its expected source, plus CI. "Required approvals" goes to 0. Only the gate App is on main's bypass list for the fast-forward push. Force pushes and deletion of main stay blocked for everyone.
- **Bot commit identity.** The App's own `jimhillr-agt[bot]` noreply address isn't used for authorship (section 1), so GitHub shows the author unlinked but the push and PR as `jimhillr-agt[bot]`. That's the cost of one identity across forges, and it's fine.
- **Created by manifest.** Each App is made from a manifest link an agent prepares (`chores forge app-manifest <name>`): Jim opens it, checks the name and permissions, and taps Create, then Install. Before secret management exists, Jim generates the private key and pastes it once into the holding Worker's secret. Once secret management exists, the manifest's redirect goes to secret management, which exchanges the code and stores the key straight into Secrets Store, so nobody sees it (like Infra Mint, decision 0011).

### 2.2 GitLab.com: three project service accounts

In `jim.hill.r/monorepo`, made by Jim (Owner) under Settings > Service accounts. Copies on `jim.hill.r/forge-sandbox` come later, with conformance case 14, so the first human task touches one project only.

| Account | Role | Token | Held by |
| --- | --- | --- | --- |
| `jimhillr-agt` | Developer | Interim: a 30-day token, scopes `api` and `write_repository`, in the cloud environment as `GITLAB_MONOREPO_TOKEN`. Later: minted per session by secret management. | Agent sessions |
| `jimhillr-reviewer` | Developer (enough to approve on Free) | Minted by secret management, or a Worker secret before it exists. Made only when the reviewer is built (phase 4). | Reviewer Worker |
| `jimhillr-gate` | Maintainer | 365-day token, scope `api`, as `MERGE_TOKEN` on `jimhillr-forge-merger` (replaces `forge-gate-merge`) | Gate Worker |

- The `monorepo-agent` project access token is revoked once `jimhillr-agt` works (it also leaked on 2026-11-28).
- Service accounts don't use a seat. Personal namespaces are outside the Free five-user limit, so these don't count against it either.
- **Settled by the first step of the runbook:** whether project service accounts are offered in a personal namespace project (the Settings menu shows them or it doesn't), whether we can set the username (GitLab may prefix it), and the API that creates a token for a service account. If project service accounts aren't offered there, the fallback is three project access tokens named the same, which is what `monorepo-agent` is today. The design doesn't change, only the account type.

### 2.3 Forgejo (self-hosted, phase 3)

The instance's first-boot script (`forge/forgejo/`, phase 3) runs `forgejo admin user create` for the three bot users with random passwords it throws away, and adds them to the repo with write (agt, reviewer) and admin-for-merge (gate) rights. Tokens are made through the admin API by secret management per session and deleted at session end. No human step, because it's our instance.

## 3. How a session gets a token

1. The cloud environment holds one variable, `JIMHILLR_AGENT_KEY` (secrets plan 4.8). It opens nothing at any vendor by itself.
2. The setup step (cloud environment setup script, section 6) runs `chores creds clone`, which asks secret management for a `jimhillr-agt` token for the primary host and clones over plain HTTPS.
3. `chores creds` is git's credential helper (`credential.https://github.com.helper`, `...gitlab.com.helper`, the Forgejo host's). Git asks it on each fetch or push. It returns a cached token or mints a new one. Tokens never go in a remote URL or on a command line, so git can't print them.
4. API calls (open an MR, comment, read checks) go through `chores forge mr ...`, which gets its token the same way. This also replaces the built-in GitHub PR tools.
5. Secret management checks the write budgets before minting, logs each mint without its value, and pages Jim on use from an unusual network or above the usual rate.

| Host | What secret management mints | Lifetime |
| --- | --- | --- |
| GitHub | `jimhillr-agt` App installation token, limited to `jimhillr/monorepo` and the App's permissions | 1 hour (GitHub's maximum) |
| GitLab | `jimhillr-agt` service account token, scopes `api` and `write_repository` | 1 day (GitLab's minimum), revoked at session end |
| Forgejo | `jimhillr-agt` token through the admin API | Deleted at session end |

Until secret management exists (secrets phase 2): GitLab keeps today's pattern with the new service account's 30-day token, and GitHub gets no agent writes at all.

## 4. How a change lands, with the identities

1. `jimhillr-agt` pushes `claude/<thread>` and opens the MR.
2. CI runs on the forge's included runners.
3. Jim taps Approve, or `jimhillr-reviewer` approves if the MR is inside its rules.
4. `jimhillr-gate` checks the approval against `reviewers.toml` on the current head commit (forge 0001, gate plan), and posts `jimhillr/gate`.
5. `jimhillr-gate` merges as one squashed commit with the audit trailers (forge 0001 point 7, MR !50), committer `jimhillr-gate <gate@jimhillr.com>`, then pushes main to every mirror. Because the mirrors get the same bytes, the commit reads the same everywhere.

On GitLab the merge API sets the committer to the token's user, so with the gate service account that's already `jimhillr-gate`. If GitLab lets us set that account's commit email to `gate@jimhillr.com`, the merge API is enough. If it doesn't, the gate makes the squash commit itself and fast-forwards main on GitLab too (phase 1 finds out which). On GitHub and Forgejo the gate makes the squash commit itself and fast-forwards main, so it sets both fields directly.

## 5. Rate limits and budgets

| Host | Identity | Host limit | Our budget |
| --- | --- | --- | --- |
| GitHub | each App installation | 5,000 requests an hour (up to 12,500 with more repos), 80 content writes a minute and 500 an hour, 100 concurrent | 150 writes an hour, 20 new PRs a day, for `jimhillr-agt` |
| GitHub | reviewer, gate | same, separately | gate: `gate_writes_per_hour`; reviewer: 1 approval per MR |
| GitLab.com | each service account | 2,000 API requests a minute, 10,000 Git HTTPS requests a minute, 60 notes a minute, 25 pipelines a minute | same budgets as GitHub |
| Forgejo | each bot | ours | 150 PRs a day, limited by CI capacity (forge 0001) |

The budgets are per identity and the agt identity carries every agent write alone, so splitting the jobs across three identities doesn't raise how much agents can write. The gate's own writes (one merge and one mirror push per MR) are counted against the gate's budget, and secret management stops minting on any rate-limit answer.

## 6. What we lose by not using the built-in GitHub connection

| Built-in feature | What replaces it |
| --- | --- |
| Project repository setting and automatic clone at session start | A cloud environment setup script that runs `chores creds clone` (needs `cargo`, already in every sandbox). The project keeps no GitHub repository attached. |
| The session's git proxy push to `claude/*` branches | `chores creds` as git's credential helper |
| Built-in GitHub PR and issue tools | `chores forge mr` (create, update, comment, read checks), which works the same on every host |
| PR activity events in threads (`subscribe_pr_activity`) | The gate's events: it already sees every MR webhook, and can post a thread wake through a scheduled check, or threads poll `chores forge mr status` on a slow reminder |
| The PR attribution and assignee steps tied to a GitHub login | `chores pr-body` writes the attribution lines. Jim is assigned by `chores forge mr`. |
| Claude's GitHub App on the repo | Removed once nothing uses it, so one fewer outside App with write access |

GitHub's own Copilot, CodeQL and Dependabot don't depend on any of this and stay where they're free.

## 7. Phases

| Phase | What | Needs Jim | Needs first |
| --- | --- | --- | --- |
| 1 | GitLab service accounts. Check them on the sandbox, then on `jim.hill.r/monorepo`. Agent commits use the new git identity. `reviewers.toml` and the merger's `is_machine` learn the new names. The merger switches to the gate account's token. | Make the accounts and tokens ([runbook](../runbooks/gitlab-service-accounts.md)) | MR !50 merged |
| 2 | `chores creds` and `chores forge mr` for GitLab, using the env token, so sessions stop pasting tokens into remote URLs | none | phase 1 |
| 3 | Secret management mints agent tokens (secrets phase 2); `JIMHILLR_AGENT_KEY` replaces `GITLAB_MONOREPO_TOKEN` | Put the key in the environment once | secrets phase 1 |
| 4 | GitHub Apps: agt, gate and reviewer. Ruleset change. GitHub becomes writable again for agents, under the budgets | Create the three Apps by manifest ([runbook](../runbooks/github-apps.md)), approve the ruleset change | Phase 3 for the agt App. The gate and reviewer Apps hold their own keys, so they can come first. |
| 5 | Drop the built-in GitHub connection: setup-script clone, remove the repository from the project and Claude's App from the repo | Two settings ([runbook](../runbooks/claude-environment-without-connector.md)) | phase 4 |
| 6 | Forgejo bots, made by the instance | none | forge phase 3 |

Conformance gains case 14: on each host, the agt identity can't approve, merge, push main or change settings; the reviewer can't push; only the gate's `jimhillr/gate` status is accepted; and every commit on main names only `jimhillr-agt` or `jimhillr-gate` as committer.

## 8. The suspension and GitHub's terms

GitHub suspended the `jimhillr-agt` user for bulk automated activity. Making new machine identities right after could look like ban evasion, so:

- The Apps belong to Jim's own account, which isn't suspended, and their names say exactly who they are.
- They run under the write budgets from their first call, which cut the volume that caused the suspension about eightfold (20 PRs a day, down from about 160).
- Three Apps split three jobs, not one job's quota.
- **Jim chose to make them now** (decision card, 2026-11-29 03:07 UTC), without waiting for the appeal. The downside: if GitHub reads the Apps as a way around the suspension, it can suspend them or Jim's account too. Mitigation: the budgets above from the first call, a full stop on any rate-limit or abuse answer, and the GitHub stream keeps its 20 PRs a day while bulk volume goes to GitLab and Forgejo.

GitLab: service accounts are GitLab's own feature for this, and its API terms only forbid hiding who we are, which these names don't. Forgejo is ours.

## 9. Cost

| Scale | Money | Free-tier headroom |
| --- | --- | --- |
| Now | $0 | 3 of 100 GitLab service accounts. GitHub Apps have no count limit that matters. Secret management mints about 200 a day on Workers Free (100,000 a day). |
| 5x projects | $0 | Same 3 identities. About 1,000 mints a day. |
| 100x projects | $0 | Same 3 identities. About 5,000 mints a day, still under 5% of Workers Free. |

Claude Code effort: about 4 to 6 thread days in total (phase 1: 1 day, phase 2: 1 to 2, phase 4: 1 to 2, phase 5: half a day), counted against the $25 a month budget.

## 10. Downsides

- Agents can't write to GitHub until phase 4.
- Secret management is a hard dependency for agent writes from phase 3. It fails closed.
- GitLab tokens can't be shorter than a day.
- GitLab project service accounts in personal namespaces are unverified until the runbook's first step. The fallback is project access tokens with the same names.
- Losing the built-in PR tools and events means more of our own code to keep (section 6).

## 11. Alternatives considered

- **Machine user accounts on every host.** Rejected. It's what got suspended, and GitHub allows only one.
- **One App or account that both approves and merges.** Rejected. A single leaked key could land a change alone.
- **The reviewer does the final merge** (Jim's first idea). Rejected for the same reason: the approver and the merger stay separate keys.
- **Keep the built-in GitHub connection, read-only.** Possible, but it still needs a signed-in GitHub user, and Jim asked to drop it. It stays as a fallback until phase 5.
- **Per-forge git identities (`jimhillr-agt[bot]` noreply on GitHub, the service account's address on GitLab).** Rejected. Mirrored commits must be byte-identical, and the history would name one forge.
