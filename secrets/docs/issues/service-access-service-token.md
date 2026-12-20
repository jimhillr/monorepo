---
kind: todo
priority: backlog
tags: [agent-generated]
epic: secrets / Secret management hardening
order: 10
added: 2026-11-29
---

Put Cloudflare Access in front of `jimhillr-secrets` so only callers with an Access service token reach the Worker ([decision 0002](../decisions/0002-broker-hardening.md) layer 1, Jim 2026-11-29). Make the Access application and its Service Auth policy in `infra` with OpenTofu (decision 0007). Make the service token by API in `infra mint` (`infra/src/mint/`, declared in `infra/docs/secrets.toml`), never in OpenTofu, so its secret never reaches state (IAC-002). Have `chores creds` and secret management evals send `CF-Access-Client-Id` and `CF-Access-Client-Secret`, and have secret management verify the `Cf-Access-Jwt-Assertion` JWT against the team's keys, refusing without it. Find out how the token's value reaches the Claude cloud environment's network secrets without a person seeing it; if it can't, add a human task with its runbook in the same MR. Add rows to `standards/docs/secret-rotation.md` and `standards/settings.toml`, and Zero Trust (free plan, 50 seats) to the tech radar with its billing check. Cost $0 now, at 5x and at 100x. It is a credential change (decision 0010). Cross-domain: the risk domain's [technical roadmap](../../../risk/docs/roadmap.md#technical-roadmap).
