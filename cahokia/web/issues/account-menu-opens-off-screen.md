---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-23
---

On a computer, a signed-in person can't press **Sign out**: the account circle sits at the left edge of the page (`#navbar` in `web/src/main.rs`), and its menu (`.ds-account-panel`, design_system's `AccountButton`) opens to the left, so at 1280 x 720 the button is wholly off the screen (its box starts at x = -107 and ends at x = -20). Move the circle to the right end of the bar, as Cookbook has it, or let the panel open the other way when it sits at the left. Check phone widths too, and add a Playwright test that signs in with a mock Auth0 (`cookbook/web/tests/sign-out-back-button.spec.ts` has one) and clicks **Sign out**. Nobody meets it until [sign-in finishes in Cahokia](https://github.com/jimhillr/monorepo/pull/2023), whose to-do comes with that pull request; do them together.
