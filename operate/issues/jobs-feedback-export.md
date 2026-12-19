---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 23
added: 2026-12-19
---

Move `telemetry-feedback-export.yml` (weekly Bear Down fan feedback from Analytics Engine to the `feedback-data` branch) to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)). Port `standards/scripts/feedback.sh` to Rust. The write to `feedback-data` goes through the forge relay, so this waits for the relay Worker in forge (relay phase 2, filed by PR 1758). Never log fan notes (operate AGENTS.md). Done when one run stores the same files and the workflow is deleted.
