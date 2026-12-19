---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

CAHO-003, a must, has shown not-met on Cahokia's badge since 2026-12-01 12:36 UTC (commit 065abd44) and in every deploy since, but the site isn't broken: the `home-page-live` http eval in `evals.toml` looks for `dev-jdadpn4pckxevrv5.us.auth0.com/authorize` in the shipped assets, and since `auth_sdk::auth0::Auth0Urls::from_domain` builds that URL at run time with `format!`, the literal no longer exists in the wasm. The `sign-in-config` Playwright smoke tests, which check the real sign-in redirect on the live site, pass in the same cd runs. Change `asset_contains` to a string only the sign-in config ships, such as the web client ID (`CLIENT_ID` in `web/src/main.rs`), and check it against the live bundle in the PR. A must that is red for days for a wrong reason teaches everyone to ignore it. Found by the [requirements-reality audit](../docs/audits/2026-12-05-cahokia-requirements-reality.md#1-caho-003-has-been-red-since-2026-12-01-for-a-string-the-bundle-no-longer-has).
