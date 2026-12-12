---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-04 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). Live recipe pages show dietary tags nothing checks: `gluten-free` on Shrimp Summer Rolls (hoisin, soy sauce), Vietnamese Caramel Salmon (soy sauce), Weeknight Beef Tacos ("corn or flour tortillas") and Cheese Enchiladas ("all-purpose flour or cornstarch"); `dairy-free` on Honey Garlic Pork Chops (butter); `vegan` on Southwestern Quinoa Salad (honey). A reader with celiac disease or an allergy who trusts the tag is harmed. First PR: remove `gluten-free`, `dairy-free`, `vegan`, `vegetarian` and any nut tag from every recipe whose `Status` is not `tested` or `book-ready`. Then add a check in `core` (run by `mise run ci`) that fails when such a tag sits on a recipe whose ingredients match that tag's deny list, counting "or" alternatives, add the rule to `docs/content-format.md` and `docs/requirements.md`, and say on the page that tags are a guide. $0.
