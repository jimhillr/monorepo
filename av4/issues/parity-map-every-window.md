---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 172
added: 2026-12-26
---

Have the Windows driver write down every window of release 5.12.8 as it really is: an `av4-parity map` command that opens each window from the main window and saves its controls (kind, caption, place, tab order), its menus, and a picture. Jim runs it once on the demo and sends the folder back; it holds no data, only the program's own windows. Then correct [`parity/src/screens.rs`](../parity/src/screens.rs) from it (that list was read from the program's text, not from a running program), note which words Windows will not hand over (plain labels, grid cells), and note everything evaluation mode blocks beyond the ten-customer limit. This also settles the guesses left in [main-window-leftovers.md](main-window-leftovers.md) about the Backup Options box.
