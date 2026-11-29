---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

FluxCloud is called an "approved vendor, 2026-11-28" in forge decision 0002, forge/docs/roadmap.md and forge/docs/issues/human/fluxcloud-account.md, but it is not a vendor blip in standards/radar/radar.json and not in the approved exceptions in AGENTS.md. Any project that lists it fails COST-003, and RAD-007 has no billing check for it. Add the blip with its budget (Jim sets it; decision 0002 estimates $5 to $8 a month now), a settings check for Jim as its billing check, and the AGENTS.md exception with the decision link, in a needs-human PR, before the account is created. Found by the cost actor's cost-drift audit of forge ([report](../../forge/docs/audits/2026-11-29-cost-cost-drift.md)).
