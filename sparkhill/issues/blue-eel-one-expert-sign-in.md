---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Give Blue Eel's experts one sign-in step in the app's own look. Today an expert taps Sign in in the left bar, then Expert sign-in, which opens `/experts` with a second card ("Sign in", "Sign in with jimhillr") in the experts' stylesheet: a different header weight, bigger left-bar text and a card that differs from the Guardian and Experts cards they just left. Have Expert sign-in on `/sign-in` start the Auth0 sign-in itself, and keep `/experts`' card only for someone who opens an expert page signed out. Also say on the sign-in card that a reload signs an expert out (the token stays in memory on purpose, decision 0006), since today the chip silently falls back to This device. [report](../docs/audits/2026-12-19-blueeel-live-ux.md)
