---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

`sparkhill/docs/threat.toml` (reviewed 2026-11-27) no longer matches reality. SPK-T1 says only a reviewed PR reaches `main` through `github-main-ruleset`, but `main` is now written by the forge gate, and this week `main` was force-pushed by the GitLab mirror (2026-12-05) and #1095 reached production without merging, so tampering has a live path the model doesn't name. The summary says 'no outside service', but the website's CSP allows Cloudflare Web Analytics and links to Nextdoor. There is no information-disclosure threat for learners' names and progress kept on shared devices (see [blue-eel-forget-a-learner-on-device](blue-eel-forget-a-learner-on-device.md)), and no threat for the `'unsafe-eval'` and `'unsafe-inline'` the CSP allows. Update SPK-T1 to the gate and its break-glass, add those threats, fix the summary, and set `reviewed`. Found by the [risk audit](../docs/audits/2026-12-05-blueeel-risk.md#4-the-threat-model-is-out-of-date).
