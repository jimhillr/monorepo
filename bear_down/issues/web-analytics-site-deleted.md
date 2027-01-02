---
kind: todo
priority: polish
tags: [agent-generated]
added: 2027-01-01
---

Delete Bear Down's Cloudflare Web Analytics site. Nothing loads its script, the page's policy refuses it, and Bear Down counts visits for itself ([decision 0023](../docs/decisions/0023-count-visitors-without-tracking.md)), so it has recorded nothing. Take `.web_analytics()` off `bear_down` in infra's [stacks](../../infra/src/stacks/mod.rs). Infra's guard (IAC-001) treats that type as holding data and fails the delete, so first check that the site is empty and ask Jim for the one deletion. Cahokia and the other apps whose sites are empty too can go in the same change, if their owners count some other way.
