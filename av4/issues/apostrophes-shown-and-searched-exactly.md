---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 95
added: 2026-12-24
---

After the port is done and in use (Jim, 2026-12-24): handle apostrophes and quotes properly everywhere. The original saves a name as typed but shows ? for each quote mark in the "Customer Update for" line and turns them into ? in Search, where ? matches any one character (AVF-023). Show the real character in that line and search for it exactly. Saved names already hold their apostrophes, so no stored data needs changing; check that against an imported database before closing this.
