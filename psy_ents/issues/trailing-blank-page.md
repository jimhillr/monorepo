---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Both decks, `The Psy Ents.md` and `The Psy Ents Go Climbing.md`, end with a `---` line after the last verse, so Marp makes an empty last page: `npx @marp-team/marp-cli@4.0.3 "The Psy Ents.md"` renders 3 pages, title, verse and a blank "Page 3 of 3". A child being read to turns to a blank page. Delete the trailing `---` from each deck, and add the "no empty page" check from [add-evals](add-evals.md) so it doesn't come back. Found by [the small_products audit](../docs/audits/2026-11-29-small_products-requirements-reality.md); the screenshot is in that audit's inbox folder.
