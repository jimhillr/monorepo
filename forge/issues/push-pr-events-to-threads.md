---
kind: todo
priority: high
tags: [agent-generated]
epic: GitHub App rate limits
added: 2026-12-23
---

Tell the Claude thread that owns a `claude/*` branch when its change is approved, lands or closes, so it updates or closes itself and no stale approval ask reaches Jim (Jim, 2026-12-23: "I am pretty annoyed at how many PRs you are linking me that are already merged or approved").

**On hold (Jim, 2026-12-23 05:44 UTC):** the forge must not send to agents directly ("code smelly. What if we have multiple agents?"). A generic webhook layer in the relay, with something on the Claude side receiving webhooks, is being designed first (thread "Design a generic webhook relay for agents"). Build on what is below; don't ship the direct push.

## What a first build (branch `claude/pr-events-to-threads`, not opened as a PR) has

- `secrets/service/src/thread_events.rs` (pure, tested): `happened(before, after)` compares a branch's webhook-fed record and names new events: `approved` (a new approver of the **current** head; an approval of an older head is not one), `landed` (state `merged`, which the merger sets from `pull_request.merged`; gate landings show Merged since PR 1958), `closed` (closed unmerged). An `Outbox` keeps the last 200 events as a feed and batches pushes: first fire 60 s after the first event, then at most one every 3 min (20/hour), `Retry-After` honoured, auth errors trim the queue.
- `glue_feed::change_op` computes events on every `apply` (webhook) and `seed` (GitHub read) and stores them in the `changes` Durable Object; the object's alarm fires them. `BudgetObject` became `#[durable_object(alarm)]`.
- Routes: `GET /events?since=<ms>` (the feed, agent key or session token) and `POST /changes/<branch>/owner {"session":"session_...","thread":"cmsg_..."}` (ids only, prefix and alphanumerics checked, so no text reaches a prompt).
- chores: `creds change own|events`; `creds pr --thread cmsg_...` records the owner after opening (session from `CLAUDE_CODE_REMOTE_SESSION_ID`, `cse_<id>` becomes `session_<id>`).

The feed and the owner registry don't depend on how events are delivered and can land on their own: a thread or the coordinator reads `chores creds change events --since <ms>` before any approval ask.

## What was learned about delivery into Claude

- The only way found for an outside service to wake Claude is the Claude Code routines API: `POST https://api.anthropic.com/v1/claude_code/routines/<trig_id>/fire`, `Authorization: Bearer sk-ant-oat01-...` (a per-routine token only a person can generate at claude.ai/code/routines, shown once), `anthropic-version` header, body `{"text": ...}` up to 65,536 characters. Each fire starts a **new session** (no idempotency key); 30 fires/hour per routine, 100/hour per account; sessions use subscription usage and a session slot ([docs](https://platform.claude.com/docs/en/api/claude-code/routines-fire)).
- A session's own `watch_url` webhook only accepts deliveries signed by the artifact service, so our relay can't use it.
- Auto mode refused (twice, "Undermining Oversight") a thread creating a no-schedule task bound to the coordinator session. A routine Jim makes himself is the path that keeps him in control.
- `subscribe_pr_activity` needs a GitHub account connected to Claude, which Jim won't do (machine-identities).
- So a generic layer likely looks like: forge webhooks (and later other sources) go into one relay event log; one Jim-made routine is the single Claude-side receiver, fired in batches; its run routes each event to whichever agents subscribed (owner registry, or a subscription table keyed by branch/topic), so the forge never knows about agents.
