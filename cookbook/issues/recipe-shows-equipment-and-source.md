---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

The book prints each recipe's equipment and where it came from; the recipe page, the one people cook from, shows neither. 182 of 365 files have an `## Equipment` section (the pot roast needs a "Large Dutch oven with a lid") and all 365 have a `Source:` crediting the cook who inspired it, but `web/src/components/recipe.rs` reads neither field, nor `Yield:`. Show equipment next to the ingredients, the yield with the servings, and the source as a credit with its link at the end, opened safely (`rel="noopener noreferrer"`), with tests. This credits other cooks in the place readers actually see. Found by the cookbook actor's live-ux audit: [report](../docs/audits/2026-12-23-cookbook-live-ux.md).
