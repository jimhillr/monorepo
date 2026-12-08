---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Name check / Phase 0: backfill"
order: 5
added: 2026-12-06
---

Run the [name check](../standards/docs/name-check.md) on every name already shown to users and commit one `docs/names/<slug>.md` record each, in the owning project: the product and app names (Bear Down, Blue Eel, Sparkhill, Cookbook, Cahokia, Controlled Chaos, Homer, Bogan, Pane, Royalty, Psy Ents, My Lang, Luggage, Starcraft, Profiles), the `jimhillr` brand, and the Bear Down team rallying cries (one third-party record linking [Bear Down decision 0014](../bear_down/docs/decisions/0014-team-rallying-cries.md), plus a language check of each cry). Flag likely findings early: "Bogan" is Australian slang for an unsophisticated person, and "Starcraft" is a registered game mark. Any conflict or offensive meaning goes to Jim as a `needs-human` PR (NAM-104); a needed rename becomes its own issue in the project. One PR per product keeps PRs small.
