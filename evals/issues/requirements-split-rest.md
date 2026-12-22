---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Requirements one file each"
order: 5
added: 2026-12-22
---

After [requirements-split-pilot](requirements-split-pilot.md) lands, split the other 13 projects that still have a `docs/requirements.md` in one PR with `evals requirements split`, `--check` output in the description. Same rule as [requirements-split-products](requirements-split-products.md): wait for open PRs on those files, and re-run the split on a new `main` rather than resolving conflicts. Keep the PR under about 125 paths so the gate's subrequests suffice ([standards decision 0054](../../standards/docs/decisions/0054-one-file-per-requirement.md)).
