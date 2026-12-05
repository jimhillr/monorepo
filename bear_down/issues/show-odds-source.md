---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

BEAR-007 accepts only when "the page says which" games use a betting line and which use Elo, but `rooting.json` has no field for it and the page shows only "49ers 59% to win". Add a per-game source (`line` or `elo`) to the CLI's output and [rooting-json.md](../docs/rooting-json.md), show it next to the win chance ("from the betting line" or "Elo estimate"), and add a ci eval for BEAR-007's page half in `evals.toml`. Found by the [live-ux audit](../docs/audits/2026-11-29-bear_down-live-ux.md).
