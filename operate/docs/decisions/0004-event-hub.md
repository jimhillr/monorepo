# 0004. An event hub between the services that see things happen and whoever wants to know

- Status: Proposed (accepted when Jim approves the PR that adds it)
- Decided by: Jim
- Date: 2026-12-23
- Asked by: Jim, 2026-12-23 05:35 UTC: "What's the status on github
  webhooks to agent flow? I am pretty annoyed at how many PRs you are
  linking me that are already merged or approved." And at 05:44 UTC, on
  the first plan (the forge relay calling a Claude scheduled task): "it
  means forge is sending things out directly to agents. That is code
  smelly. What if we have multiple agents? Why can't we have something in
  claude handle the receipt of webhooks? Does claude support a webhook
  endpoint and then we can just have a generic webhook framework in relay
  that forwards events."
- Related: [operate decision 0003](0003-job-engine.md) (the job engine,
  the same kind of dev-plane service), forge
  [0014](../../../forge/docs/decisions/0014-app-only-push-through-broker.md)
  and [0015](../../../forge/docs/decisions/0015-relay-in-forge.md) (the
  forge relay), genai
  [0003](../../../genai/docs/decisions/0003-claims-in-the-repo.md) ("make
  this a generic api ... Agents would just be one consumer"), secrets
  [0006](../../../secrets/docs/decisions/0006-one-key-per-workload-named-after-it.md),
  risk [0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md).

## Context

Threads and the coordinating agent learn that a pull request was
approved, landed or closed only by asking. When sessions are capped or
busy they ask late, and Jim gets asked about changes he already handled.
The forge already hears about every change at once: the merger receives
the `jimhillr-gate` App's webhooks and forwards cut-down events to the
relay's record ([`change_feed.rs`](../../../secrets/service/src/change_feed.rs)),
which answers `GET /changes/<branch>`. Nothing pushes those events on.

The first fix (thread "Push PR events to owning threads", paused; its
draft is the patch named under Phases) had the relay call Claude's API
itself. That puts one agent vendor's wake-up call, its token and its
hourly limit inside the forge. A second agent vendor, or a second kind
of event (a failed job, a deploy, a support request), would each add
another special case.

### What Claude can receive (checked 2026-12-23)

From [Claude Code's scheduled tasks docs](https://code.claude.com/docs/en/routines)
(scheduled tasks were called routines):

| Way in | What it is | Why it is not enough by itself |
| --- | --- | --- |
| A general webhook endpoint | Does not exist. Claude has no address that takes another service's webhooks as they are. | Nothing to point a forge at. |
| GitHub trigger on a scheduled task | Claude's own GitHub App listens for pull request, release and issue events. | GitHub only (no GitLab, no third forge). Every event starts a new session. Events past an hourly cap are dropped. It needs Claude's GitHub App on the repository, and it is the forge talking straight to one agent vendor again. |
| API trigger on a scheduled task | `POST https://api.anthropic.com/v1/claude_code/routines/<id>/fire` with that task's own bearer token, a beta header and a body of `{"text": "..."}`. | This is the only way in for an outside service, but it is not a webhook receiver: no forge can send that shape. 30 calls an hour for each task, 100 an hour for the account, no overage. Only Jim can make the token (web only). The API is a research preview and may change. The text reaches Claude marked as untrusted data. |

So something of ours has to stand between any sender and Claude. The
question is what, and who owns each part.

## Options

| Option | Who knows about agents | A second agent vendor | A second kind of event | Money |
| --- | --- | --- | --- | --- |
| A. The forge relay calls Claude's API (the first plan) | The forge | A second special case in the forge | A second special case somewhere else | $0 |
| B. Claude's GitHub trigger | GitHub and Claude | Each vendor's own GitHub App | Not possible | $0, plus a new session for every event |
| C. A generic webhook sender inside the forge relay, with Claude as one target | The forge relay's target list | A new target | The forge would carry events that are not forge work | $0 |
| **D. An event hub in operate, and an agent inbox in genai that subscribes to it (chosen)** | **Only genai** | **One more entry in the inbox** | **A new sender calls the hub; nothing else changes** | **$0** |
| E. Pull only: no push, sessions check before they ask | Nobody | Nothing to do | Nothing to do | $0, but this is what failed on 2026-12-23 |

C is the closest to what Jim sketched. D keeps its shape and moves it out
of the forge, for the reason Jim gave when the relay itself moved out of
secret management (forge decision 0015): a service does one domain's
work. The forge relay is the agents' door to the forges. Passing events
between any two services is not forge work, and operate already owns the
job engine and who is told when something changes.

## Decision

Senders publish to the event hub, the hub delivers to subscribers, and
the agent inbox is the one subscriber that wakes agents.

```mermaid
flowchart LR
    accTitle: Events go from senders through the event hub to subscribers
    accDescr: The forge merger publishes its own landings and the review and check events it hears from forge webhooks, and with the job engine publishes them to the event hub in operate, which sends signed webhooks to the agent inbox in genai and to other subscribers, and the agent inbox wakes the Claude coordinating agent, which tells the owning thread.
    GH[GitHub webhooks<br/>reviews, checks] --> M[forge merger<br/>lands changes]
    GL[GitLab webhooks<br/>reviews, checks] --> M
    M -- publish --> H[event hub<br/>operate]
    J[job engine] -- publish --> H
    D[deploys, feedback, pane] -. later .-> H
    H -- signed webhook --> I[agent inbox<br/>genai]
    H -- signed webhook --> O[other subscribers<br/>pane, alerts]
    I -- fire API --> C[Claude coordinating agent]
    I -. later .-> A[Antigravity]
    C --> T[owning thread]
```

1. **Senders publish, and know nothing about who listens.** A service
   that sees something happen calls `publish` on the event hub and is
   done. No sender names an agent, holds an agent's token or knows an
   agent's limits.
   - **What a service does itself, it publishes itself (Jim,
     2026-12-23).** "Since merger knows when it merges stuff, why
     wouldn't we just have merger write an event rather than go all the
     way around the horn through github -> webhook -> forge/relay ...
     Then it would be forge agnostic as well right?" The merger lands
     every change, so it publishes `forge.change.landed` at the moment
     it lands one: once, with the commit on `main`, which is the same on
     every forge. No forge's webhook is in that path.
   - **What a person does on a forge still starts as that forge's
     webhook.** Approved, changes requested, closed by hand and check
     results happen on GitHub or GitLab, so the merger hears of them by
     webhook and turns each forge's version into the same event type.
   - **A landing is never lost and never told twice.** The merger writes
     "landed, not yet published" into the landing's own record before it
     moves `main`, publishes after, and marks it published. Its next run
     publishes any that are still unmarked, so a crash in between only
     delays the event. The event's ID is made from the commit on `main`,
     and the hub drops an ID it already holds, so a repeat is harmless.
     When a forge later sends its own merged or closed webhook for a
     change the merger landed, the merger finds the landing record and
     publishes nothing.
2. **The event hub is a small dev-plane Worker in `operate`**
   (`operate/events`, with a resource ID from `chores resource-id new`).
   It keeps an ordered log of events in a Durable Object with SQLite
   storage (compared below) and delivers each one to every
   subscription that asked for its type. It never looks inside an event
   beyond its type and source.
3. **Events are small, typed and hold no free text.** One envelope for
   all of them, with the [CloudEvents](https://cloudevents.io) field
   names so no format is ours alone: `id`, `source` (`forge/github`),
   `type` (`forge.change.approved`, `forge.change.landed`,
   `forge.change.closed`, `forge.change.changes_requested`,
   `forge.checks.finished`), `time`, `subject` (the branch) and `data`
   (numbers, commit IDs, states and links, and since 2026-12-28 the paths
   a landing changed, in plain characters only). Never a title, a description,
   a comment or anything a person typed: the repository is public, and
   text a stranger can write must not reach an agent as if it were an
   instruction. Each type is a Rust type in a shared crate, so a sender
   and a subscriber can't disagree about a field.
4. **Subscriptions are files in the repo.**
   `<project>/subscriptions/<name>.toml`, owned by the project that
   listens: the event types, where to send them, the secret that signs
   them (by name, never a value), and how to batch. `chores` checks them,
   so every listener is reviewed and visible, the same way job files and
   scheduled tasks are.
5. **Delivery follows the [Standard Webhooks](https://www.standardwebhooks.com)
   rules.** Each delivery is an HTTPS POST with `webhook-id`,
   `webhook-timestamp` and `webhook-signature` (HMAC-SHA256 over the ID,
   the time and the body, one secret for each subscription). A subscriber
   refuses a bad signature or an old time and drops an ID it has seen.
   The hub retries with growing waits for a day, then parks the delivery
   and tells operate's alert rules. HMAC-SHA256 with a 256-bit secret
   stays safe against a quantum computer, so it meets risk decision 0002.
   Between Workers on the same account the hub delivers over a service
   binding with the same headers, so no public address is needed.
6. **Push and pull read the same log.** Each subscription has a place in
   the log. A push moves it forward; a subscriber that was down, or one
   that can't be pushed to, reads `events after <place>` and catches up.
   Nothing is lost when a limit is hit, only late. The log keeps 7 days.
7. **The agent inbox is a small Worker in `genai`** (`genai/inbox`),
   and it is the only place that knows agent vendors. It subscribes like
   anyone else. For each vendor in [`genai/agents/`](../../../genai/agents/README.md)
   it holds that vendor's way to be woken and its limits. For Claude that
   is the fire API above: the inbox gathers events for up to two minutes,
   sends them as one short call of plain lines
   (`landed 1964 claude/x`), stays under 20 calls an hour, and leaves
   anything over that for the next call. A vendor with no way to be
   woken (Antigravity today) reads the same events by pull when its
   orchestrator next runs. Adding a vendor is a profile entry and one
   small module in the inbox; no sender and no hub change.
8. **Only events that change an ask wake an agent.** The inbox's
   subscription takes approved, changes requested, landed and closed.
   Check results stay in the relay's record, which threads already read,
   so a busy day costs tens of wake-ups, not hundreds.
9. **On Claude's side, one scheduled task receives the call.** Its
   prompt says: for each line, withdraw any ask to Jim about that change
   and tell the thread that owns it. It is written up in
   `standards/docs/scheduled-tasks/` like every other task (no hidden
   crons). Jim creates its API token, which only he can do, and it goes
   into the inbox through the approved secret-write path, as that
   workload's own key (secrets 0006). Whether the call wakes the
   coordinating agent's own session or starts a short new one is settled
   in that phase; the first costs no extra session slot and is preferred
   if Claude allows it.
10. **The check before every ask stays.** Before any thread or the
    coordinating agent asks Jim about a change, it reads the change's
    state from the relay first. The push makes stale asks rare; the
    check makes them impossible to send. It becomes a `chores` command
    so it is one step, not a habit.

### Where the log lives

The hub needs four things from its store: events in one order, a retry
later without anyone calling in, a subscriber catching up from its place
in the log, and several subscribers each getting every event.

| Store | One order | Retries and parked deliveries | Catch up by pull | Several subscribers | Money |
| --- | --- | --- | --- | --- | --- |
| **A Durable Object with SQLite storage (chosen)** | Yes: one object handles one call at a time, so two events can't cross | Its own alarm wakes it for the next retry; a parked delivery is a row | Yes: "events after row N" | A place in the log for each subscription, one copy of each event | $0 inside Workers Paid |
| Cloudflare Queues | Not promised: the [docs](https://developers.cloudflare.com/queues/) promise delivery at least once, not order | Built in, with a dead letter queue, and the best of the three at this | No: a message is gone once it is taken, and the free plan keeps it 24 hours | One queue for each subscription, and the hub copies every event into each | $0 at our size (three operations a message, 10,000 a day free) |
| Cloudflare D1 | Yes, by row number, but two Workers calls can deliver at once, so the hub needs its own lock for each subscription | None of its own: a Cron Trigger each minute would drive them | Yes | The same as the Durable Object | $0 |

Queues is ruled out by the two things Jim's problem needs most: a late
or capped listener must be able to catch up, and "approved" must never
arrive after "landed". D1 would work. It loses because it has no timer
and no one-at-a-time promise, so the hub would add a cron and a lock to
get what the Durable Object gives for nothing. Jim chose D1 for pane's
results on 2026-12-23 because pane needs D1 anyway and people query
those results; nothing else in the hub needs D1, and nobody queries the
log except through the hub's own read.

The tables are plain SQLite either way, so the choice is cheap to change:
the same schema moves to D1, or to a SQLite file on the self-hosted
seat, by copying rows. The Queues figures are from Cloudflare's changelog
and docs index as found by search on 2026-12-23; the docs site itself
could not be opened from the session.

## Phases

Each is one PR and one issue file, in this order. Phases 1 and 4 alone
stop the stale asks; 2, 3 and 5 make them go away without waiting.

1. `chores` check before an ask: done, `chores creds change ask <branch>`
   ([`ask.rs`](../../../chores/src/ask.rs)), with its rule in
   [forge/AGENTS.md](../../../forge/AGENTS.md).
2. The event hub: the envelope crate, the log, subscriptions as files,
   signed delivery, retries, pull
   (built: [operate/events](../../events/README.md), with
   [the file format](../subscription-format.md)).
3. The merger publishes to the hub: its own landings directly, and review,
   close and check events from GitHub's webhooks (built:
   [the merger](../../../forge/merger/README.md#telling-the-event-hub)).
   GitLab's follow when its webhooks land
   ([issue](../../../forge/issues/relay-gitlab-status-from-webhooks.md)).
4. The agent inbox with the Claude module, the scheduled task and its
   doc ([issue](../../../genai/issues/agent-inbox-worker.md)).
5. The relay's own record becomes a subscriber of the hub instead of a
   private feed from the merger
   ([issue](../../../forge/issues/relay-record-subscribes-to-the-hub.md)).

The paused thread's draft
(`/mnt/project-files/pr-events-to-threads/2026-12-23-thread-events.patch`,
branch `claude/pr-events-to-threads`) has an events feed, a record of
which session owns a branch and batched sending, all inside the relay.
Phase 2 can take its feed and batching code; phase 4 can take its owner
record if routing through the coordinating agent proves too slow.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 30 projects, about 60 changes a day, about 250 events a day) | $0 (inside Workers Paid, already on) | Claude's 30 fire calls an hour for each task: batching keeps it under 20 | 5 PRs to build; each wake-up is one short coordinating-agent turn, about 40 a day |
| 5x (about 1,250 events a day) | $0 | The same 30 an hour: batches get bigger, not more frequent | One small PR for each new sender or subscriber |
| 100x (about 25,000 events a day) | $0 to about $1 (Durable Object requests past the included amount) | Claude's hourly cap: one coordinating agent can't route that many, so the inbox would need one task for each product or plane | A sharding change, one or two PRs |

## Downsides

- Two new small Workers to watch. Each adds its watchdog check in the PR
  that deploys it.
- Three hops instead of one, so a wake-up arrives up to about two minutes
  after the event (the batching wait). That is far inside the time Jim
  takes to read an ask.
- Claude's fire API is a research preview with a dated beta header. A
  change there breaks only the inbox's Claude module, and the pull path
  and the check before every ask still hold while it is fixed.
- Jim has one step no code can do: create the scheduled task's API
  token.

## Revisit

- If Claude ships a real webhook endpoint, the inbox's Claude module
  shrinks to a subscription pointed at it.
- If a subscriber outside Cloudflare appears (the self-hosted seat), turn
  on delivery over public HTTPS, which the signing already covers.
- If wake-ups cost more credits than the stale asks did, narrow the
  inbox's subscription to landed and closed.
