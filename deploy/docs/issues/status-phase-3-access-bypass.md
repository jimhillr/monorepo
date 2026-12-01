---
added: 2026-11-29
kind: todo
priority: priority
tags: [agent-generated]
epic: "deploy / Status endpoints"
order: 30
---

# Status phase 3: Access bypass for pane's status paths

Decision 0002 point 8. An infra change adding a Cloudflare Access bypass on pane's application for exactly /livez, /readyz, /startupz, /healthz, /infoz and /version.json. It is an Access policy change, so Jim approves it in infra-credentials (decision 0010). Replaces deploy/docs/issues/version-json-behind-access.md once !54 lands.
