---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Nothing checks that [the user guide](../docs/user/README.md)'s steps still work, so it drifts as the app changes (decision 0017's consequences leave this to each project). The [user-docs audit](../docs/audits/2026-12-23-cahokia-user-docs.md) walked every web step on the live site with Playwright (menu → Family Tree, press a person, Focus on list, No one, Escape, +/−/Fit and their keys, arrow keys, Tab + Enter, the Appearance box) and all of them are scriptable. Add an eval to evals.toml (or an e2e test against the deployed site after each deploy) that runs those steps and checks the words the guide quotes ("Focus on", "No one", "Fit", "Sign in", "Appearance", "Accessible mode", the highlight sentence), so a change that breaks a step fails CI and names the guide line to update.
