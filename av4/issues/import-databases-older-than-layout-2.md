---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 64
added: 2026-12-24
---

`av4_import` refuses a database that states layout 0 or 1 or no layout at all, and one in the older Jet 3 file format, and tells the person to open it once in their old AV4 first (docs/legacy/import.md). The original upgraded these itself (`Convert_Payments` and the early steps of `Gs_Upgrade_DB` in `Av4_Load.bas`). About a sixth of the databases in the original's archives are this old, most of them early copies. Decide with Jim whether any customer still has only such a file. If so: add the Jet 3 page and row layouts to `import/src/jet`, port the steps before layout 2, and build made-up databases for them.
