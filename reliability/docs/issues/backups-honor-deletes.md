---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 50
added: 2026-12-23
---

Finish keeping the deletion promise in backups ([risk decision 0004](../../../risk/docs/decisions/0004-self-serve-data-deletion.md), PRIV-402 and PRIV-403). The nightly copies leave out people who asked to be deleted (PRIV-401, [job engine](../../../operate/job_engine/README.md)). Still to do: (1) in every product's restore, replay the deletion records before it serves. Blue Eel's `restore/replay-deletes.sql` is the model; make it a `product_db` step. Records keep `owner_hash` (`product_db::deletion::owner_hash` of the account ID), so the step hashes each restored owner and erases the matches. (2) Drop a deletion record once the last copy that could hold its data has expired, 358 days after the request (PRIV-304). (3) State the longest time a deleted person's data can sit in a locked copy the same way everywhere: Blue Eel's notices say up to a year, the standard policy (`design_system/docs/privacy/policy.md`) says up to 13 months, and copies live at most 358 days, so the policy can say a year.
