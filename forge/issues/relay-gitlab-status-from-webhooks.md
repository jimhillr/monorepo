---
kind: todo
priority: backlog
tags: [agent-generated]
epic: GitHub App rate limits
order: 25
added: 2026-12-20
---

The relay answers `GET /changes/<branch>[/checks]` for GitHub branches from webhook-fed records ([`change_feed.rs`](../../secrets/service/src/change_feed.rs), fed by the merger's [relay feed](../merger/README.md#relay-feed)), but GitLab branches still read GitLab every time. Add a GitLab project webhook for merge request and pipeline events (IaC in `infra`, its secret token set by the same IaC, never by hand), verified by the relay or the merger, cut down to the same `change` and `check` events (a pipeline becomes the one `pipeline` check `read_checks` reports today), and keep them in the same records. Build it in `forge/relay` if [phase 2](relay-worker-phase-2-build.md) has landed. Publish the same webhooks to the event hub too, as `forge/gitlab` events, the way [`forge_events.rs`](../merger/src/forge_events.rs) does for GitHub. $0.
