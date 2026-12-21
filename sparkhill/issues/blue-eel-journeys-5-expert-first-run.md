---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel journeys / Phase 5: the expert's first run"
order: 50
added: 2026-12-20
---

Build [decision 0008](../docs/decisions/0008-journeys-by-actor.md) item 7 on top of the one sign-in (decision 0008 items 3, 4 and 9 and the reload half of 10, built). **Ask to join** (from `/welcome`) says Blue Eel appoints its experts and takes a short note; the request page shows **Waiting**, **Approved** or **Not this time** at each sign-in, in the app's own look, and replaces the "no access" page (`blue_eel/src/experts/access.rs` `NotAppointed`, decision 0002 item 10); the Worker keeps a declined request's state so the page can say so. The admin's home lists who is waiting first. Once approved, the next sign-in shows the expert agreement, then **Learners shared with me**, whose empty state gives the expert their invitation (a `/join` link, built for the second guardian; the expert's kind, follow a learner, comes with [rights phase 3](blue-eel-rights-3-grants.md)) to hand to a family. Add the expert's and the admin's journey tests (item 12) and update the experts' user guide.
