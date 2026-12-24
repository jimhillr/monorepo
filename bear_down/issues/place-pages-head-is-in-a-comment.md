---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-23
---

`/schedule`, `/watch` and `/how-it-works` are served with no title, description, canonical, icon or Open Graph tags that a browser or crawler can see ([audit 2026-12-23](../docs/audits/2026-12-23-bear_down-live-ux.md), finding 1). `page()` in `cli/src/places/mod.rs` sets the title with `set_between(html, "<title>", ...)`, which finds the first `<title>` in `web/index.html`: the one inside the comment "dx 0.7 inserts [web.app].title from Dioxus.toml inside <title>; ...". It overwrites the rest of that comment, its `-->` included, so everything up to the next `-->` is commented out. Reword the comment so it holds no tag, make `set_between` fail when its match is inside a comment, and test the pages by parsing them (or with comments stripped): `each_page_is_the_index_with_its_place_prerendered` passes today because it only looks for the text. Done when `document.title`, the description and the canonical are right on the three pages with JavaScript off, and Lighthouse's `meta-description` passes on `/watch`.
