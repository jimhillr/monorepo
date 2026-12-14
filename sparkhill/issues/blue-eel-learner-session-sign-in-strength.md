---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 18
added: 2026-12-13
---

Decide with Jim how strong a guardian's sign-in on the tablet must be, before guardian sign-up opens. Today a learner session signs in for the management API's audience, so the tenant's MFA Action asks every guardian for a second factor at every session start and unlock, and sessions are capped at 60 minutes because the API's tokens last an hour with no refresh token ([infra/src/stacks/auth0.rs](../../infra/src/stacks/auth0.rs)). Options: keep both; a separate Blue Eel learner API with its own lifetime and no MFA for guardians (only experts need it); or longer sessions by asking the guardian to sign in again at the hour. Record the choice as an amendment to [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 4.
