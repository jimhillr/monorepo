---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Decision 0001 and the [lookup cap](web-ui-lookup-cap.md) issue have every lookup ask for a Cloudflare Turnstile check, but standards [decision 0020](../../standards/docs/decisions/0020-user-feedback-and-support.md) rejected Turnstile because it "loads a script from another site; rate limits and tenant budgets first", and Turnstile has no blip in `standards/radar/radar.json`, so `cost check` can't hold it and it isn't on the approved list (cost/AGENTS.md). Settle it before the cap is built: either drop Turnstile from the cap and rely on the hard monthly cap and the per-visitor daily share (which already keep homer at $0), or ask Jim for an exception to decision 0020 and add Turnstile's blip and limits. The first is cheaper and needs no sign-off. Update decision 0001 and the cap issue either way. Found by the homer actor's cost-drift audit: [report](../docs/audits/2026-12-05-homer-cost-drift.md).
