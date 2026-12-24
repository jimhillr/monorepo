---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Version 4 art pipeline / Phase 1: build"
order: 20
added: 2026-12-23
---

Add version 3 of the picture books, which Jim finalized on 2026-12-23 ("all approved. psy-ents v3 is finalized"), under `psy_ents/v3/`. It is twenty books and so far lives only in the Claude project files, in `psy-ents/v3/`: `books/` (about 430 MB of PDFs and pictures), `manuscripts/`, `art-source/` (the drawing scripts), `words-v3.md`, `new-book-outlines.md`, `proposal.md` and `nits.md` (the rules Jim's review of book 1 taught the build). The PDF, PNG and JPEG files go in as Git LFS files from the start ([big files](../../standards/docs/big-files.md)); leave out `before-book-1-nits/`, `samples/` and the two joined PDFs, which can be rebuilt. Push in pieces: the relay takes at most 4 MB and 150 GitHub calls a push. Add Jim's version 3 choices to [decision 0001](../docs/decisions/0001-picture-book-series.md). Done when `psy_ents/v3/` is on main, `chores big-files` passes and one version 3 PDF fetched from the store matches the project file.
