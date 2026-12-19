---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The management app (cookbook/manage, PR #1145) has no way to sign out: once a curator signs in, the header says "Signed in as ..." with no **Sign out**, and its user guide doesn't mention one. The public site has had **Sign out** since #1047 (`design_system/dioxus` account component). On a shared family computer that leaves the curator's session open. Once #1145 lands, add **Sign out** next to the name (reuse the shared account component if it fits), clear the session token, test it in `views.rs`, and add a line to `cookbook/manage/docs/user/README.md`. See the [audit report](../docs/audits/2026-12-05-cookbook-user-docs.md).
