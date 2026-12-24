---
kind: todo
priority: priority
tags: [agent-generated]
epic: "System map / Phase 2: the first files"
order: 30
added: 2026-12-23
---

Write `docs/system.toml` for the dev-plane projects that deploy something (forge, secrets, operate, pane, tofu_state, and design_system's preview if it is still deployed), from the two maps in [system-diagrams.md](../../standards/docs/system-diagrams.md) and the code, which wins where they disagree ([pane decision 0005](../docs/decisions/0005-system-map.md)). Include the target design with a to-do for each difference. Then remove the two hand-drawn maps from that page, link the System page instead, and change its rule 3 and the screenshots line in the [PR template](../../.github/pull_request_template.md) to name `system.toml`. Needs [the page](system-map-page.md).
