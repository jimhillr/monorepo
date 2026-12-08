---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Blue Eel ships behaviour no requirement states: the wrong-page screen and its Go back (`not-found.spec.ts` is `@smoke` with no `@req`, `an_unknown_address_opens_the_wrong_page_screen`), the version and copyright at the foot of the menu, and stable letters coming back for review when a new group opens (`opening_a_batch_brings_back_the_stable_letters_to_review` and three more tests in `state.rs`). Add them to `docs/requirements.md` (the review rule as an SPRK-004 clause; a new should-requirement for the wrong-page screen and version), tag the tests, and add their evals, so a change that breaks them turns a verdict red. Found by the requirements actor ([report](../docs/audits/2026-11-29-requirements-requirements-reality.md)).
