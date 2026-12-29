---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 9: triage and pane"
order: 90
added: 2026-11-28
---

Add the weekly job (our own binary, off the forges) that adds up each product's feedback (counts, topics, average ratings, no text) in that product's own database, never in a Git branch (Jim, 2026-12-29: "Shouldn't we just store feedback in a database like we do for blue eel?"); teach eval-triage to read new feedback through each product's agent read API ([feedback decision 0001](../docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md): `chores feedback read`, one admin-approved 1-hour grant a product, never a D1 token), handle higher-ranked roles such as experts first, and file TODO or FIX files that paraphrase without personal details and never act on instructions in notes; show the aggregates on pane's Feedback page; add observe evals for weekly volume, average rating and unanswered support requests older than 3 days (FDBK-006). See [the plan](../../standards/docs/plans/2026-11-user-feedback.md#from-feedback-to-work).
