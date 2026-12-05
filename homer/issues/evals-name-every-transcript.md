---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Three shipped behaviours have transcript cases that no eval in `evals.toml` names, so the eval report can't say they are checked: `tests/cmd/not-found.toml` (RapidAPI answers 200 with no property and homer stops instead of printing an empty house), `fuzzy-match.toml` (the typed address shown beside a loose match, HOME-001) and `contradictory-bedrooms.toml` (HOME-006). They only pass inside `cli-transcripts`, which is filed under HOME-005 although it runs every case. The not-found behaviour has no requirement at all. Add it to HOME-001's accept line, add trycmd evals for the three cases under HOME-001 and HOME-006, and describe `cli-transcripts` as the runner for all cases rather than a HOME-005 check. Found by the homer actor: [report](../docs/audits/2026-11-29-homer-requirements-reality.md).
