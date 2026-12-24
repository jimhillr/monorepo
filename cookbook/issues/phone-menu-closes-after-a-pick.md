---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-23
---

On a phone, picking a page in the menu looks as if nothing happened: at 393 px, press ☰, then Fri, 25-Dec. The address changes to `/recipe/362`, but the menu stays open and, being in the page flow at full width below 600 px (`position: static` in the sidebar stylesheet), pushes the recipe's title 1,268 px down, off the screen. The reader has to press ☰ again to see it. Nothing in `web/src/components/sidebar.rs` closes the menu, and `sidebar-mobile.spec.ts` only opens and closes it with the button. Close the menu when a link in it is pressed at phone widths (leave it open on a computer), put focus on the new page's heading, and add a COOK-004 test that picks a day and sees the recipe's title on screen. Found by the cookbook actor's live-ux audit: [report](../docs/audits/2026-12-23-cookbook-live-ux.md).
