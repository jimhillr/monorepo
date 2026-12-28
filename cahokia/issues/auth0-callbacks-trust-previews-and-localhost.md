---
kind: fix
priority: user-hazard
tags: [agent-generated]
added: 2026-11-29
---

The production Auth0 application for Cahokia (`auth0_client.cahokia` in `infra/out/auth0/main.tf.json`, from `infra/src/stacks/mod.rs`) accepts callbacks, web origins and logout URLs on `https://*.jimhillr-cahokia.pages.dev` and `http://localhost:8080`. So any preview deployment, built from a branch nobody reviewed, can receive a real user's sign-in and silently renew it (Allowed Web Origins), and any program on a user's own computer listening on port 8080 can start a sign-in and collect their tokens, since Auth0 skips consent for first-party apps. Today no preview of Cahokia is deployed (deploys run from main only), so the wildcard buys nothing. Split development off into its own Auth0 application (`cahokia-dev`, localhost only, used by `dx serve` through a build-time client ID), and drop the wildcard from the production app, or replace it with the one preview alias CI uses if previews come back. Update `[auth] callbacks` in `cahokia/docs/threat.toml`, the `auth0-cahokia-app` settings check and `standards/docs/runbooks/auth0-tenant.md` in the same PR. Changing an Auth0 app is a credential change (decision 0010), so label it `credential-change`. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-cahokia-risk.md).
