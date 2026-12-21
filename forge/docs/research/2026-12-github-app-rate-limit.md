# Why the agent App was rate limited on 2026-12-19

> The full reading of GitHub's rules is now
> [GitHub's documented limits](2026-12-github-limits.md), with the
> design in [forge decision 0019](../decisions/0019-github-inside-its-documented-limits.md).
> One correction to the text below: git does have documented limits (6
> pushes a minute and 15 reads a second for each repository).

At about 23:10 UTC on 2026-12-19 GitHub answered one relayed `git push`
through the secrets broker relay ([forge decision 0014](../decisions/0014-app-only-push-through-broker.md))
with HTTP 429. By Jim's rule to stop on any rate-limit answer, the relay
stopped github.com writes and `/mint` until 00:10 UTC. Jim asked why we hit
GitHub's 5,000 calls an hour when the relay uses native git, and asked for
processes that don't get rate limited.

## Which limit it was

Most likely **not** the 5,000-an-hour installation limit.

- The 429 came from GitHub's git smart-HTTP endpoint, not the REST API. Git
  transport is not counted in the REST `x-ratelimit-*` budget. When the REST
  primary limit runs out GitHub answers 403 or 429 with
  `x-ratelimit-remaining: 0` on **API** calls, and `/changes` calls would
  have failed first.
- The agent App installation only became the main GitHub writer at about
  22:30 UTC, when the relay went live (before that, threads used the
  `jimhillr-agt` user's own budget). A handful of threads in 40 minutes,
  with no polling loop in `chores creds`, can't spend 5,000 REST calls.
- What the relay *did* do in bursts was mint: before this fix, every relayed
  git request (`info/refs`, `receive-pack`, `upload-pack`) and every
  `/changes` call signed a new App JWT and made **two** App API calls
  (`GET /repos/jimhillr/monorepo/installation`, then
  `POST /app/installations/{id}/access_tokens`). One push is about three git
  requests, so about six App calls and three new tokens. GitHub's guidance
  for Apps is to cache installation tokens and reuse them until they expire.
  Bursts of token creation and many fresh tokens hitting git at once are the
  pattern GitHub's undocumented secondary and git limits protect against.

We can't prove which limit it was: the relay logged only the status, not
GitHub's headers. The relay fix (thread "Build the broker push relay",
branch `claude/relay-existing-branch-and-stops`) logs `retry-after` and the
`x-ratelimit-*` headers and makes a stop last only as long as GitHub asks.
The next 429 will name its limit.

## What spends the agent App's budget

| Caller | GitHub calls | Budget |
| --- | --- | --- |
| Relay git (`/git/...`) | git smart HTTP, plus a token mint per request (fixed here) | git limits; App JWT calls |
| Relay `/changes` | 1 to 2 REST calls per request (find the PR, then the op), plus a mint (fixed here) | installation, 5,000 an hour |
| `/mint` for sessions | a mint per call; `chores creds` caches 50 minutes | App JWT calls |
| Threads watching CI (`chores creds change checks`) | 2 REST calls per look, each a mint before this fix | installation |
| Gate, merger (crons every minute), reviewer | their own Apps (`jimhillr-gate`, reviewer) | **not** the agent's |
| GitHub Actions, scheduled workflows | `GITHUB_TOKEN` | **not** the agent's |

## What changes

Done in this PR (secrets/service):

1. The broker keeps the installation id and the agent installation token in
   the isolate and reuses the token until 10 minutes before it expires
   (relay) or 30 minutes (`/mint`, so a session gets at least 20 minutes
   from it). A push now costs no App calls at all while a token is cached.
2. A rate-limit answer on the mint calls themselves now stops github.com
   like any other, instead of surfacing as a plain 502.

Next, as to-dos (one file each):

- [relay-conditional-reads](../../issues/relay-conditional-reads.md):
  `If-None-Match` with cached ETags on `/changes` reads; a 304 doesn't count
  against the primary limit.
- relay-change-status-from-webhooks (done 2026-12-20): the relay keeps each
  branch's PR number, head and checks from the merger's webhooks, so a
  thread watching CI reads the relay, not GitHub
  ([`change_feed.rs`](../../../secrets/service/src/change_feed.rs); GitLab
  still to do: [issue](../../issues/relay-gitlab-status-from-webhooks.md)).
- [relay-per-caller-budgets](../../issues/relay-per-caller-budgets.md):
  per-session budgets and a burst cap for relayed git and `/changes`, so one
  looping thread can't stop everyone.
