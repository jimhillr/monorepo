---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Count visitors and visits"
order: 30
added: 2026-12-25
---

The privacy page and the user guide say Cloudflare Web Analytics counts visits, but its script isn't on the site (checked 2026-12-25), and Bear Down counts for itself since [decision 0023](../docs/decisions/0023-count-visitors-without-tracking.md). Take it out of `docs/privacy.toml`, the user guide and the Content Security Policy in `web/public/_headers` (with `web/tests/stored_choices.rs` and BEAR-T2 in `docs/threat.toml`), and its site from infra's `cloudflare` stack, and drop `bear_down` from [web-analytics-beacon-snippet](../../telemetry/issues/web-analytics-beacon-snippet.md).
