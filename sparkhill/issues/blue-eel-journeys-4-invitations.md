---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel journeys / Phase 4: invitations"
order: 40
added: 2026-12-20
---

Build the one invitation shape of [decision 0008](../docs/decisions/0008-journeys-by-actor.md) item 8: `/join`, opened by a link, a QR code or a typed short code, which shows before sign-in only the kind of invitation, what would be shared, what never is and when it ends, then **Sign in or create an account**, then accept or decline. Start with the second-guardian invitation, which exists today as a typed code on My learners, so the page, the code rules (expiry, the wrong-code rate limit of rights phase 1, built: 5 wrong codes an hour per account, then a 429) and the threat model entry land first. [Rights phase 3](blue-eel-rights-3-grants.md) then adds follow-a-learner and share-a-learner as invitations rather than its own request link, and [schools](blue-eel-accounts-schools.md) adds the claim. The wording of each kind comes from the versioned notice (`sparkhill/docs/privacy/learner-notice.toml`), with a test that the page and the notice agree. Uses the one sign-in's return to the page it began on (`return_to` in `blue_eel/src/learner_session.rs`) to come back to the invitation. Invitations waiting for a guardian (a follow-a-learner request, say) show first on My learners, above the learner cards, as decision 0008 item 5 says; the guardian's first run (journeys 3) left that slot for this to-do, since no guardian request existed yet.
