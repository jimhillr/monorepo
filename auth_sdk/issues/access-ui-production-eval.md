---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

AUTH-001 and AUTH-002 ([requirements](../docs/requirements.md)) are `must`s with only `ci` evals, because the People and access page ships inside each management app, not on its own. When the first app mounts it (Blue Eel's Experts page, sparkhill phase 3c), add production evals in [evals.toml](../evals.toml): an `http` eval that `GET`s the app's `/api/access` with no token and expects 401 with no email in the body, and a `judge` eval that signs in as a non-admin test account and checks the page is refused. Why: every `must` needs a production-stage eval (EVL-004, [evals.md](../../standards/docs/evals.md)).
