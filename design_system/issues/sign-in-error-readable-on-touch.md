---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

AccountButton (dioxus/src/account.rs) shows a sign-in error only as the avatar's tooltip (`title`) and a visually hidden status (`.ds-account-error` in css/elements.css); on screen there is just a red wavy underline. On a phone or tablet there is no hover, so nobody can read why sign-in failed; Cahokia's guide has to say "point at the circle to see why", which a touch user can't do. Show the message on screen next to the avatar (a short line or a popover opened by tapping the avatar) in every app that uses AccountButton, keeping the role=status announcement, then update each guide's Getting help. Found by the Cahokia [user-docs audit](../../cahokia/docs/audits/2026-12-23-cahokia-user-docs.md).
