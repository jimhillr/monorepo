---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

The merger answers `/v1/coordinator` and `/v1/parity` on its public workers.dev host to any method, with no token ([lib.rs](../merger/src/lib.rs), `fetch`). `/v1/coordinator` returns the gate coordinator's whole state: the queue, the current lease (head and main SHAs, commit message, author and committer names and emails) and each forge's health. That is repo state, which security rule 1 ([security.md](../../standards/docs/security.md#rules)) says is served only behind sign-in or Cloudflare Access, and it breaks deny by default ([#1353](https://github.com/jimhillr/monorepo/pull/1353)). Put both behind Cloudflare Access with an `infra` `AccessApp` like pane's (a service token for the watchdog in [operate-page-gate-broken-30-min](../../operate/docs/issues/operate-page-gate-broken-30-min.md)), answer only `GET`, and update the break-glass runbooks that read it ([gate stopped](../../reliability/docs/runbooks/break-glass-gate-stopped.md), [fix can't land](../../reliability/docs/runbooks/break-glass-gate-fix-cannot-land.md), [unlanded deploy](../../reliability/docs/runbooks/break-glass-deploy-unlanded-commit.md)) to sign in first. List the endpoints in forge's threat model ([threat-model-merger-reviewer-workers](threat-model-merger-reviewer-workers.md)). Found by the public surfaces audit ([report](../../risk/docs/audits/2026-12-09-public-surfaces.md)).
