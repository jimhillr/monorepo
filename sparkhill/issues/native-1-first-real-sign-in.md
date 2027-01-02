---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 1: the app, on Linux"
order: 36
added: 2026-12-30
---

Sign in to the native app once on the real Auth0 tenant and see what a pretend one can't show: whether Auth0 asks for consent on a `127.0.0.1` address, that the browser ends on the page that says to go back to the app, that the browser no longer has an Auth0 session, and that **Delete my account** works. Jim does that sign-in, on a computer with the app; no agent signs in as him. First check that the Infra Apply run that adds the app's addresses to Blue Eel's Auth0 application (`installed_too` in `infra/src/constructs.rs`) has passed. Do the same once on an Android tablet, where the address is `com.jimhillr.ajm4nd0cm://callback`: Auth0 may ask the person to confirm an address like that. Once Blue Eel is on a real iPad, do it there too, with a passkey as well as a password: a simulator has neither. Then take the "Nobody has signed in" line out of `blue_eel/README.md`.
