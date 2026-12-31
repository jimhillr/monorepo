---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Requirements one file each"
order: 2
added: 2026-12-22
---

Every path rule that treats `*/docs/requirements.md` as a requirement change (Jim approves it) also matches `*/docs/requirements/**`, as [standards decision 0054](../../standards/docs/decisions/0054-one-file-per-requirement.md) item 7 says. Today these are `forge/reviewer/src/rules.rs`, `forge/merger/src/human_review.rs`, `forge/reviewers.toml`, `standards/reviewers.toml`, `chores/src/badges.rs`, `chores/src/wrapped_checks.rs` (`EVALS_PATHSPECS`), `jimhillr/model/src/domain.rs` and `standards/scripts/affected.sh`; grep for `requirements.md` to find any added since. Add a test per rule that a file in the folder needs Jim. Pane links each requirement to its file (`file` in `verdicts.json`) and its `git log` history. Then drop the "No project uses the folder yet" note from [evals.md](../../standards/docs/evals.md#format), and tell new projects to start in the folder (the empty Requirements section in `pane/web/src/requirements.rs` still names the old file). Must land before [requirements-split-pilot](requirements-split-pilot.md).
