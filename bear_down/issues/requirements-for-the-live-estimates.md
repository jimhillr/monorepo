---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Fans see three live features that no requirement describes: the live estimate of the season odds, "If today's scores hold" with its seeding, and "What if" on a game that is on (with games reordered by stakes). Their tests are filed under BEAR-015, which covers only how fresh a score is, so nothing says what an estimate must promise. "Pay less, miss some games" on Watch isn't in BEAR-013 either. Add a should requirement for the live estimates to [requirements.md](../docs/requirements.md) (always labeled an estimate, its age shown, taken down with a stale score, never changing a pick, scored against past games by the live chance scorecard), add the cheaper plans to BEAR-013, and move the existing evals in [evals.toml](../evals.toml) under them. Found by the [2026-12-24 audit](../docs/audits/2026-12-24-bear_down-requirements-reality.md).
