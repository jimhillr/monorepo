---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 33
added: 2026-12-24
---

Phase 3 of [deploy decision 0005](../../deploy/docs/decisions/0005-safe-to-deliver.md), item 13. Blue Eel reports no browser errors, children use it, and it promises to be analytics-free. Before any code: write up, for Jim as risk reviewer, whether a crash report (page path, scrubbed message, build; no ID, no cookie, IP address never stored) fits that promise and the guardian consent wording, what could leak into a message (a learner's name in an error text, a setup link in a path) and how the sender would strip it, and whether it should be sent only for signed-in adults or not at all. Offer the choice with costs: send crash reports for everyone, for adults only, or never (rely on the server's [answer counts per version](../../telemetry/issues/answer-counts-per-version.md)). This to-do ends with Jim's choice written into a sparkhill decision; building it is a new to-do. Until then Blue Eel sends none.
