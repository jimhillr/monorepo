---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 3: in-app user guides"
order: 31
added: 2026-12-22
---

Show a user guide's own pictures in the app. Phase 3's `feedback/help`
drops every picture and keeps its words in italics, so the guide fetches
nothing. A picture kept beside the guide in `docs/user/` (such as
`sparkhill/docs/user/blue-eel-settings-phone.png`) could be bundled with
the app as a hashed asset and shown, which still fetches only from the
app's own origin (`img-src 'self'`). Remote pictures stay dropped. Needs a
way for `build::embed` to hand the host the picture files (for `dx`, an
`asset!` per picture, or a copy step in release). See
[the plan](../../standards/docs/plans/2026-11-user-feedback.md#in-app-user-guides).
