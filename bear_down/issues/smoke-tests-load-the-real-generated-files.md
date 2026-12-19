---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Every production smoke test stubs the files the deploy generates: `teams.spec.ts` fulfills `/teams/*.json` with a relabelled copy of the committed sample, and `archive.spec.ts` fulfills `/archive/*`. So after a deploy no browser ever loads another team's real guide or a real past week, and the http evals on `rooting.json` only check that keys such as `"root_for"` and `"swing"` appear once. Add one `@smoke` test that does not stub them: load `/?team=KC`, check the page shows the Chiefs and as many `li.game` as the live `teams/KC.json` has games, each with a verdict and a non-empty why list; then open the newest entry of the live `archive/index.json`. Link it from BEAR-001 and BEAR-012 in `evals.toml` (and the archive requirement once [archive-requirement](archive-requirement.md) lands). Found by the [requirements-reality audit](../docs/audits/2026-12-05-bear_down-requirements-reality.md#2-production-checks-never-load-a-real-team-guide-or-past-week).
