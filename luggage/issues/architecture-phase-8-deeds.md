---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Architecture / Phase 8: Owned things"
order: 90
added: 2026-12-08
---

The final stage, a long-term vision (Jim, 2026-12-08: "allow people to own digital things again. So when you buy a song it's yours forever. You get choice of music player back instead of the music license and the music player being linked."). Turn the sketch in [section 12 of the architecture plan](../docs/plans/2026-12-architecture.md#12-owned-things-deeds-final-stage-a-sketch) into a luggage decision record first, with its cost at scale, and settle the points the sketch leaves open: the deed's exact shape against the W3C Verifiable Credentials Data Model 2.0 and whether a standard post-quantum signature suite exists by then; how a work is packaged and named by hash; kept against transferable deeds and who runs the transfer log (the three seats in the plan); what the law allows for giving, resale and inheritance at that time (it needs the lawyer [runbook](../../standards/docs/runbooks/luggage-data-terms-legal-review.md) before any outside seller); whether sellers may mark copies; and the open and sealed-to-the-owner kinds of deed, with hardware-bound keys left out unless Jim decides otherwise. Then build the deed format as a public spec with test vectors, a seller signing tool, the trolley calls a player uses, a reference player, and one of our own products issuing a deed, and add evals for LUGG-401 to 405 in [requirements.md](../docs/requirements.md). Redo model 7 of the [threat model](../docs/threat.md#model-7-owned-things-final-stage-a-sketch) against the real format. No copy protection and no public ledger. Done when a deed from one of our products opens in two unrelated players with no network. Needs phases 0 to 5. Waits until Jim clears it: only phases 0 and 1 are off hold (Jim, 2026-12-08).
