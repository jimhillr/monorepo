---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-21
---

The gate stops a landing when a branch and `main` both changed one file in different places: it merges the file's content itself, then asks GitHub for the merged blob to send to GitLab, and GitHub has never seen it (`gitlab refused main: can't be sent what it lacks from github (GitHub has no file <sha>)`, [land_glue.rs](../merger/src/land_glue.rs) `blob`). Seen on [PR 1865](https://github.com/jimhillr/monorepo/pull/1865) on 2026-12-21 (`bear_down/cli/src/main.rs`); the only way out was merging `main` into the branch, which moves the head and needs Jim's approval again. Create the merged blob on GitHub first (`POST git/blobs`) or send it to GitLab from the gate's own copy, and add a test with a file both sides changed. $0.
