---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
added: 2026-12-23
---

End the temporary CI budget raise on 2026-12-29 05:00 UTC, when the free AI credit cycle that started 2026-12-22 ends (Jim, 2026-12-23: "raise the budgets for this credit cycle since we got free AI budget"). In [ci-budgets.toml](../ci-budgets.toml), put each number marked `# raised, was N` back to `N` and delete the TEMPORARY RAISE note; keep the "Balance CI against AI" note. If a speedup landed meanwhile, measure with `chores forge minutes` and set the lower of the measured number (with headroom) and `N`, as the ratchet says. Before lowering, check the Free Tier Usage badge: if the next cycle again has spare AI budget and CI would be the bottleneck, ask Jim whether to keep the raise instead (AGENTS.md, "Balance CI and AI budgets"). Done when no `raised` marker is left in the file.
