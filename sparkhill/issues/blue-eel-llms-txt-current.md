---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Bring Blue Eel's `llms.txt` (written by `blue_eel_cloudflare`'s `site_files`, `src/site.rs`) up to date with the app after sparkhill decisions 0005 to 0007. It tells agents the app "needs no sign-in" and "keeps every tracing and all progress on the device: nothing is sent anywhere", and that "the settings panel (the menu at the top right)" sets the learner's name. Today guardians and experts sign in, a grown-up can share a learner's practice with an expert (it is sent to the API Worker), and settings are a Practice settings page in the left bar. Say what is true (learners never sign in; nothing leaves the device unless a grown-up shares it), link `/privacy`, and add a test that `llms.txt` names each left-bar view for guests (WEB-202, WEB-206). [report](../docs/audits/2026-12-19-blueeel-live-ux.md)
