---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Since #1047, when Auth0 can't be reached the header shows "Sign-in is unavailable right now" next to the **Sign in with jimhillr** button, and on a phone the two don't fit: on a release build of `main` at 393 px and at 320 px wide the button sits at x 370 to 498, off the right edge (screenshots in the audit inbox). Every reader then sees an error on every page about a sign-in that readers have no use for. In `design_system_dioxus`'s `AccountButton` (`design_system/dioxus/src/account.rs`, shared with cahokia) or the cookbook header, keep the error to the button itself on narrow screens (a disabled button with the message as its accessible description), and add a Playwright check at 320 px with Auth0 blocked that the header has no horizontal overflow. [remove-public-sign-in](remove-public-sign-in.md) would remove the button from the public site altogether; if Jim confirms that, do it instead. Found by the cookbook actor's live-ux audit: [report](../docs/audits/2026-12-05-cookbook-live-ux.md).
