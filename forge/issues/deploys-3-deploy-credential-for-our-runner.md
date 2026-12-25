---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 5: deploys off runners"
order: 53
added: 2026-12-25
---

Give our side a way to deploy one Worker, with Jim's approval before anything is minted (AGENTS.md: every new credential or permission; secrets decision 0010).

The problem: the runner holds no credential, and Cloudflare has no API token limited to one Worker, so a deploy token can replace every Worker in the account. Minting one per run would mean secret management holding a key that can mint tokens. Decision [deploy 0001](../../deploy/docs/decisions/0001-deploy-domain.md) puts the app deploy token in the deploy Worker instead.

Write the choice up as a short decision in `deploy/docs/decisions/` and ask Jim with a card. Recommended: the token stays in the deploy Worker ([deploy-phase-2-service-live](../../deploy/docs/issues/deploy-phase-2-service-live.md)), which checks the commit is on `main`, the bundle's hash and the lease, and then makes the upload itself. The runner, which checks out code, never sees the token. Compare it with a token minted per run, and say for each what a leak could reach. IaC mints it, it is named after the workload's resource ID, and it is never shown to an agent.

$0 a month. Done when Jim has chosen and the credential exists through IaC.
