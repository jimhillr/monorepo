---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-06
---

Every recipe in [content/](../content/) except week 50's is still generated filler (`Status: placeholder`), so the weekly menu is unusable (Jim, 2026-12-06: "This week's menu was not useable"). Replace them one week per PR with real recipes found on the web, following [Recipes found on the web](../docs/content-format.md#recipes-found-on-the-web): our own words, the source credited with a link, `draft` status, everyday American-supermarket ingredients, a varied week and a real theme. Always do the next week on the calendar that still has placeholders first (week 51 after week 50, then 52, 53, 1, 2 ...), and lower `DUPLICATE_TITLE_BASELINE` in [data_md/tests/integration_test.rs](../data_md/tests/integration_test.rs) as titles stop repeating. Delete this file with the PR that leaves no `Status: placeholder` in content/.
