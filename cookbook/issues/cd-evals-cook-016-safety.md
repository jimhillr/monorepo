---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-23
---

COOK-016 (recipes are safe to cook from) is a `must` with no eval in a production stage (EVL-004 warning; `verdicts.json` says `unknown`), so the cookbook's musts read 4 of 5. Its `recipe-safety.spec.ts` test only reads pages: tag it `@smoke` and add `cd` to the `recipe-safety-shown` eval, so production is checked for the allergen line, the guide note, the not-yet-kitchen-tested note and a safe temperature on a meat recipe. COOK-010 and COOK-014 have the same gap (`placeholder-recipes.spec.ts`, `book.spec.ts`) and can go in the same change; COOK-003 and COOK-004 are [cd-evals-cook-003-004](cd-evals-cook-003-004.md). See the [requirements-reality audit](../docs/audits/2026-12-23-cookbook-requirements-reality.md).
