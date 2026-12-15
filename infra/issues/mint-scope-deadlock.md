---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-15
---

On 2026-12-15 an Infra Mint bug (Cloudflare can't scope Workers Editor to one Worker; PR https://github.com/jimhillr/monorepo/pull/1632) made every Mint run fail. #1631 had just declared two new read scopes (read:flows, read:flows_vault_connections) for the Auth0 infra-read app in [secrets.toml](../docs/secrets.toml). Those scopes reach the app only through Mint, so every infra PR's `plan (auth0)` then failed with 403, including the PR fixing Mint. The gate lands nothing with a red check, so Jim had to tick the scopes by hand (Jim: "why was this a manual process... pretty sure we use IaC in this repo"). Fix it so a scope change can never deadlock behind a broken Mint: (1) make Mint fail per credential, not per run (one bad credential logs and skips, the rest are made, and the run still ends red), so one declaration can't block every other credential; (2) have `infra scopes --check` in PR CI compare the read credentials' live scopes with what the PR's stack plan needs, and say "needs Infra Mint after landing" rather than letting plan 403; (3) let a PR that adds a read scope land with `plan (<stack>)` skipping resources whose read scope isn't granted yet (refresh only what the live credential can read), then plan fully after Mint. Pick the smallest that removes the loop and write it in an infra decision. $0.
