---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deterministic reviews / Phase 2: weekly job"
order: 20
added: 2026-12-15
---

Once the [job engine Worker](../../operate/issues/job-engine-worker.md) runs jobs, add `standards/jobs/weekly-project-review.toml` to run `review-facts` for every project each Monday at 6:36 New York, reading through the forge read API, and commit changed reports as one generated change auto-approved under [forge 0010](../../forge/docs/decisions/0010-generated-changes.md). Tell Jim only when a flag is new since last week. [standards decision 0045](../../standards/docs/decisions/0045-deterministic-project-reviews.md) point 3.
