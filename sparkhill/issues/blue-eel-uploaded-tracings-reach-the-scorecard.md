---
kind: todo
priority: priority
tags: [agent-generated]
epic: Tracing accuracy
order: 70
added: 2026-12-23
---

Make the experts' uploaded tracings count in the tracing scorecard. Experts upload labeled tracings under **Tracings**, and they stay in Blue Eel's database (Jim, 2026-12-15: "I don't think we need the tracing data in the repo"), but the [scorecard](../docs/tracing-scorecard.md) is made only from files in `../tracing/tracings/`. So today no upload changes a number, and [curves as the default](tracing-default-becomes-curves.md) can't be decided from them.

Score them where they are: a read-only route in the API Worker for the admin and the experts (`tune`) that runs both checks from `sparkhill_tracing` over the kept tracings and answers counts only, per letter and per check: agreed, wrong passes, wrong misses, and which lettering version. Never a recording, a file or who sent it. Score each tracing once and keep the result by its ID and the check's version, so a read stays inside the Worker's CPU limit. Show it on **Tracings**, with a line on when each letter has enough. Then point [the runbook](../../standards/docs/runbooks/label-blue-eel-tracings.md), the [experts' guide](../docs/user/experts.md) and `docs/tracing-scorecard.md`'s "Labelled tracings" section at it. Tests in the Worker and the experts' views, the threat model (`docs/threat.toml`), and a load eval. About 1 session, $0.
