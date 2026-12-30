---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Files that merge"
order: 20
added: 2026-12-30
---

Adding a page to Blue Eel means adding it to parallel lists: `ROUTES` in `blue_eel_cloudflare/src/site.rs`, `PAGES` and the test's `words` in `blue_eel/src/prerender.rs`, the title and `ALL` in `blue_eel/src/components/page_head.rs`, and `View::ALL` in `blue_eel/src/actor.rs`. These were the three files that collided most in [the survey](../../forge/docs/research/2026-12-file-collisions.md) (2026-12-30). They no longer state their length, but two new pages in the same spot still conflict, and `words` matches `PAGES` only by position, so a merge in the wrong order fails a test.

Give each page one entry holding its file, path, title, description, whether it is indexed and its test words, and build the lists from those (FTM-104 in [files that merge](../../standards/docs/files-that-merge.md)). Done when a new page is one new entry and no other list changes.
