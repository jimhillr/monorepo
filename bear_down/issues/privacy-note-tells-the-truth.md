---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Make the vote privacy note and the user guide say what really happens. The page footer (`web/src/main.rs`, `p.privacy`) and `docs/user/README.md` ("How to vote on a verdict") say a vote goes "to this site's own server" and sends "nothing about who you are". In fact events go to another origin, `jimhillr-telemetry.jim-hill-r.workers.dev`, which reads the fan's IP address for rate limiting; any note is published in the public repo (until `fan-notes-public-in-feedback-data.md` is fixed); an `exposure` event is sent on every tab view with no vote at all; and the CSP allows Cloudflare Web Analytics, which the note doesn't mention. Rewrite both to name the Worker, the IP use, exposures, Web Analytics, where votes end up and how long they are kept, and add a Playwright assertion on the wording so it can't drift again. See the [risk audit](../docs/audits/2026-11-29-risk-risk.md), finding 2.
