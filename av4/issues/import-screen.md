---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 66
added: 2026-12-24
---

The desktop app needs the screen that runs `av4_import::import_file` (docs/legacy/import.md): choose an `.AV4DB` file, ask before starting as the original's upgrade did, ask "Do you wish to update all baseline prices to zero?" for a database before layout 6 (default No), run the import into a new database file beside the old one, then show the report's notes in the original's words and the counts (rows per table, order rows left out, payments renumbered). On a refusal show the error's message as it is; the messages hold no customer data. The main window it opens from is `av4_desktop` (docs/legacy/main-window.md).
