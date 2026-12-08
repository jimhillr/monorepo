---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Merge gate roadmap / Phase 1: only the gate writes main"
order: 40
added: 2026-12-05
---

From the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md), phase 1. The numbers behind the latency note and the approvals finding were gathered by hand from the GitHub API. Have the coordinator record, for every landing: when it was approved, became ready, landed and was closed or marked merged; how many approvals it needed and how many were dismissed, with the forge's reason; commits and hours behind main; whether main changed the same project folders since its base; and whether Push Main went red on the landing commit. Serve the last 30 days from `GET /v1/coordinator` (or a sibling path) as JSON, within the Durable Object's free storage.

Done when the Goal table in the roadmap can be filled from one request, and a week of data confirms or corrects the finding that merge-base dismissals only follow a rewrite of main.
