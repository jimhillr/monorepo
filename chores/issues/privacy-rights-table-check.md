---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-service privacy requests (risk 0005)"
order: 50
added: 2026-12-24
---

Add a `[rights]` table to every app's `docs/privacy.toml` and check it ([risk decision 0005](../../risk/docs/decisions/0005-privacy-requests-are-self-service.md) section 1). One entry each for `see`, `copy`, `correct`, `delete` and `stop`: the route or component that does it, or `nothing_held = "why"`. `chores privacy check` ([privacy-promises-check](privacy-promises-check.md), which this widens: do them together) fails an app with sign-in or server-side personal data that leaves one out, and `design_system_privacy` prints the table on the privacy page as "How to do it yourself". Fill it in for Blue Eel, Bear Down, Cookbook, Cued, feedback and sponsor from what each really does, testing each button, and open a to-do for every gap found. Update PRIV-102.
