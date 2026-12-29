# secrets/service

`jimhillr-secrets`, the secret management service, the first slice of the
secrets domain
([decision 0001](../docs/decisions/0001-secrets-domain.md)). It swaps an
agent session's `JIMHILLR_AGENT_KEY` for a 1-hour `jimhillr-agt` GitHub App
installation token ([forge decision 0005](../../forge/docs/decisions/0005-machine-identities.md),
[plan section 3](../../forge/docs/plans/2026-11-machine-identities.md#3-how-a-session-gets-a-token)).
Sessions call it through `chores creds`, never by hand.

| Route | Who | What |
| --- | --- | --- |
| `POST /mint` `{"host":"github.com"}` | agent key or session token | `{"token","expires_at"}`, limited to `jimhillr/monorepo` and READ only (contents, pull requests, checks, statuses, Actions). Writes go through the relay routes, whose own write token never leaves the Worker |
| `POST /stop` `{"host","reason"}` | agent key or session token | No mints for that host for an hour (stop on any rate limit) |
| `POST /device/start` `{"label":"..."}` | anyone (30/hr cap) | Starts device-code login (`device_code`, `user_code`, `verification_url`) |
| `POST /device/poll` `{"device_code":"..."}` | caller holding `device_code` | One-time claim of a 24h `access_token` + rotating `refresh_token` (5-day max) |
| `POST /device/refresh` `{"refresh_token":"..."}` | caller holding `refresh_token` | Rotates refresh token and issues a new 24h `access_token` (clamped to 5-day cap) |
| `GET`/`POST /admin/approve` | Cloudflare Access JWT | Browser approval UI for pending device codes (fails closed unless `ACCESS_TEAM` and `ACCESS_AUD` are set) |
| `GET /admin/sessions`, `POST /admin/sessions/revoke` | Cloudflare Access JWT | Lists sessions and revokes individual sessions immediately |
| `/git/monorepo.git/...` (`git-upload-pack`) | agent key or session token | Clone and fetch, from `FORGE_FETCH` (GitLab) unless it is stopped ([relay](#relay)) |
| `/git/push/<branch>.git/...` (`git-receive-pack`) | agent key or session token | Push one `claude/*` branch to the forge secret management picked for it; a push GitHub took is copied to GitLab too |
| `/git/copy/<branch>.git/...` (`git-receive-pack`) | agent key or session token | Send GitLab a GitHub branch's head it missed; only GitHub's current head of that branch is taken |
| `/lfs/...` (`lfs.url`) | agent key or session token | The Git LFS batch API: read and write big files in the LFS store ([relay](#relay)) |
| `/changes`, `/changes/<branch>[/comments|/checks|/reviews]` | agent key or session token | Open, read, edit, close and comment on the branch's PR or MR; read its checks and who approved it |
| `GET /gate[?head=<sha>]` | agent key or session token | The merge gate's coordinator state, over the `GATE` service binding to the [forge merger](../../forge/merger/README.md#agents-read-the-gate)'s `gate_state` RPC method; with `head` (7 to 40 hex characters), only that head's queue entry (`blocked`, `waits_for`, `ready_since`, `seen` per forge with `checks_ok` and `verdict`), its place in line and the gate's own stop, wait and lease. Read only. `chores creds change status` prints it as `gate` |
| `GET /runs[?branch=<main or claude/*>&workflow=<file>&limit=n&failed=1]`, `GET /runs/<id>`, `GET /runs/<id>/log[?lines=n]`, `GET /runs/<id>/plan` | agent key or session token | Read-only CI runs on `main` or an agent's `claude/*` branch from GitHub Actions: the latest runs (newest first, at most 50), one run with its jobs, when each job and step started and ended, and each failed job's failed steps, or the last lines (80 by default, at most 400) of up to 3 failed jobs' logs, ending at the last `##[error]` line. `/plan` says what each finished infra plan job of the run changes: resource addresses, actions and attribute names, never values, plus each app's public Auth0 client ID ([`src/plan_lines.rs`](src/plan_lines.rs) drops any other line; `complete: false` means the summary is missing or partial, not that nothing changes). Only `main` and `claude/*`, only `GET`, through the relay's App token ([`src/runs.rs`](src/runs.rs)). `chores creds runs` prints them |
| `GET /probe[?limit=n]`, `POST /probe` | agent key or session token | The git 429 probe ([forge/probe](../../forge/probe/README.md)), over the `PROBE` service binding: read its state, summary and latest rows, or run it once now. Gone after the probe's week |
| `GET /health`, `GET /version.json` | anyone | Liveness and the deployed commit |

## Relay

The relay is forge work and moves to a forge Worker, `forge/relay`
([forge decision 0015](../../forge/docs/decisions/0015-relay-in-forge.md));
until then it runs here.

[Forge decision 0014](../../forge/docs/decisions/0014-app-only-push-through-broker.md): agent sessions push and open changes through secret management, which holds every forge token, so none enters a session. Use it through `chores creds push`, `chores creds pr` and `chores creds change`.

- **Pushes** go to `/git/push/<branch>.git`, and only to `claude/*` branches. Secret management reads the ref commands at the start of the push and refuses it unless every ref is that branch (deleting it is allowed). Main, tags and other branches are refused before anything reaches a forge. Pushes over 48 MB are refused.
- **GitHub pushes go through its REST API**, not git smart HTTP: GitHub's git endpoint rate limits Cloudflare's shared egress IPs for traffic that isn't ours ([incident](../../operate/docs/incidents/2026-12-20-github-push-rate-limit.md)). The relay serves the ref advertisement (the branch and main) from one GraphQL read, advertising `no-thin` so git sends a pack with every delta's base in it (nothing is read back from GitHub; `git push --no-thin` alone is ignored over smart HTTP). It reads the pack ([`src/pack.rs`](src/pack.rs)) and makes each commit's tree with **one** "create a tree" call on the parent's tree: full paths for what changed, new text files inline (`content`), deleted paths with a null `sha` ([`src/github_tree.rs`](src/github_tree.rs)). The parent's folders come from the pack, else from one GraphQL read per commit. Binary files get one call each. Then one call per commit, a check that GitHub made the very same object IDs, and one ref call. A typical one-commit push is 3 writes and 2 or 3 reads; the 68-object Blue Eel sign-in push is 5 writes (it was 68 before PR 1806 and 23 after). Should a tree come back with another ID, the relay makes that commit's tree object by object instead ([`src/github_push.rs`](src/github_push.rs), [`src/glue_github_push.rs`](src/glue_github_push.rs)). Caps: 150 calls and 4 MB a push, 250 bases read back, and `GITHUB_CONTENT_PER_HOUR` (300, [forge decision 0019](../../forge/docs/decisions/0019-github-inside-its-documented-limits.md)). Writes go one at a time, 1.5 s apart (40 a minute), so the sign-in push takes about 8 s, and pushes queue behind each other in the budget object; a push that would wait over 90 s is refused with how long to wait. A new branch whose pack has over 300 objects goes to GitLab; a push over the caps is refused with the reason. Commits with headers the API can't write (`encoding`, `mergetag`) are refused. `GITHUB_PUSH = "git"` switches back to smart HTTP.
- **GitLab holds every head.** Once GitHub took a push, the relay sends the same pack to the same branch on GitLab over git ([`src/gitlab_copy.rs`](src/gitlab_copy.rs), [`src/glue_gitlab_copy.rs`](src/glue_gitlab_copy.rs)), so the [merge gate](../../forge/merger/README.md) reads a change from GitLab in one fetch instead of one GitHub call for each changed folder and new file, which a big change never fit (#1881, #1963). Only the branch is copied, never a merge request (one change, one forge), and it costs no GitLab minutes: the push says `ci.skip`, so GitLab records a skipped pipeline with no jobs (checked live 2026-12-23), and its workflow rules run only for merge requests anyway. A delete is copied too. The copy counts as one GitLab write, waits at most 25 s and never fails the push: git's output says `relay: GitLab has the same head`, or why not and the command that sends it. That command pushes to `/git/copy/<branch>.git`, GitLab's own copy of the branch, so git sends whatever GitLab lacks. Use it when GitLab was stopped, or for a branch pushed before the relay made copies (GitLab then refuses the next push's pack, which builds on a commit it never got, as "index-pack abnormal exit"); `chores creds push` does it by itself after each push. It takes only the commit GitHub has at that branch, up to 48 MB.
- **Nothing speaks git to GitHub from Cloudflare** while pushes take the API path. Clones and fetches come from GitLab (`FORGE_FETCH`), and so does a fetch on a GitHub branch's push URL: with `push.negotiate` on, `git push` first runs `fetch --negotiate-only` there, and main is the same on both forges. That fetch reaching GitHub's git endpoint was the 429 at 23:37 UTC on Dec 20, after pushes had moved to the API. While GitLab is stopped, fetches wait. Only `GITHUB_PUSH = "git"` lets the relay speak git to GitHub again. The forge merger no longer does either ([`github_api.rs`](../../forge/merger/src/github_api.rs)).
- **Secret management picks the forge** on a branch's first push and records it, so every later push and change call for that branch goes to the same forge (one change, one forge). A branch that already exists on a forge (pushed before the relay knew it) stays on that forge, and the forge is recorded only when a push is actually sent. Rules in [`src/routing.rs`](src/routing.rs); knobs `FORGE_DEFAULT`, `FORGE_STOPPED`, `GITLAB_MINUTES_LOW` in `wrangler.toml`.
- **Big files go to our LFS store, never to a forge** ([forge decision 0021](../../forge/docs/decisions/0021-big-files-in-lfs-on-our-own-store.md) point 4). `/lfs` serves the [`forge/lfs`](../../forge/lfs/README.md) library over the store's own R2 bucket, bound here as `LFS` ([`src/lfs_relay.rs`](src/lfs_relay.rs), [`src/glue_lfs.rs`](src/glue_lfs.rs)): at most 95 MB a file and 8 GB in all, every upload checked by SHA-256, nothing ever deleted or replaced. It touches no forge, so it spends no write budget. `chores creds push` sends a branch's new LFS files there before it pushes the branch. The bucket is in `R2_KEEP` in [mise.toml](mise.toml), so this Worker's deploy keeps the bucket's lock.
- **`/changes`** allows only: open (draft by default), read, edit title, description or draft state, close, comment, read checks, and read reviews. It never writes a review or approval, merges, or touches labels or settings ([`src/changes.rs`](src/changes.rs)). `GET /changes/<branch>/reviews` gives each review's reviewer, state and commit (never its text) and sums them up: `approved_by` (approved the current head, what the gate needs), `approved_older_head` and `changes_requested_by`, counting only each reviewer's latest decision. `chores creds change status <branch>` prints the change, its checks, its approvals and `landed` in one answer.
- **Reads come from webhooks first.** `GET /changes/<branch>` and `GET /changes/<branch>/checks` for a GitHub branch answer from a record the forge merger keeps current: it forwards the `jimhillr-gate` App's `pull_request`, `pull_request_review` and `check_run` webhooks for `claude/*` branches to the `change_event` Workers RPC method, which only a bound Worker can call ([`src/change_feed.rs`](src/change_feed.rs), [`src/glue_feed.rs`](src/glue_feed.rs), records in the `BUDGET` object named `changes`). Such an answer carries `"from": "webhooks"`. GitHub is read only when the record is missing, older than 10 minutes, hasn't seen the head commit's checks (or, for reviews, has never read the whole review list), or a push through the relay moved the branch; that read is written back. GitLab branches still read GitLab ([issue](../../forge/issues/relay-gitlab-status-from-webhooks.md)).
- Pushes and change edits count against `RELAY_WRITES_PER_HOUR` (150) per forge; a rate-limit answer stops that forge for as long as its `Retry-After` asks (one minute to one hour), for mints too, and the rate-limit headers go to the Worker log.

## Safety

- The token is limited to one repository and to Contents, Pull requests and
  Issues write, plus reads. No Administration, Workflows, Secrets or
  Environments, so it can't change settings or CI.
- At most `MINTS_PER_HOUR` (30) mints an hour per host, counted in a Durable
  Object, and a stop refuses every mint for an hour.
- Fails closed: with no `AGENT_KEY`, `GITHUB_APP_KEY` or `GITHUB_APP_ID`,
  nothing mints; with no `ACCESS_TEAM` or `ACCESS_AUD`, `/admin/*` returns `503`.
- Browser-approved session tokens last 24 hours per access token and rotate a
  single-use refresh token capped at 5 days total; only SHA-256 hashes remain
  in Durable Object storage after claim, and replaying an old refresh token
  revokes the entire session.
- State-changing `/admin/*` POSTs check `Sec-Fetch-Site` and `Origin` to block
  cross-site CSRF.
- Logs say which identity or session minted for which host and when it
  expires, never a token, a key, or an approver email address.
- GitLab can't mint short-lived tokens for a service account, so for
  `gitlab.com` secret management hands out the `jimhillr-agt` token it holds as
  `GITLAB_AGT_TOKEN`, after checking with GitLab that it is still active.
  Sessions then hold no GitLab token in an environment variable. Forgejo
  comes later.
- The git 429 probe ([forge/probe](../../forge/probe/README.md)) gets a
  separate token through the `probe_token` Workers RPC method: same App and
  repository, but only Contents and Metadata read, and refused while
  github.com is stopped here. Only a Worker bound to `jimhillr-secrets` can
  call it; the token stays inside Cloudflare.

## Secrets and vars

Set by Jim in the dashboard only (Worker > Settings > Variables and Secrets,
type Secret): `AGENT_KEY`, `GITHUB_APP_KEY` (the App's `.pem`) and
`GITLAB_AGT_TOKEN` (the `jimhillr-agt` service account token). Non-secret vars:
`GITHUB_APP_ID` in `wrangler.toml`, plus `ACCESS_TEAM`, `ACCESS_AUD`, and
optional `ACCESS_EMAIL` to enable Cloudflare Access verification on `/admin/*`. Runbooks:
[github-apps.md](../../forge/docs/runbooks/github-apps.md),
[gitlab-service-accounts.md](../../forge/docs/runbooks/gitlab-service-accounts.md),
and [browser-approval.md](../docs/runbooks/browser-approval.md).

## Code

[`src/policy.rs`](src/policy.rs) (key check, hourly cap, stop),
[`src/github.rs`](src/github.rs) (App JWT, token request),
[`src/access.rs`](src/access.rs) (Cloudflare Access JWT parsing and claim checks),
[`src/sessions.rs`](src/sessions.rs) (24h/5d session state machine and replay detection),
[`src/log_format.rs`](src/log_format.rs) (PII-free Worker log formatters and log hygiene tests), and
[`src/ui.rs`](src/ui.rs) (HTML-escaped approval and revocation pages),
[`src/git_relay.rs`](src/git_relay.rs), [`src/pack.rs`](src/pack.rs), [`src/github_push.rs`](src/github_push.rs), [`src/gitlab_copy.rs`](src/gitlab_copy.rs), [`src/routing.rs`](src/routing.rs), [`src/lfs_relay.rs`](src/lfs_relay.rs), [`src/changes.rs`](src/changes.rs) and [`src/change_feed.rs`](src/change_feed.rs) (the relay's rules) are pure and
tested with `cargo test`. [`src/glue.rs`](src/glue.rs) and
[`src/glue_sessions.rs`](src/glue_sessions.rs), [`src/glue_relay.rs`](src/glue_relay.rs), [`src/glue_github_push.rs`](src/glue_github_push.rs), [`src/glue_gitlab_copy.rs`](src/glue_gitlab_copy.rs), [`src/glue_feed.rs`](src/glue_feed.rs), [`src/glue_lfs.rs`](src/glue_lfs.rs), [`src/glue_probe.rs`](src/glue_probe.rs) and [`src/glue_gate.rs`](src/glue_gate.rs) are the workers-rs glue, built
only for wasm.

## Try it locally

```bash
printf 'AGENT_KEY=testkey\nGITHUB_APP_KEY=x\n' > .dev.vars   # git ignores it
wrangler dev --var MINTS_PER_HOUR:1
curl -X POST -H 'Authorization: Bearer testkey' localhost:8787/mint -d '{"host":"github.com"}'
```
