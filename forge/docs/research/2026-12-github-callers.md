# Every GitHub caller we have, against GitHub's documented limits

An audit of the code on main at `b691c84` (2026-12-20), read against
[GitHub's documented limits](2026-12-github-limits.md). Nothing here was
tested against GitHub: it is a reading of the code. Each gap has a to-do,
listed in [forge decision 0019](../decisions/0019-github-inside-its-documented-limits.md).

## Who calls GitHub

| Caller | Runs on | Signs in as | What it sends |
| --- | --- | --- | --- |
| Gate coordinator ([`forge/merger`](../../merger/src/coord_glue.rs)) | Cloudflare Worker, cron every minute and the gate App's webhook | `jimhillr-gate` App | REST reads of open pull requests, one GraphQL read, comments and closes on landed pull requests, check runs, labels, cache deletes |
| Gate landing ([`land_glue.rs`](../../merger/src/land_glue.rs)) | Same Worker, its alarm and a cron every 2 minutes | `jimhillr-gate` App | **Git smart HTTP** fetch and push of `main` |
| Reviewer ([`forge/reviewer`](../../reviewer/src/github_glue.rs)) | Cloudflare Worker, its webhook and the merger's 10-minute sweep | `jimhillr-reviewer-app` | REST reads of a pull request, one approving review |
| Relay pushes ([`glue_github_push.rs`](../../../secrets/service/src/glue_github_push.rs)) | Secret management Worker | `jimhillr-agt-app` | Git Data API: blobs, trees, commits, ref updates (since [PR 1802](https://github.com/jimhillr/monorepo/pull/1802)) |
| Relay `/changes` ([`changes.rs`](../../../secrets/service/src/changes.rs)) | Same Worker | `jimhillr-agt-app` | Open, edit, close and read pull requests |
| Relay fetches ([`glue_relay.rs`](../../../secrets/service/src/glue_relay.rs)) | Same Worker | `jimhillr-agt-app` | Git smart HTTP reads; sent to GitLab by default (`FORGE_FETCH`) |
| `/mint` | Same Worker | `jimhillr-agt-app` | One token for a session, at most 30 an hour |
| Pane ([`pane/cloudflare`](../../../pane/cloudflare/src/github_app.rs)) | Cloudflare Worker, on a page view | pane's read-only App | A few allowlisted reads, two of them searches |
| `chores forge`, `chores creds`, `genai` CLI | A session or a CI job | Whatever token the job has | REST reads and writes, with the local write budget ([`budget.rs`](../../../chores/src/forge/budget.rs)) |
| CI gate CLI ([`forge/ci/gate`](../../ci/gate/src/main.rs)) | A CI job | `GITHUB_TOKEN` | REST reads of one head |
| Workflows (30 files in `.github/workflows`) | GitHub's runners | `GITHUB_TOKEN` | `gh api` calls, checkouts, label writes, cache and branch deletes |
| GitHub itself | | | Webhook deliveries to the gate and reviewer; Actions events |

## What already follows the documented rules

- The relay keeps its installation token until 10 minutes before it
  expires (GitHub: "You should cache tokens").
- The relay stops GitHub writes for as long as `Retry-After` or
  `x-ratelimit-reset` says, records the stop where every request sees
  it, never retries inside it, and keeps GitHub's headers and words as
  the reason. Its test for a limit answer also catches a secondary limit
  (a 403 whose text says "rate limit").
- The relay has an hourly budget for content it makes (400, under
  GitHub's 500) and for writes (150).
- Sessions clone and fetch from GitLab, and a session watching CI reads
  the relay's copy of webhook events, not GitHub.
- The gate reads right away on the few webhook events that can make a
  change ready, so approvals don't wait for a poll.
- `chores forge` has a write budget and stops on a limit answer;
  `chores forge minutes` waits for the reset time.
- Every Worker counts its calls in a run and stops before Cloudflare's
  50-subrequest cap, so one run can't loop.
- Each App asks for a token with only the permissions that job needs.

## Gaps

Ordered by how likely each is to get us limited or flagged.

### 1. The gate still sends git over HTTPS from Cloudflare's shared addresses

[`land_glue.rs`](../../merger/src/land_glue.rs) fetches and pushes `main`
with git smart HTTP from a Worker. This is the path GitHub's front door
answered with 429 on 2026-12-19 and 12-20. The limit there is not
documented, sends no request id, and by our reading counts traffic we
don't control. Landing on GitHub stops whenever it fires.
Done since: the gate reads and writes GitHub through its REST API
([`github_api.rs`](../../merger/src/github_api.rs), merger-github-git-over-api).

The relay has the same gap in a smaller form. Its pushes moved to the
REST API at 23:09 UTC on 2026-12-20, but at 23:37 UTC its GitHub stop
read "429 on a relayed git request; retry-after 300" with the same HTML
page, so a fetch or another git request for a GitHub branch still goes
out over git (measured: the stop reason from `/mint`; which route it
was is not recorded).
Done in PR 1806: the route was push negotiation (`push.negotiate`), and the relay no longer speaks git to GitHub.

### 2. The gate and the reviewer forget a limit answer when the run ends

Both clients ([merger](../../merger/src/github_glue.rs),
[reviewer](../../reviewer/src/github_glue.rs)) end the run on a 429, or
on a 403 with `x-ratelimit-remaining: 0`. Nothing is stored, so:

- the next cron run, at most a minute later, calls GitHub again. GitHub
  asks for at least a minute, then for the wait to double, and warns
  that calling while limited "may result in the banning of your
  integration";
- `Retry-After` and `x-ratelimit-reset` are never read;
- a **secondary** limit answers 403 with `x-ratelimit-remaining` above 0
  and a message. Neither client sees it as a limit: the call is logged
  as a plain error and the run goes on to its next call.

To-do: [github-limit-stop-outlasts-the-run](../../issues/github-limit-stop-outlasts-the-run.md).

### 3. The gate and the reviewer make a new token on every run

`Hub::sign_in` signs a JWT, looks up the installation and makes a token
(2 calls) each time. The gate does that every odd minute, on every
webhook that it acts on, and once more for each job in that webhook (PR
summary, human review, cache cleanup, the read). That is at least 30
tokens an hour when nothing is happening, against GitHub's "cache tokens
that you create". How App-JWT calls are counted isn't documented. Pane
does the same on each page read.
To-do: [gate-and-reviewer-keep-their-tokens](../../issues/gate-and-reviewer-keep-their-tokens.md).

### 4. The gate polls every other minute with no conditional requests

With the webhook live, the every-other-minute read is a backstop, yet it
costs up to 45 calls a run: up to 1,350 an hour of the gate App's 5,000
before any webhook read is counted. None sends `If-None-Match`, so none
is free. GitHub: "subscribe to webhook events instead of polling", and
when polling, "Make authenticated conditional requests".
To-dos: [gate-poll-is-a-slow-backstop](../../issues/gate-poll-is-a-slow-backstop.md),
and for the relay the open [relay-conditional-reads](../../issues/relay-conditional-reads.md).

### 5. The webhook handler works before it answers

[`coord_glue::webhook`](../../merger/src/coord_glue.rs) signs in, reads
files, posts a check run, edits labels and may read five pull requests
before it returns. GitHub ends the connection at 10 seconds, marks the
delivery failed, and "does not automatically redeliver failed
deliveries". Nothing of ours lists failed deliveries, so a missed
approval or check waits for the poll (and would wait for good once gap 4
slows the poll).
To-dos: [gate-webhook-answers-first](../../issues/gate-webhook-answers-first.md),
[gate-redelivers-failed-webhooks](../../issues/gate-redelivers-failed-webhooks.md).

### 6. No per-minute pace on writes

- The relay's content budget is hourly only. One push may make 60
  objects, sent back to back; two such pushes in a minute make 120
  content calls, over GitHub's 80 a minute. GitHub also asks for "at
  least one second between each request" when writing a lot.
- Nothing counts pushes a minute for the repository across the relay and
  the gate, against the recommended 6.
- The gate may land three changes in one run, each its own push to
  `main` (and to the branch, with `SHOW_MERGED`), against the
  recommended one merge a minute.

Relay writes: done in PRs 1806 and the follow-up (one in flight, 1.5 s apart, a queue across pushes). To-do:
[gate-one-push-a-minute](../../issues/gate-one-push-a-minute.md).

### 7. Workflows repeat calls that always fail, and delete in tight loops

- [`pull-request-ci.yml`](../../../.github/workflows/pull-request-ci.yml)
  creates the `security`, `cost` and `needs-human` labels on every run
  and throws away the 422 "already exists" each time. GitHub: "ignoring
  repeated validation errors may result in the suspension of your app
  for abuse". [`infra-plan.yml`](../../../.github/workflows/infra-plan.yml)
  does the same with `gh label create`.
- [`all-prune-actions-storage.yml`](../../../.github/workflows/all-prune-actions-storage.yml)
  and [`all-delete-branches.yml`](../../../.github/workflows/all-delete-branches.yml)
  send `DELETE` after `DELETE` with no pause and no stop on a limit
  answer.

To-do: [workflows-stop-repeating-failing-calls](../../issues/workflows-stop-repeating-failing-calls.md).
The prune loop is also covered by the open
[prune-actions-storage-in-chores](../../issues/prune-actions-storage-in-chores.md).

### 8. Five schedules fire on the hour

`all-free-tier-usage` (07:00), `nightly-ci` (10:00 Sunday),
`telemetry-feedback-export` (14:00 Tuesday), `all-security-scans` (15:00
Monday) and `all-retire-resources` (16:00 Monday) start at minute 0, where GitHub says
schedules are delayed and "some queued jobs may be dropped". The lasting
answer is our own job engine (Jim, 2026-12-14); until then they move off
minute 0.
To-do: [schedules-off-the-hour](../../issues/schedules-off-the-hour.md).

### 9. Nobody can see how close we are

Each client reads `x-ratelimit-remaining` only to spot zero. No count,
limit or reset time is kept, the relay's stop is visible only in a
`/mint` answer, and the gate's and reviewer's limit answers are only in
Worker logs. Jim asked that we "watch" the API limit.
To-dos: [github-limits-ledger](../../issues/github-limits-ledger.md) and
pane's [github-limits-page](../../../pane/issues/github-limits-page.md).

### 10. Budgets live in four places

`standards/reviewers.toml` (`writes_per_hour`, `gate_writes_per_hour`),
the relay's `wrangler.toml` (`MINTS_PER_HOUR`, `RELAY_WRITES_PER_HOUR`,
`GITHUB_CONTENT_PER_HOUR`), constants in the Workers, and the open
[relay-per-caller-budgets](../../issues/relay-per-caller-budgets.md).
None names the GitHub limit it protects or where GitHub states it.
To-do: [github-budgets-in-one-file](../../issues/github-budgets-in-one-file.md).

## Checked and fine

| Thing | Why it is fine |
| --- | --- |
| The hourly 5,000 for each App | By the code, the gate's worst case is about 1,350 reads an hour from polling plus its webhook reads; the reviewer and relay use far less. Not measured: that is gap 9. |
| `GITHUB_TOKEN`'s 1,000 an hour for the repository | Workflows make a handful of `gh api` calls a run. At 13 ready pull requests a day (the budget in `standards/reviewers.toml`) this stays in the tens an hour. Not measured. |
| Search (30 a minute) | Only pane searches, on a page view. |
| Git reads (15 a second for the repository) | Sessions fetch from GitLab; CI checks out with `GITHUB_TOKEN` from GitHub's own runners. |
| Concurrency (100) | No client sends GitHub calls in parallel. |
| Push size (2 GB) and object size (100 MB) | The relay caps a push at 48 MB over git and 4 MB through the API. |
| Statuses for one commit and context (1,000) | The gate posts check runs, one for each head. |
| Workflow chains (3 levels) and events from `GITHUB_TOKEN` | Infra Mint starts other workflows with `workflow_dispatch`, which is allowed. |
| No runs on a conflicting pull request | Known since 2026-12-20; when an approved change conflicts, the gate says so on it once ([`blocked.rs`](../../merger/src/blocked.rs)). |
| One identity for each job | Four Apps exist for separation of duties, not for more budget. The decision makes that a rule, because GitHub's terms forbid sharing tokens "to exceed GitHub's rate limitations". |
