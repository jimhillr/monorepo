---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Requirements one file each"
order: 1
added: 2026-12-22
---

Read requirements from `<project>/docs/requirements/<ID>.md`, one file each, as [standards decision 0054](../../standards/docs/decisions/0054-one-file-per-requirement.md) items 1 to 6, 8 and 10 describe:

- `evals/model`: parse one requirement file (front matter `priority`, `added`, optional `retired` and `retired_why`; `# <ID>: <title>` matching the file name; `## Why`, `## Accept`, optional `## Notes`). Load a project from either layout; a project with both fails with a new EVL rule.
- `evals check`, `run`, `drill` and `human_checks` and pane's model and Requirements page use the loader; findings point at the requirement's own file.
- `evals requirements split <project>` writes the files and the folder README from the old file, takes `added` from `git blame` of each heading, and fails unless the files parse back to the same requirements. `--check` prints that comparison for the PR description.
- `evals requirements new <project> --title ... --priority ...` writes the next ID's file; `evals list <project>` prints the list.
- Update the format in `standards/docs/evals.md` and `standards/docs/naming.md`, and the `open-pull-request` skill.

No project moves in this PR.
