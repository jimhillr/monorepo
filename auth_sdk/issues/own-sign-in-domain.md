---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Auth0 exit path
order: 10
added: 2026-12-09
---

Serve sign-in on our own name, `account.jimhillr.com`, as the Auth0 custom domain, before passkeys are turned on. Jim picked the name and agreed to a card on file for it on 2026-12-12; `infra` creates the domain (`infra/src/stacks/auth0_branding.rs`) and its DNS-only CNAME (`infra/src/stacks/zones.rs`) and Auth0 verifies it, so what is left here is each product moving to it. A passkey only works on the domain it was made for, so passkeys made on `dev-jdadpn4pckxevrv5.us.auth0.com` are lost on any move off Auth0, and a move to the backup vendor ([decision 0004](../docs/decisions/0004-backup-sign-in-vendor.md)) keeps the same address only if the address is ours ([export runbook](../docs/runbooks/auth0-user-export.md#passkeys)). Once the domain is verified, move each product's `AUTH0_DOMAIN`, its CSP `connect-src` and the issuer its tokens are checked against (`https://account.jimhillr.com/`), one product at a time with its evals. The name check is in [infra/docs/names/account-jimhillr-com.md](../../infra/docs/names/account-jimhillr-com.md).
