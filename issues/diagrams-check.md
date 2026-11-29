---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Add a `chores diagrams` command, run by `mise run //:audit`, that checks the Markdown diagram rules a script can see in [standards/docs/diagrams.md](../standards/docs/diagrams.md): Mermaid diagram types outside DIA-102, `%%{init}%%` blocks and `style` lines (DIA-103), blocks without `accTitle` and `accDescr` (DIA-205), no text in the paragraph before a block (DIA-201), node and edge counts over DIA-202's limits (warning only), and an `.svg` in a docs folder with neither a sibling `.mmd` nor an embedded Excalidraw scene (DIA-301, DIA-302). Start with a baseline of existing findings that only shrinks, like the other audit checks.
