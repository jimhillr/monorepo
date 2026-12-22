---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 60
added: 2026-12-22
---

The gate holds a change whose LFS pointers name objects the store lacks ([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md) point 7). Before it moves any main, for each LFS pointer the change adds or changes, ask the LFS store over the gate's read-only service binding whether an object with that SHA-256 and size exists; if any is missing, hold the change with a note naming the files and telling the author to push them. Only pointer blobs are moved, so nothing else in landing changes. Coordinate with the gate's big-change work (thread "Teach the gate to land big changes") rather than duplicating it. Done when a unit test holds a change with a missing object, lands one whose objects exist, and the note text is checked.
