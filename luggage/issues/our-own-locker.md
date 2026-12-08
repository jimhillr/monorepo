---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Architecture / Phase 2: Many lockers"
order: 37
added: 2026-12-08
---

Offer a paid locker of our own as one option beside bring-your-own (Jim, 2026-12-08, [plan question 4](../docs/plans/2026-12-architecture.md#questions-for-jim)). Start with a cost decision for Jim, since it is the first thing in luggage that costs money: the store (R2 first, which the [free-tier rules](../../standards/docs/free-tiers.md) hold at a budget of zero until a decision record), a price that covers storage, operations and payment fees, hard spending caps, payment through the [sponsorship portal's payment seats](../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md), and the three seats for the vendor register. Then build it as an ordinary locker adapter with per-person buckets or prefixes and credentials that reach only that person's objects. It must hold only sealed objects (LUGG-101), never be the only locker the app suggests, and be left by the same one-click move (LUGG-001). Add its surface to [threat.toml](../docs/threat.toml). Needs phase 2. Waits until Jim clears it: only phases 0 and 1 are off hold (Jim, 2026-12-08).
