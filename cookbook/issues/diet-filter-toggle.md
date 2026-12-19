---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Add a diet filter to the Cookbook reader app so a reader can show only one kind of meal: heart healthy, Weight Watchers or vegetarian (Jim, 2026-12-19: "a toggle or something where you could choose. Say all heart healthy meals or all weight watchers meals or all vegetarian meals"). The filter narrows the plan, the sidebar and the recipe list to recipes with the chosen tag, shows how many match, and comes back off with one tap.

Build on the diet tags and their checks in [content-format.md](../docs/content-format.md#safety-checks) (COOK-016, PR 1723). `vegetarian` is already a checked tag, so it can ship first. The other two need care before they appear:

- **Weight Watchers:** "Weight Watchers" and "WW" are trademarks of WW International, and its Points values come from a proprietary formula. Read WW's trademark and terms of use before offering this option. If we can't name it or compute Points without a license, don't offer it (Jim's rule: never offer an option that breaks a vendor's terms); propose a neutral filter instead, such as lighter meals by calories per serving, and ask Jim.
- **Heart healthy:** in the US "healthy" and heart-health claims on food are regulated by the FDA. Define the tag from nutrition limits we can check from the ingredients (for example saturated fat and sodium per serving) or name it so it makes no health claim, and add a COOK-016 style check so the tag can't be wrong.

Done looks like: each offered filter has a tag rule in content-format.md and a check in `cookbook_core::safety`, the recipes are tagged, the filter works on phone and desktop with tests, and the user guide says what each filter means and that it is a guide, not medical advice.
