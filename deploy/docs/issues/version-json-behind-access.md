---
added: 2026-11-29
kind: todo
priority: backlog
tags: [agent-generated]
---

# Let agents read pane's /version.json behind Cloudflare Access

pane sits behind Cloudflare Access, so its `/version.json` (deploy/AGENTS.md) answers with a sign-in redirect, and the post-deploy check in `mise-projects.yml` only notes it. Add an Access bypass for the one path `/version.json` on pane's Access application in `infra`. It is an Access policy change, so it needs Jim's `infra-credentials` approval (decision 0010). Then make the check fail for pane like every other app.
