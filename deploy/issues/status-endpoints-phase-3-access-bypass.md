---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Status endpoints / Phase 3: pane Access bypass"
order: 30
added: 2026-12-03
---

Implement Phase 3 of [deploy decision 0002](../docs/decisions/0002-status-endpoints.md) (point 8). Add an `infra` change creating a Cloudflare Access bypass on `pane`'s Access application (`jimhillr-pane`) for exactly `/livez`, `/readyz`, `/startupz`, `/healthz`, `/infoz`, and `/version.json`, then make the post-deploy check in [`.github/workflows/mise-projects.yml`](../../.github/workflows/mise-projects.yml) fail on `pane` like every other deployed target instead of only posting a notice. This is an Access policy change, so it needs Jim's `infra-credentials` approval (decision 0010). Supersedes the former `version-json-behind-access.md` issue now that PR [#1050](https://github.com/jimhillr/monorepo/pull/1050) has landed. Depends on Phase 2.
