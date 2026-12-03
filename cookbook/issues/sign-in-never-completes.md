---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Sign-in on the public site can't finish. `web/src/main.rs` passes the current page's full address (`fetch_current_location_from_browser`, path, query and hash) as `redirect_url`, where `auth_sdk` expects the site root (`redirect::redirect_url_for_origin`, which Cahokia uses). Started from any page but `/`, Auth0 refuses the authorize request because the callback isn't an exact Allowed Callback URL; started from `/`, the callback load builds its provider with `/?code=...&state=...` as the redirect URI, which no longer matches the one the authorize request used, so the token exchange fails. Meanwhile each attempt still sends a visitor to Auth0's Universal Login, where (if sign-up is on, see `cahokia/issues/auth0-public-sign-up-collects-accounts.md`) they can hand us an email and password for nothing. Either fix it (`redirect_url_for_origin(&fetch_origin_from_browser()...)`, a Playwright test that the authorize URL's `redirect_uri` is the site root from a recipe page, and navigate to `return_to()` after sign-in) or, better, bring [remove-public-sign-in](remove-public-sign-in.md) forward now, since nothing uses sign-in and it has never worked. That issue says to ask Jim first, so ask him which, with the cost of each ($0; a small Claude Code change either way). Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-risk-risk.md).
