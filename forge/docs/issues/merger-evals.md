---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`forge/merger` deploys on every push through Push Main CI/CD (it has a `DEPLOY_URL`), but forge has no `evals.toml` or `docs/requirements.md`, so the cd evals check nothing after a deploy and `evals check` never sees it. Add forge requirements for the merger (it only merges approved MRs whose gate passed on that commit, it never writes from a request, it stays under 50 subrequests a run), point `cargo` evals at the `decide` tests, and add `http` evals for `/health` (200), `/version.json` (names main's commit) and a `POST /` that writes nothing (404). Found by the [services audit](../../../standards/docs/audits/2026-11-29-services-pattern-drift.md#6-two-dev-plane-workers-with-no-evals-or-threat-model), finding 6.
