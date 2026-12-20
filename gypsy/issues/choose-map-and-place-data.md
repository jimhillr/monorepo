---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-20
---

Gypsy needs map tiles to draw the map and a place search to drop pins by name. Compare sources whose terms allow use in a free app (for example OpenStreetMap data with a tile host such as MapTiler or Stadia Maps, Protomaps on Cloudflare R2, and Nominatim or Photon for search): what each allows, attribution, rate limits, cost now, at 5x and at 100x, and a second SaaS seat and a self-hosted fallback ([vendor redundancy](../../reliability/docs/vendor-redundancy.md)). The public OpenStreetMap tile servers' usage policy rules them out for an app. Never pick a source whose terms forbid it (Jim, 2026-12-12). Record the choice as decision 0001 in `docs/decisions/` for Jim's sign-off.
