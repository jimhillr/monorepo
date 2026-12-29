---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-28
---

Say which learner a second guardian's invitation is for, and add **Copy the link**. The card reads "Invitation for a second guardian" with a link, a QR code and a code, but no name, so a parent of two can't tell whose invitation they are about to send, and accepting it shares that learner. The link must be selected by hand on a phone. Pass the nickname to `CodeCard` in [my_learners.rs](../blue_eel/src/components/my_learners.rs), put it in the heading, and add the copy button the school's code card has. Keep the nickname out of the link itself. Found by [the live UX audit](../docs/audits/2026-12-28-blueeel-live-ux.md).
