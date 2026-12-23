---
kind: todo
priority: priority
tags: [agent-generated]
epic: Event hub
order: 20
added: 2026-12-23
---

Phase 2 of [operate decision 0004](../docs/decisions/0004-event-hub.md): build the event hub as `operate/events`. A shared Rust crate for the envelope (CloudEvents field names) with one Rust type for each event type and no free text; a Worker with a resource ID whose Durable Object (SQLite storage) keeps the ordered log for 7 days; a `publish` Workers RPC method that only bound Workers can call; subscriptions read from `<project>/subscriptions/<name>.toml` at build time with a `chores` check and a `chores` listing of every subscription; delivery with Standard Webhooks headers (HMAC-SHA256, one declared secret for each subscription) over a service binding or HTTPS; retries with growing waits for a day, then park and alert through operate's rules; a pull read of events after a place in the log. Take the feed and batching code from `/mnt/project-files/pr-events-to-threads/2026-12-23-thread-events.patch` where it fits. IaC and Push Main deploy only, a `cost.toml` entry, a watchdog check and a load eval. $0.
