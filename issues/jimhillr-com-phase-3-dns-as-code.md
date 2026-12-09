---
kind: todo
priority: backlog
tags: [agent-generated, agent-ignore]
epic: "jimhillr.com / Phase 3: DNS as code"
order: 30
added: 2026-11-28
---

The jimhillr.com zone is active on Cloudflare (2026-12-09, Free plan, zone id `45326438cef725f2b5eb0e816b5504a8`; Jim created the four `CNAME` records to `jimhillr.netlify.app` proxied, not DNS only as the runbook said, so decide in code which they should be, keeping in mind Netlify renews its own certificates). Now have infra's cloudflare stack read the zone and own its records (no change on first apply), adding CAA records for only the authorities we use (infra decision 0001, "Free SSL certificates"); add DNS edit on this zone to the deploy token through Infra Mint (credential change, settings.toml and secret-rotation.md); add cloudflare_zones, DNS records per free zone (200) and Pages custom domain limits to standards/radar/limits.toml; register the zone in standards/resources.toml and the isolation standard's shared resource table (owner infra); point the dangling DNS check at it. Plan: [2026-11-jimhillr-com.md](../standards/docs/plans/2026-11-jimhillr-com.md), decision [0031](../standards/docs/decisions/0031-jimhillr-com.md). Remove agent-ignore from the epic once Jim accepts 0031.
