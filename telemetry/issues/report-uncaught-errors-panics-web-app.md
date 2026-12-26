---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Feedback on every change
order: 200
added: 2026-11-26
---

Report uncaught errors and panics from each web app to an endpoint on that app's own origin, stored as its tenant (decision 0021), not to the shared `telemetry` Worker (planes rules 1 to 3, `standards/docs/planes.md`; rewritten by the [planes actor](../../standards/docs/audits/2026-11-29-planes-pattern-drift.md#3-an-open-issue-sends-every-web-app-to-the-shared-worker)). Post a `deploy` event (project, commit, PR) from the deploy domain on every production deploy; the dev plane may call any plane. Wait for `telemetry/issues/planes-decide-telemetry-plane.md` to settle the shape.
