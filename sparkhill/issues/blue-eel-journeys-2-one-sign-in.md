---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel journeys / Phase 2: one sign-in and the welcome page"
order: 20
added: 2026-12-20
---

Build [decision 0008](../docs/decisions/0008-journeys-by-actor.md) items 3, 4, 9 and 10. `/sign-in` gets one button, **Sign in or create an account**, in the app's own look; the Guardian and Expert buttons and the second sign-in card on `/experts` go (this absorbs the old one-expert-sign-in to-do from the [2026-12-19 audit](../docs/audits/2026-12-19-blueeel-live-ux.md), finding 6). Give the API Worker one answer to "who is this account": every role it holds (guardian, educator once built, expert, admin) and what is waiting for it, so `blue_eel/src/actor.rs` builds the chip from the account and not from the button pressed (`learner_session::Purpose` goes or shrinks to what a learner session still needs). Ask Auth0 for the least any role needs and say in the PR what each role's first run asks for beyond it. Add `/welcome` (three choices and **Carry on as a guest**; **Add a role** in the chip opens it), land each role on its home, show a role's page signed out as that page's purpose and a **Sign in** button that returns there, and say "You were signed out when the page reloaded" with one button back. A fresh sign-in still gates a learner session's start and its **Grown-up** button (decision 0006 item 4). Update the Worker's wire tests, the e2e sign-in mocks (`e2e/expert.ts`, `e2e/guardian-mode.spec.ts`), the threat model and the user guide.
