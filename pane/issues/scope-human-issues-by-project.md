---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Projects first / Phase 2: narrow what is left"
order: 20
added: 2026-12-26
---

Give every human task a project, so a product's sign-up or sign-off shows with the product instead of under Repo-wide ([pane decision 0007](../docs/decisions/0007-projects-first.md), item 5). Add an optional `project:` field to the front matter in `issues/human/` (format in `standards/docs/issue-management.md`, written by `chores new-human-task`), read it into `HumanIssue`, and have `Scope::apply` keep a task by its project, Repo-wide when it names none. Fill it in for the open tasks in the same PR.
