---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

COOK-003 (shopping list adds up) and COOK-004 (easy to use on a phone) are `unknown` in `verdicts.json` ("no production-stage results yet") only because their Playwright evals run in `ci` alone. Tag `web/tests/shopping-list.spec.ts`, `mobile-header.spec.ts` and `sidebar-mobile.spec.ts` `@smoke` (they only read pages) and add `cd` to the `shopping-list-page` and `mobile-sidebar` evals in `evals.toml`, so both requirements are judged on production. That takes the cookbook from 4 to 6 of 9 requirements met. See the [requirements-reality audit](../docs/audits/2026-11-29-cookbook-requirements-reality.md).
