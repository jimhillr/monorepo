---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Architecture / Phase 1: A sealed closet on one locker"
order: 20
added: 2026-12-07
---

Build `luggage_cube`, `luggage_seal`, `luggage_locker` (folder and S3 adapters) and `luggage_closet` as small crates, a command-line closet tool, and the stand-alone reader that opens a closet from its objects and the recovery kit alone ([architecture plan](../docs/plans/2026-12-architecture.md#3-the-closet-a-repository-of-immutable-objects)). Remove the prototype's in-memory closet ([decision 0001](../docs/decisions/0001-sealed-closet-on-dumb-lockers.md)). Add evals for LUGG-004, 101 to 103, 106, 107 and 302 in [requirements.md](../docs/requirements.md), including the conformance check that no known plaintext reaches a locker. Test data only. Needs phase 0.
