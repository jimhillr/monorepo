---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

A week's plan hides the plan: on a 393 px phone, **Recipes This Week** on `/plan/52` starts 4,547 px down a 5,471 px page, after the staples and 56 shopping items, and nothing at the top says it is there. The seven dinners are what a reader opens the page for and are what the shopping list is for. In `web/src/components/plan.rs`, put the seven dinners first, then the staples and the list, or link to both at the top, and mark today's dinner. Update the "How to follow the week's plan" steps in the [user guide](../docs/user/README.md). Found by the cookbook actor's live-ux audit: [report](../docs/audits/2026-12-23-cookbook-live-ux.md).
