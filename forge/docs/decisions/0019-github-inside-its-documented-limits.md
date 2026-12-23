# forge decision 0019: Use GitHub inside its documented limits

- Status: Accepted (Jim, 2026-12-21 00:09 UTC).
- Date: 2026-12-20
- Deciders: Jim
- Asked by: Jim, 2026-12-20 23:16 UTC: "The API does have a rate limit as
  well, so we just need to watch that as well. I did not think the git
  protocol has a rate limit so maybe we need to have fable do a deep dive
  into githubs rules and design our system based on its actual policies
  and not trial and error."
- Research: [GitHub's documented limits](../research/2026-12-github-limits.md)
  (what GitHub writes down, quoted, with what is only inferred marked) and
  [every GitHub caller we have](../research/2026-12-github-callers.md)
  (the audit).
- Related: forge [0001](0001-provider-agnostic-processes.md) point 6
  (write budgets, stop on any rate-limit answer),
  [0005](0005-machine-identities.md) (one identity for each job),
  [0007](0007-gate-pushes-to-both-forges.md),
  [0014](0014-app-only-push-through-broker.md) and
  [0015](0015-relay-in-forge.md) (the relay), the
  [2026-12-20 incident](../../../operate/docs/incidents/2026-12-20-github-push-rate-limit.md).

## Context

GitHub limited us three times in two days. Each fix came from watching
what GitHub did next. Jim asked for the opposite: read GitHub's rules,
then design to them.

What the rules say, in short (the research has the quotes):

- **The API** has an hourly limit for each identity (5,000 for each App
  installation, 1,000 for all of Actions' `GITHUB_TOKEN` use in the
  repository) and "secondary" limits that bite sooner: 80 content-making
  calls a minute and 500 an hour, 900 points a minute, 100 calls at once.
  GitHub says the secondary ones change without notice and can't be read.
- **Git** has no hourly count for a token, but the repository limits
  page recommends at most 6 pushes a minute, 15 reads a second and one
  merge a minute for each repository.
- **A limit answer** must be obeyed: wait for `Retry-After`, else for the
  reset time, else at least a minute and then twice as long each time.
  Calling while limited "may result in the banning of your integration".
- **GitHub asks integrations** to use webhooks instead of polling, send
  one call at a time, wait a second between writes, keep tokens until
  they expire and not repeat calls that keep failing.
- **Not documented:** the limit that hit us. It answered git over HTTPS
  from Cloudflare's shared addresses with an HTML page and no request id.

The audit found the relay follows most of this since
[PR 1802](https://github.com/jimhillr/monorepo/pull/1802). The gate and
the reviewer do not: they forget a limit answer when the run ends, miss
secondary limits entirely, make a new token every run, poll every other
minute without conditional requests, and the gate still pushes with git
from Cloudflare.

## Options considered

| Option | Verdict |
| --- | --- |
| A. Keep fixing each limit as it hits | No: Jim ruled it out, and repeat offenses risk a ban or another suspension |
| B. One written budget under each documented limit, one way to obey a limit answer, and the numbers shown in pane | **Chosen** |
| C. Leave GitHub for writes and use it as a read-only copy of GitLab | No: breaks the two-forge rule (no primary forge) and one-forge-per-change |
| D. Buy higher limits (Enterprise Cloud gives 15,000 an hour) | No: $21 a user a month ([github.com/pricing](https://github.com/pricing), from a search on 2026-12-20), and it raises only the hourly number, which is not the one we hit |
| E. Send GitHub traffic from an address of our own (a small VM or a paid egress) | No for now: a new vendor and cost to dodge a limit nobody documents; rule 2 below removes the need |

## Decision

Ten rules. Each names the GitHub text it follows; "inferred" marks the
ones GitHub does not state.

1. **A budget under every documented limit, in one file.** Every limit
   in the table below gets a budget, normally half of GitHub's number,
   kept in `forge/github-limits.toml` with the limit, its source and
   whether it is documented or inferred. The gate, the relay and
   `chores` read their numbers from it. A caller over its budget waits
   or refuses; it never spends the other half.

2. **Only documented doors.** No git smart HTTP to github.com from an
   address we share with strangers (Cloudflare Workers). Workers talk to
   GitHub only through the REST and GraphQL APIs, whose limits are
   written down and whose answers carry headers and a request id. Git
   over HTTPS stays for GitHub's own runners and for a person's machine.
   No call is ever sent without a token (60 an hour for a whole IP
   address).
   One exception, time-boxed: the one-week git 429 probe
   ([forge/probe](../../probe/README.md)) sends one authenticated git
   read every 10 minutes from Cloudflare to prove what the front door
   keys on (Jim, 2026-12-21: "Run the probe."). It stops on any limit
   answer and sends nothing after its week; its results PR deletes it.

3. **One way to obey a limit answer, shared by every caller.** A limit
   answer is any 429, or a 403 with `x-ratelimit-remaining: 0`, a
   `Retry-After` header, or a message saying "rate limit" (the last two
   are how secondary limits look). On one:
   - stop every call from that identity, reads included, not only this
     run's;
   - wait for `Retry-After`; else until `x-ratelimit-reset` when
     remaining is 0; else one minute, doubling on each repeat up to an
     hour;
   - store the stop where the next run sees it (the coordinator's
     Durable Object, the relay's budget object) with GitHub's headers,
     request id and words;
   - never try again inside the stop, and send one call, not a burst,
     when it ends.
   This keeps Jim's 2026-11-28 rule (stop on any rate-limit answer) and
   makes the gate and reviewer follow it across runs.

4. **Webhooks first, polling as a slow backstop.** The gate reads GitHub
   when a webhook says something changed. The poll drops from every
   other minute to every 10, sends `If-None-Match`, and reads pull
   requests only when the list changed. A webhook is answered before any
   work is done (GitHub's 10 seconds), and a scheduled sweep redelivers
   failed deliveries, because GitHub never does.

5. **Writes go one at a time, a second apart.** For each identity,
   writes to GitHub pass through one queue: one in flight, at least one
   second between them. That alone keeps content calls under 60 a
   minute.

6. **Pushes are counted for the repository.** The relay and the gate
   together move refs at most 4 times a minute. The gate changes `main`
   on GitHub at most once a minute, carrying every landing that is ready
   in that one push (inferred: GitHub's "1 merged pull request per
   minute" is written about its own merges, but its stated reason, a
   mergeability check of every open pull request, applies to any change
   of `main`).

7. **Tokens are kept.** Every App keeps its installation token until 10
   minutes before it expires, one for each set of permissions. No caller
   signs a new JWT for each run.

8. **No call we know will fail.** Labels and other fixed settings are
   made once by IaC, not on every CI run. A resource that answered 404
   is not asked for again on the next poll.

9. **One identity for each job, never for more budget.** Our Apps exist
   for separation of duties (decision 0005). We never add an App, a
   token or an account to get a second allowance, and never route one
   job's calls through another identity because it has room. GitHub's
   terms: "You may not share API tokens to exceed GitHub's rate
   limitations."

10. **The numbers are visible, and re-read.** Every GitHub answer's
    `x-ratelimit-*` headers go into a ledger; pane shows, for each
    identity, used and limit this hour, our budgets, any stop with
    GitHub's reason, and the last limit answer. The research is re-read
    against GitHub's docs every quarter and after any limit answer,
    since secondary limits "are subject to change without notice".

### Budgets

| Limit (for each) | GitHub's number | Kind | Our budget | Who spends it |
| --- | --- | --- | --- | --- |
| REST calls an hour (App installation) | 5,000 | Documented | 2,500; pane warns at 50% used, the poll stops at 75%, everything but landing stops at 90% | Gate, reviewer, relay, pane: one allowance each |
| REST calls an hour (`GITHUB_TOKEN`, whole repository) | 1,000 | Documented | 500 | Workflows |
| GraphQL points an hour (installation) | 5,000 | Documented | 500 | Gate (one query a read) |
| Search calls a minute | 30 | Documented | 10 | Pane |
| Calls at once | 100 | Documented | 1 for each identity | All |
| Points a minute on REST (read 1, write 5) | 900 | Documented | 300 | All |
| Content-making calls a minute | 80 | Documented; what counts is inferred | 40 | Relay (blobs, trees, commits, pull requests), gate (comments, check runs, labels), reviewer (reviews) |
| Content-making calls an hour | 500 | Documented; what counts is inferred | 300 | Same |
| Pause between writes | 1 second | Documented | 1 second | All |
| Pushes a minute (repository) | 6 | Documented as a recommendation | 4 | Relay and gate together |
| Changes of `main` a minute (repository) | 1 | Inferred from the merge-rate recommendation | 1 | Gate |
| Git reads a second (repository) | 15 | Documented as a recommendation | 5 | CI checkouts; sessions read GitLab |
| New installation tokens an hour (App) | Not stated; "cache tokens" | Inferred | 4 for each App, plus `/mint`'s 30 for sessions | All |
| Webhook answer time | 10 seconds | Documented | 2 seconds | Gate, reviewer |
| Git over HTTPS from shared addresses | Not documented | Inferred | 0 | Nobody |

Budgets are for a calm day and a busy one alike. At Jim's cap of 13
ready pull requests a day on GitHub
([`standards/reviewers.toml`](../../../standards/reviewers.toml)) every
row has room to spare; the rows exist so that a loop, a burst or 10
times the work is refused by us, with a clear message, before GitHub
refuses it.

### What pane shows

One "GitHub limits" page, from the ledger, with no secrets:

- for each identity: calls used and GitHub's limit this hour, when it
  resets, and our budget line;
- content calls this minute and hour, pushes this minute, tokens made
  this hour, each against its budget;
- any stop: who, since when, until when, GitHub's reason and request id;
- the last 20 limit answers;
- when the research was last re-read.

GitLab gets the same page from the same ledger shape when its client is
next touched (decision 0001: provider-agnostic).

## To-dos

One file each, in the order to work them. The first five close the ways
we could be limited or flagged today.

| Order | To-do | Rule |
| --- | --- | --- |
| 10 | merger-github-git-over-api: done, the gate's GitHub reads and writes go through the REST API ([`github_api.rs`](../../merger/src/github_api.rs)) | 2 |
| 12 | gitlab-holds-every-head: done, the relay copies every push to GitLab, so the gate reads big changes there, not through GitHub's API ([`gitlab_copy.rs`](../../../secrets/service/src/gitlab_copy.rs)) | 2 |
| 20 | [github-limit-stop-outlasts-the-run](../../issues/github-limit-stop-outlasts-the-run.md) | 3 |
| 30 | [gate-and-reviewer-keep-their-tokens](../../issues/gate-and-reviewer-keep-their-tokens.md) | 7 |
| 40 | [workflows-stop-repeating-failing-calls](../../issues/workflows-stop-repeating-failing-calls.md) | 8 |
| 50 | [github-limits-ledger](../../issues/github-limits-ledger.md) | 10 |
| 60 | [github-limits-page](../../../pane/issues/github-limits-page.md) (pane) | 10 |
| 70 | [gate-webhook-answers-first](../../issues/gate-webhook-answers-first.md) | 4 |
| 80 | [gate-redelivers-failed-webhooks](../../issues/gate-redelivers-failed-webhooks.md) | 4 |
| 90 | [gate-poll-is-a-slow-backstop](../../issues/gate-poll-is-a-slow-backstop.md), after 70 and 80 | 4 |
| 100 | [relay-conditional-reads](../../issues/relay-conditional-reads.md) (open) | 4 |
| 120 | [gate-one-push-a-minute](../../issues/gate-one-push-a-minute.md) | 6 |
| 130 | [github-budgets-in-one-file](../../issues/github-budgets-in-one-file.md) | 1 |
| 140 | [relay-per-caller-budgets](../../issues/relay-per-caller-budgets.md) (open) | 1 |
| 150 | [schedules-off-the-hour](../../issues/schedules-off-the-hour.md) | Actions |
| 160 | [github-limits-reread-each-quarter](../../issues/github-limits-reread-each-quarter.md) | 10 |

Order 10 is done: the gate no longer speaks git to GitHub, and its
15-minute hold (PR 1802) now follows any GitHub limit answer.

## Cost at scale

Money: none at any scale. Every call is inside GitHub's free allowance,
and the ledger is a few rows in Durable Objects the Workers already
have.

Tightest limit and Claude Code effort:

| | Now (13 ready pull requests a day on GitHub) | 5x | 100x |
| --- | --- | --- | --- |
| REST calls an hour, gate App | Under 300 once the poll is a backstop (about 1,350 worst case today) | Under 1,000 | Over budget: reads must come from webhook payloads alone, and installs scale only past 20 repositories |
| Content calls an hour, agent App | Not measured. At most 150 calls a push, but text files ride in their tree's call (68 objects took 23 calls); most pushes are a few calls, so tens an hour | Inside 300 unless many large pushes share an hour; the relay then sends new branches to GitLab | Over GitHub's 500: pushes would need the git protocol from an address of our own, or more of the work on GitLab |
| Changes of `main` a minute | Far under 1 | Under 1 | Batched landings: one push carries many |
| Effort to build | About 12 small PRs, one thread each | Same | Plus the 100x redesigns above |

## Risk changes

Lower. End users are not touched: this is the dev plane. It lowers the
chance that GitHub limits, bans or suspends the identities that land and
deploy every product, which is what would delay a fix reaching users.
The pane page shows counts, times and GitHub's own error text, never a
token.

## Downsides

- The poll backstop at 10 minutes means a missed webhook costs up to 10
  minutes, not 2, until the redelivery sweep (order 80) is live. That is
  why order 90 waits for it.
- One write a second makes a 60-object push take a minute. Most pushes
  are a handful of objects.
- Three rows rest on inference (what counts as content, the `main` rate,
  the front door). They are marked, and the ledger will show whether
  GitHub's answers agree.
- Half of GitHub's number is a judgment, not a GitHub rule. The single
  file makes it one line to change.
