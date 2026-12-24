---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Some recipes name an allergen only in a step, as something to serve with the dish, so the "Contains" line leaves it out. A reader with a wheat allergy sees no wheat on a dish that ends "serve with crusty bread". Found on 2026-12-24 by running the allergen lists in [`core/src/safety/foods.rs`](../core/src/safety/foods.rs) over every step:

- Bread, pasta, couscous or naan: days 2, 13, 43, 61, 72, 89, 289, 308, 316, 326, 329 and 361.
- Dairy: days 14, 265, 316 and 326.

Decide between listing the suggestion as an optional ingredient, so the shopping list and the allergens both have it, and a second line such as "Serving suggestions add: wheat". Clams, mussels, oysters and scallops aren't among the nine US allergens, so no page names them today; decide here whether to add "mollusks" for readers who avoid all shellfish.

The "Contains" line also stays silent on bought products that usually or often hold an allergen, because it lists only what is certain. The same check turned up these: naan (day 143, usually milk), deli or dressed coleslaw (28, 151 and 168, usually egg), dark chocolate (314, often milk), mortadella (162, sometimes pistachios), pappardelle (343, often egg) and vegetarian Worcestershire sauce (356, usually soy). Show them as "Check the label for", not as "Contains".

Done looks like: a test in `data_md` fails when a step names an allergen the page doesn't, with cooking words such as "roll up" and "the color of milk chocolate" left out.
