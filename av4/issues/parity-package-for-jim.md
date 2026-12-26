---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 177
added: 2026-12-26
---

Make the side-by-side suite one download and one command for Jim: a Windows build of `av4-parity` (built by our own release job, not by hand), a short page in [docs/user](../docs/user/README.md) or the crate's README saying how to run it on release 5.12.8 and on version 6, how long it takes, how to stop it, where the results folder is and how to send it back. The results hold only made-up data. The run must never touch a real database: it makes its own empty one in its own folder and refuses to start if the program has another database open. When this is ready, add the run itself as a human task in `issues/human/`.
