---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Version 4 art pipeline / Phase 1: build"
order: 20
added: 2026-12-23
---

Add the finished version 3 books, which Jim finalized on 2026-12-23 ("all approved. psy-ents v3 is finalized"), under `psy_ents/v3/`. The words, scripts and nit log are [already there](../v3/README.md). The books are in the Claude project files, in `psy-ents/v3/books/`: per book three PDFs (to `v3/books/`) and 14 wordless pictures (to `v3/art/`), about 308 MB in all, laid out like version 2. They go in as Git LFS files from the start ([big files](../../standards/docs/big-files.md)); leave out `before-book-1-nits/`, `samples/`, the contact sheets and the two joined PDFs, which can be rebuilt. Done when they are on main, `chores big-files` passes and one version 3 PDF fetched from the store matches the project file.
