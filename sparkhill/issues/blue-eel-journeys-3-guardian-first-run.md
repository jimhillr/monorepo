---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel journeys / Phase 3: the guardian's first run"
order: 30
added: 2026-12-20
---

Build [decision 0008](../docs/decisions/0008-journeys-by-actor.md) item 5 on top of [phase 2](blue-eel-journeys-2-one-sign-in.md). **Set up your family** is one page with four steps: about you (the adult question), what Blue Eel keeps (the notice), your first learner, start practicing; it reuses the calls My learners makes today (`blue_eel/src/components/my_learners.rs`). The third step offers **Bring over the practice already on this device** when guest progress exists: copy that learner's progress keys on the device to the new learner's (`blue_eel/src/place.rs`, `progress.rs`), sending nothing, and make the guardian pick when more than one guest name has practice. **My learners** becomes the guardian's home: each card has **Start**, which opens the session form with the last choices filled in, and waiting requests show first. Move **Start a session** out of the left bar's first place to match. Add the guardian's journey test (item 12) against the real Worker beside `e2e/guardian-worker.spec.ts`: landing page, new account, set up, first session started, with guest practice carried over. Update the user guide.
