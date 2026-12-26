---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 171
added: 2026-12-26
---

Prove the side-by-side suite's hands for Windows on a real Windows computer. The driver for release 5.12.8 ([`parity/src/classic.rs`](../parity/src/classic.rs), with every Windows call in [`parity/src/win32.rs`](../parity/src/win32.rs)) is written and builds for Windows, and has never been run: the sandbox cannot run the demo (Wine stops at start-up there). First run `av4-parity map` on the demo, then a short plan with `av4-parity run`, and fix what the first run shows. Things to look for, since each is a guess from how Visual Basic programs usually behave:

- Whether the main window is found (its title is taken to start with "AV4"), and what comes up before it in evaluation mode.
- Whether a posted button press reaches Visual Basic's buttons, tick boxes and choices, and whether a menu entry answers to its posted number.
- Whether message boxes and the "Your Name" question are standard Windows boxes, so they are answered and written down.
- Tabs: only a tab with an underlined letter is pressed today (Alt and the letter). The others need the map.
- Whether copying the database file while the program has it open gives a whole file, or whether an export must close the database first.
- How long a step really takes, and whether the quarter-second pauses are enough.

Also: make the plan's first step create its own new, empty database (today the person starts from one made by hand), refuse to run if the program has another database open, and add a CI check that builds the crate for Windows, since CI's clippy only sees the Linux build. Design: [decision 0003](../docs/decisions/0003-side-by-side-test-suite.md).
