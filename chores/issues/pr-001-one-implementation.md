---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

PR-001 is implemented twice: `standards/scripts/pr-summary-check.sh` (run by `mise run //:pr-summary` on every PR) and `chores pr-body --check`, with a "keep the two in step" comment and the attention tag list copied into the script from `Tag` in `src/badges.rs`. A differential run on 16 crafted bodies on 2026-11-29 found them agreeing today, so the cost is the double upkeep: every new tag or word-count rule needs two edits. Make the `//:pr-summary` task call `chores pr-body --check` (adding a flag for the GitHub `::warning` and job summary output the script writes), move the script's tests in `standards/tests/pr-summary-check.test.sh` into Rust, and delete the script and its line in `standards/shell-scripts.toml`. Evidence: [tooling pattern-drift report](../../standards/docs/audits/2026-11-29-tooling-pattern-drift.md), finding 5.
