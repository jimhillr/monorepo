---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Event hub
order: 50
added: 2026-12-23
---

Phase 5 of [operate decision 0004](../../operate/docs/decisions/0004-event-hub.md), now that [the merger publishes](../merger/README.md#telling-the-event-hub). The relay's record of each change ([`change_feed.rs`](../../secrets/service/src/change_feed.rs)) is fed by a private call from the merger. Make it a subscription to the event hub instead (a `forge/subscriptions/` file), and remove the merger's `RELAY` feed binding, so the forge has one way out for events. Do it in `forge/relay` if [the relay has moved](relay-worker-phase-2-build.md). $0.
