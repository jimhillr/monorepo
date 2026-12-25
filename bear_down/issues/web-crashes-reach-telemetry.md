---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 31
added: 2026-12-24
---

Phase 3 of [deploy decision 0005](../../deploy/docs/decisions/0005-safe-to-deliver.md), item 12. Bear Down's web app reports no browser errors, so a crash on a fan's device after a deploy is unseen. Send uncaught errors, panics and files that fail to load to the telemetry Worker as `error` events with the `build`, the way [controlled_chaos/src/telemetry.rs](../../controlled_chaos/src/telemetry.rs) does: page path, message, build, nothing else. Put the sender in shared code so Cookbook can use the same one. It respects Do Not Track and Global Privacy Control as telemetry already does, sets no cookie and stores nothing on the device; add it to Bear Down's `docs/privacy.toml` and the privacy page's list of what is sent. Done when an e2e test that throws on a page sees one `error` event with the build, and a run with `DNT: 1` sees none stored.
