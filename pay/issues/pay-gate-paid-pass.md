---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-14
---

Paid pass from the [pass model amendment](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md#amendment-2026-12-14-every-call-carries-a-pass) to cost decision 0005 (points 10, 12 and 13), accepted by Jim on 2026-12-14. In [`pay_gate`](../gate/): add `scope = "paid"` passes whose payload also carries `ep` (the endpoint path) and `tier`, minted only from a settled x402 `exact` payment and checked only for that endpoint; the 402 body lists the endpoint's tiers in `accepts`; a successful paid call returns the new pass in `X-Jimhillr-Pass`; and every mint, site and sign-in passes included, emits one `meter` receipt ($0 and `first_party` for site and sign-in, the tier's price and transaction hash for paid). No payer address in the pass or the receipt. Extend the pass fuzz target's property to paid passes (a pass never checks for another endpoint). Do it with the shared 402 answer in [pay-gate-site-pass.md](pay-gate-site-pass.md). $0, about 1 session.
