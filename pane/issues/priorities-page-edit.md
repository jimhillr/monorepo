---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Work prioritization / Phase 4: edit priorities from pane"
order: 40
added: 2026-12-05
---

Pane's Priorities page edits `genai/priorities.toml` (sliders per project, status, `until` and note, each half checked against its cap, weeks to finish as Jim drags), and today Save copies a request Jim pastes in the project chat so an agent opens the PR. Make Save open that PR itself: a `POST /api/priorities` route on the pane Worker, behind Cloudflare Access, that checks the new file with `pane_model::priorities` and opens a `pane-edit` PR with the [pane App](generated-changes-app-and-schema.md) for Jim to approve (the file is a protected path, so the reviewer never approves it). Needs that App and its token from the broker first. Keep the copy button as the fallback when the route answers an error. See section 6 of the [work prioritization plan](../../genai/docs/plans/2026-12-work-prioritization.md).
