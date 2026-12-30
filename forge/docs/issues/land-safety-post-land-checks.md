---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Land safety
order: 40
added: 2026-11-30
---

Get a broken `main` repaired within 20 minutes ([forge decision 0023](../decisions/0023-fix-main-fast-not-more-checks.md)); on 2026-12-29 it took 53, about 37 of them writing the repair and waiting for its checks.

- When [the check after landing](land-safety-fresh-ci.md) or a deploy finds `main` broken, open a `fix` issue naming the landings, and start its repair ahead of other work.
- Other landings go on. Hold only changes to the broken projects, whose checks would fail anyway.
- Measure where a repair's time goes. Its checks should be the broken projects only; pane's shared crates pull in more.
- Once `main` is repaired, deploy what the broken landings left behind. On 2026-12-29 Blue Eel's deploy waited for its next landing.
- Record each break's cause and minutes to repair, and lay the files out better where that would have prevented it ([files that merge](../../../standards/docs/files-that-merge.md)).

Whether the reviewer App may approve a repair that only restores `main` is Jim's to decide: ask him with a few measured repairs.

Done when a broken `main` is noticed without a person or another change's CI finding it, and the last five repairs took under 20 minutes.
