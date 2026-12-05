---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The first load of any page downloads the whole book: `data_md/build.rs` `include_str!`s all 365 recipes and 53 plans into the wasm, which is 1.76 MB (about 593 KB brotli). With the 13 KB of JS that is about 606 KB, over WEB-304's 600 KB budget for JS and wasm, and a mobile Lighthouse run measures LCP 4.7 s on the home page and 5.2 s on a recipe (WEB-303 asks for 2.5 s; performance 78 and 55 against WEB-302's 90). Serve each recipe and plan as its own static file (the `.md` copies WEB-203 wants, or JSON) and fetch only the one shown, or prerender the pages (see `web-standard-public-recipes.md`), so the wasm carries code only. Record the before and after sizes in the PR. Evidence in the [web actor report](../docs/audits/2026-11-29-web-live-ux.md).
