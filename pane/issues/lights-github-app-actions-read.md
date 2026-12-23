---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Traffic lights and read-only API / Phase 1: lights live"
order: 10
added: 2026-12-22
---

After the lights PR deploys, check `GET /api/v1/checks` on pane (through `chores creds pane checks` once [api-v1-agent-relay](api-v1-agent-relay.md) lands, or ask Jim for a screenshot of Today). If every light is grey with "couldn't read the forge", pane's read-only GitHub App lacks Actions: read or pane lacks `GITHUB_APP_ID` / `GITHUB_APP_KEY`: add the permission to the App (a permission change, approved in pane per iam 0001; GitHub asks the installation owner to accept it) and the secrets through secret management, never by hand where IaC can do it. Then confirm the lights match the README badges for a day ([pane decision 0003](../docs/decisions/0003-traffic-lights-and-read-only-api.md) point 4).
