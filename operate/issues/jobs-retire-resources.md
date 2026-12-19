---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 22
added: 2026-12-19
---

Move `all-retire-resources.yml` (weekly list and delete of approved temporary resources) to the job engine ([plan](../docs/plans/2026-12-off-github-actions.md)). `chores retire-approved` / `retire-temporary` logic already is Rust; replace `resources.sh claims` and call the library from the engine. Deletes use a per-run credential from secret management and follow infra decision 0003 (no data loss, no downtime). Done when one dry run lists the same resources and the workflow is deleted.
