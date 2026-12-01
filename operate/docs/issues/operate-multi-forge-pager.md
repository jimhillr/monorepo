---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Incident 2026-11-28 github-suspension
order: 60
added: 2026-11-29
---

Incident: [2026-11-28 GitHub suspension](../incidents/2026-11-28-github-suspension.md). Build operate decision 0001 point 7 with decision 0023's phase 2: a pager sender per forge (GitHub issue through the jimhillr-alerts App, a GitLab issue that mentions Jim, Forgejo later), tried in the order of forge's host list so a dead primary can't swallow its own page; a forge-independent email sender through Cloudflare Email Workers send_email once jimhillr.com is on Cloudflare (decision 0031); and watchdog checks of each forge's public status and our repository on it. Keep the heartbeat on GitHub Actions, never on GitLab scheduled pipelines (CI minutes). Fire-drill a page on each sender.
