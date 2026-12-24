---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Version 4 art pipeline / Phase 1: build"
order: 25
added: 2026-12-22
---

Teach the drawing kit to feed `psy-ents art scaffold`: save each spread's SVG as `NN-spread.svg` (it only screenshots today) and tag what it draws with `data-layer` (`figure:<full name>` on every psy-ent and person, `front` on scenery in front of them, `diagram` on zooms, lenses and arrows, `powers` on the magic mirror and star streams, `eggs` on the hidden things); untagged stays `scene` ([psy_ents/cli README](../cli/README.md#scaffold)). A trial on Go Climbing spreads 2 and 3 (wrapping the kit's `E2` and `P2` figure helpers) gave clean per-character masks; spread 2 drifted 0.41% because the backpack front around Twig and Fern was untagged, which `front` fixes. Draw `powers` and `eggs` outside the kit's whole-picture watercolor filter, and with no filter of their own where the look allows, so the [book step](../cli/README.md#book) keeps them vector (today the filter turns each spread's into a 300 dpi picture), and save the book's back-page hidden thing as `clue.svg` for `--clue`. The version 2 kit is in [v2/tools/draw/](../v2/tools/draw/README.md); the version 3 kit, which the trial used, comes with [v3-books-into-the-repo](v3-books-into-the-repo.md). Done when `psy-ents art scaffold` runs on all of Go Climbing with no drift warning and no missing figures.
