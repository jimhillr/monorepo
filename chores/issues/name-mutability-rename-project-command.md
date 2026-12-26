---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Every name can change / Phase 3: rename command"
order: 30
added: 2026-12-19
---

Add `chores rename-project <old> <new> [--dry-run]` for NAM-206 in [standards/docs/name-mutability.md](../../standards/docs/name-mutability.md#renaming-a-project). It does the hand steps in that section in one branch: moves the folder, renames Cargo and npm packages (NAM-002), updates `docs/project.toml`, workflow path filters, mise config and repo links, adds the new `<name>.jimhillr.com` host and keeps the old one as a redirect in infra's `zones.rs` with a `[[retired]]` entry ([resources.md](../../standards/docs/resources.md)), and leaves resource IDs, requirement prefixes, rule IDs, decision numbers and `HUM-` IDs alone. `--dry-run` lists every change plus each leftover mention of the old name outside history (plans, decisions, reviews). Add a test that renames a fixture project and finds no leftovers, and a weekly dry run over every project to a dummy name so new hard-coded names show up as findings.
