---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Review dashboard epic / Phase 5: actions"
order: 190
added: 2026-11-26
---

Add an `/api/edits` route to the pane Worker that writes a new issue file into a chosen `issues/` folder (or `issues/human/`) at the tip of `main` and commits it to the open `pane-edit` PR, or opens a new ready-for-review PR labelled `pane-edit` from a `pane/edits-<date>` branch. Have the System page's **Flag this** (`pane/web/src/system/flag.rs`) file its to-do through it instead of copying it. Validate the file against `standards/docs/issue-management.md`. Update the human issue for the token to Contents and Pull requests write on Jim's own account.
