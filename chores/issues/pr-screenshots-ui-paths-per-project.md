---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Let each project name its UI paths. `is_ui_file` in `chores/src/screenshots/ui.rs` (and its copy in `standards/scripts/pr-summary-check.sh`) guesses from folder names (`web/`, `www/`, `assets/` and others) and file types, so it misses games such as `controlled_chaos` and `blueeel` whose whole crate is UI, and may flag a non-visual file. Read an optional `ui = [...]` list of path prefixes from each project's `docs/project.toml` (projects own their facts, decision 0022) and fall back to the heuristic; port the shell check to `chores pr-body --check` in the workflow while there (QUAL-404).
