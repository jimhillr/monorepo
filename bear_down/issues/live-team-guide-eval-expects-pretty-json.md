---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

`live-guide-for-another-team` (BEAR-012) has failed all 16 times it has run (2026-12-01 to today), so BEAR-012 shows at-risk, but the guides are deployed: the deploy log of run [47493804464](https://github.com/jimhillr/monorepo/actions/runs/47493804464) writes `web/public/teams/KC.json` and `dx bundle` copies it as an asset. The eval looks for `"team": "KC"` (the CLI's pretty-printed spacing), and the live body is 28,099 bytes without it, most likely because dx's asset pipeline minifies JSON to `"team":"KC"`. The rooting.json evals pass only because they look for bare keys. First confirm with one GET of `https://jimhillr-bear-down.pages.dev/teams/KC.json` in a CI step or from a session that can reach pages.dev, then match the served form (or check `"KC"` near `"team"` without spacing). Found by the [requirements-reality audit](../docs/audits/2026-12-05-bear_down-requirements-reality.md#1-bear-012-is-at-risk-because-its-eval-expects-pretty-printed-json).
