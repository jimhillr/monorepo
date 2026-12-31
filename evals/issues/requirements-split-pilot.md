---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Requirements one file each"
order: 3
added: 2026-12-22
---

After [requirements-folder-path-rules](requirements-folder-path-rules.md) lands, run `evals requirements split cookbook`, fix the files it lists as still naming the old one, and open the PR with the `--check` output in its description. Check on the real PR that it gets `needs-human`, the Requirements badge and the evals wrapped check, and after landing that pane's Requirements page shows Cookbook's 14 requirements. Fix the tooling before the bigger splits if anything is off ([standards decision 0054](../../standards/docs/decisions/0054-one-file-per-requirement.md)).
