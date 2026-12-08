---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The production Auth0 application for cookbook (`auth0_client.cookbook` in `infra/out/auth0/main.tf.json`, from `infra/src/stacks/mod.rs`, and `[auth] callbacks` in `docs/threat.toml`) accepts callbacks and web origins on `https://*.jimhillr-cookbook.pages.dev` and `http://localhost:8080`. Previews are public and built from branches nobody has reviewed yet, so any preview can receive a real user's sign-in, and any program on a user's computer listening on port 8080 can start a sign-in and collect their tokens. That matters more once the management app gives a signed-in curator the right to save content (`manage-auth0-curator-role.md`). Give development its own Auth0 application with localhost only, and drop the wildcard from production (or name the one preview alias CI uses). The management app's own Auth0 app ([manage-auth0-spa-client](manage-auth0-spa-client.md)) should start that way. A credential change (decision 0010, label `credential-change`). Cahokia has the same issue, `cahokia/issues/auth0-callbacks-trust-previews-and-localhost.md`; one infra PR can fix both. Moot for the public site if [remove-public-sign-in](remove-public-sign-in.md) lands first. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-risk-risk.md).
