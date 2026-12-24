---
kind: todo
priority: priority
tags: [agent-generated]
epic: Event hub
order: 30
added: 2026-12-23
---

The rest of phase 3 of [operate decision 0004](../../operate/docs/decisions/0004-event-hub.md). The merger already publishes its own landings ([how](../merger/README.md#telling-the-event-hub)). What people do on a forge still arrives by webhook: from the events the merger already cuts down for the relay ([`relay_feed.rs`](../merger/src/relay_feed.rs)), publish `forge.change.approved`, `forge.change.changes_requested`, `forge.change.closed` (closed by hand only) and `forge.checks.finished` over the same `EVENTS` binding, typed by the shared envelope crate, with no title or other typed text. A forge's later merged or closed webhook for a change the merger landed publishes nothing: look its head up in the coordinator's `landed` list, as the approved head or as the commit on `main` (`SHOW_MERGED` moves the branch there), and in `outbox`, since the webhook can arrive before the landing's report. `forge.checks.finished` needs every check on the head, not the one a webhook names. A failed publish never fails a webhook. GitLab's webhook events follow when [its webhooks land](relay-gitlab-status-from-webhooks.md). Tests cover the late merged webhook. $0.
