---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-13
---

Phase 4 of the [product API access plan](../docs/plans/2026-12-product-api-access.md#money-one-payment-from-call-to-books) ([decision 0005](../docs/decisions/0005-product-api-access-and-endpoint-revenue.md)), after the `pay402` testnet pilot ([issue](sponsor-portal-phase-5-pay402-pilot.md)). Add `cost reconcile-402`: read USDC transfers into each endpoint's `pay_to` from a public Base RPC, the `meter` points with `caller = paid` and the facilitator's settle records, match them by transaction hash and balance each address (under the [pass model amendment](../docs/decisions/0005-product-api-access-and-endpoint-revenue.md#amendment-2026-12-14-every-call-carries-a-pass), if Jim accepts it, the receipt is the paid pass mint, one settlement per pass); any mismatch becomes a FIX issue in the product and stays out of the books. A daily read-only workflow runs it, and at month end opens a PR per product with `docs/revenue/x402/<yyyy-mm>.jsonl` (hash, endpoint, amount, fee, time, no payer address). Teach `cost money` the per-endpoint `income:x402` lines, `expense:x402-facilitator`, `expense:upstream:<payee>` and `liability:owed-to-upstream:<payee>` (double entry, largest remainder across endpoints), update [money.md](../docs/money.md), and show revenue, fees and payee balances per endpoint on the public ledger page. Test end to end on Base Sepolia. $0, about 2 sessions.
