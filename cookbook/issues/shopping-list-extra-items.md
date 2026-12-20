---
kind: todo
priority: backlog
added: 2026-12-20
---

Let a signed-in reader add their own items to a week's shopping list, for
things they need to buy on top of what the week's recipes call for (milk,
coffee, snacks). Jim, 2026-12-20: "augment the shopping list if there are
additional things we need to buy on top of the standard list. This would
only work for a logged in user not an anonymous user."

- Only signed-in readers see the add box; an anonymous reader sees the plain
  list, as today.
- Each added item is kept per user and per week (D1, one database per
  product), and shows in the list under its aisle (`core::shopping::aisle_of`)
  beside the recipe items, marked as the reader's own, with a way to remove it.
- An added item that names something the recipes already need (same
  `item_key`) joins that line instead of making a second one (COOK-003).
- Needs a requirement in `docs/requirements.md`, a privacy note (what is
  stored, how to delete it), and the authz grant for the reader role
  (`one-app-with-authz.md`).
