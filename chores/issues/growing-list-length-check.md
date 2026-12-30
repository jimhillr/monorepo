---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Files that merge"
order: 60
added: 2026-12-30
---

Hold FTM-101 in [files that merge](../../standards/docs/files-that-merge.md) with the audit, not only in review. A check of every Rust array would flag hundreds of lists that never grow, so compare with the base instead: warn when a change edits the stated length of a `const`, `static` or `let` array (`[T; 7]` to `[T; 8]`) and say to use a slice. `chores big-files` already reads the change against its base. Text only, no compile, so it adds under a second. Done when raising a stated length warns with the file and line, and a slice doesn't.
