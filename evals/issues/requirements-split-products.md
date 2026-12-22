---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Requirements one file each"
order: 4
added: 2026-12-22
---

After [requirements-split-pilot](requirements-split-pilot.md) lands, split Bear Down, Spark Hill, Pane and Luggage in one PR with `evals requirements split`, `--check` output in the description. Start when no open PR changes one of their `docs/requirements.md`; if one lands first, re-run the split on the new `main` rather than resolving conflicts ([standards decision 0054](../../standards/docs/decisions/0054-one-file-per-requirement.md)).
