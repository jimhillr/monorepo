---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Bring `docs/threat.toml` up to date with fan feedback. Its summary says "No backend" and the one surface is the static site with `data = "public"`, but since BEAR-010 the page posts votes, exposures and free-text notes to the telemetry Worker, and a weekly workflow publishes them to the `feedback-data` branch. Add the feedback flow (the Worker as a dependency, the branch as where data lands, the `localStorage` A/B id) and threats for personal data in notes (information disclosure), abuse or spam published through notes, and forged votes skewing the A/B result, each with its mitigation, so THR-004 drift checks have something to hold it to. See the [risk audit](../docs/audits/2026-11-29-risk-risk.md), finding 3.
