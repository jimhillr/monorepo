---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 25
added: 2026-12-25
---

Move every product's own checks and lights into the product ([planes](../docs/planes.md), rule 5; Jim, 2026-12-24: "product specific alerts and monitors belong with the product and pane should just surface a way to deal with them"). Bear Down live shows the way: its rules, words and fixes are in `bear_down/live/src/watch.rs`, and pane only reads the list. Left: (1) the product rows of `standards/repo-health.toml` (Bear Down live, Bear Down game day, Fan feedback export) move to a file in the product, beside its [identity file](../docs/product-identity.md), and `chores repo-health` and pane collect them, so a new product's light needs no change outside it; (2) look through `pane/` and `operate/` for other rules, pages and tables about one product and move those, leaving at most a small link to the product's admin page ([what belongs in pane](../../pane/docs/mission.md#what-belongs-in-pane)). Done when neither names a product in a rule.
