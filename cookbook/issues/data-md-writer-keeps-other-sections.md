---
kind: fix
priority: backlog
tags: [agent-generated]
epic: "Management app / Phase 4: saving as content PRs"
order: 35
added: 2026-12-05
---

`MarkdownRecipeStore`'s writer (`write_recipe_file` in `data_md/src/lib.rs`) rewrites a recipe file from the `Recipe` alone, so any section the parser doesn't read, such as `## Notes`, is lost on save even though [content-format.md](../docs/content-format.md) says other sections are kept. Before the management app saves through [content PRs](manage-content-prs.md), make a save keep every section and line it doesn't own (or read `## Notes` into the model), with a round-trip test on a file that has one.
