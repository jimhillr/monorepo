---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-14
---

Two production smoke tests fail whenever the deployed Bears guide has no pick, which happens late in a week: deploy of 3fdfd36 ([Push Main CI/CD run](https://github.com/jimhillr/monorepo/actions/runs/49187657296)) built week 14 with 2 games (Sunday and Monday night), neither with a Bears rooting interest. `web/tests/live.spec.ts` "every pick shows the guide's own numbers" (BEAR-002, a must eval `page-shows-the-guides-numbers`) ends with `expect(checked, 'at least one pick to check').toBeGreaterThan(0)`, and `web/tests/csp.spec.ts` waits 60 s for `li.game .meter-fill`. Both are right on a stubbed guide but data-dependent against the live site. Fix: in the live run, when the served guide (`/rooting.json`) has no game with `champion.root_for`, read another team's guide that has one (`/teams/<team>.json`, `?team=`), or skip the pick checks with a reason while still checking every card renders and the CSP has no violations; the CSP test's meter check should key off a guide with a pick the same way. Never weaken the check on stubbed data. Evals stay red on every Bear Down deploy until this lands. $0, under 1 session.
