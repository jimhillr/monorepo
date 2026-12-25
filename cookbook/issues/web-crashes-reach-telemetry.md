---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 32
added: 2026-12-24
---

Phase 3 of [deploy decision 0005](../../deploy/docs/decisions/0005-safe-to-deliver.md), item 12. Cookbook's web app reports no browser errors to telemetry (it loads PostHog, which is for replay). After [Bear Down's sender](../../bear_down/issues/web-crashes-reach-telemetry.md) lands in shared code, use it in Cookbook: uncaught errors, panics and files that fail to load become `error` events with the `build`. Add it to what Cookbook's privacy page says is sent. Done when an e2e test that throws on a page sees one `error` event with the build.
