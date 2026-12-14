---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 16
added: 2026-12-13
---

Once Infra Apply has made the "Blue Eel" Auth0 application (`auth0_client.blue_eel_product`, from `ManagementApi::product_app` in [infra/src/stacks/mod.rs](../../infra/src/stacks/mod.rs); a credential change, so Jim approves the apply), put its client ID in `CLIENT_ID` in [blue_eel/src/learner_session.rs](../blue_eel/src/learner_session.rs). Nothing else changes: `ON` stays `false` until the lawyer review (HUM-EQXE). Check in a debug build against the live tenant that Guardian sign-in asks for the password, comes back to Blue Eel with a token, and that Auth0's logout returns to the site (its Allowed Logout URLs are the two Blue Eel origins).
