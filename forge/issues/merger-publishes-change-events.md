---
kind: todo
priority: priority
tags: [agent-generated]
epic: Event hub
order: 30
added: 2026-12-23
---

Phase 3 of [operate decision 0004](../../operate/docs/decisions/0004-event-hub.md), on [the hub](../../operate/events/README.md): bind it as `EVENTS` and call `publish` with an `Event` from the [envelope crate](../../operate/events/envelope/README.md). Two parts, typed by the shared envelope crate, with no title or other typed text. (1) The merger publishes `forge.change.landed` itself when it lands a change (Jim, 2026-12-23: "why wouldn't we just have merger write an event"), once for all forges, with the commit on `main`. It writes "landed, not yet published" into the landing's record before it moves `main`, publishes after, marks it published, and its next run publishes any still unmarked. The event ID comes from the commit on `main` so the hub drops a repeat, and a forge's later merged or closed webhook for a change the merger landed publishes nothing. (2) What people do on a forge still arrives by webhook: from the events the merger already cuts down for the relay ([`relay_feed.rs`](../merger/src/relay_feed.rs)), publish `forge.change.approved`, `forge.change.changes_requested`, `forge.change.closed` (closed by hand only) and `forge.checks.finished`. A failed publish never fails a landing or a webhook. GitLab's webhook events follow when [its webhooks land](relay-gitlab-status-from-webhooks.md). Tests cover the crash between landing and publishing and the late merged webhook. $0.
