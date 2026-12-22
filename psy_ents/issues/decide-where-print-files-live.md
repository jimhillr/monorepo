---
kind: todo
priority: backlog
tags: [agent-generated, needs-human]
added: 2026-12-22
---

The eleven print PDFs, the eleven review PDFs, the one 143-page review PDF and the 300 dpi PNGs of the art (about 90 MB together) are not in the repo. They sit in the Claude project files under `psy-ents/books/`. `*.pdf` is tracked by Git LFS (`.gitattributes`), and agent pushes through the relay skip LFS, so a thread cannot add them. They are build outputs of the words in `psy_ents/manuscripts/` and the art in `psy_ents/art/`. Jim to decide: keep them out of git and rebuild them once the drawing tool is ported ([port-drawing-tool-to-rust](port-drawing-tool-to-rust.md)), or store them somewhere durable such as an R2 bucket.
