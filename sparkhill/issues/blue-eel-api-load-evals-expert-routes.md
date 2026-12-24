---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Give the experts' newer routes, `/api/questions`, `/api/start` and `/api/whats-new`, their load evals (PERF-101). Every `/api` route on main on 2026-12-23, `/v1/flags` and `/readyz` have one in [evals.toml](../evals.toml) (`api-*-under-load`), but these three landed the same day from other pull requests (1938, 2017 and 2019). Copy `api-feedback-under-load`, sign in as `EXPERT`, and add a year of questions and answers to [perf/seed.sql](../blue_eel_manage_worker/perf/seed.sql). The evals only read: the `POST` actions (saving a note, starting a session) wait for the `load` kind to send a body. Under 1 session, $0.
