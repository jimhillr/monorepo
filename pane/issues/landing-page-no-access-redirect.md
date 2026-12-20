---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-20
---

Pane breaks [security rule 11](../../standards/docs/security.md#rules)
([decision 0051](../../standards/docs/decisions/0051-no-automatic-sign-in-redirect.md)):
Access protects the whole `pane.jimhillr.com` host and the Worker sends every
signed-out browser GET to Access (`should_redirect_to_login` in
[src/redirect.rs](../cloudflare/src/redirect.rs)), so a visit lands on a login
form on `jimhillr.cloudflareaccess.com`. Chrome showed its phishing page on
pane on 2026-12-20.

Fix, in one PR:

1. Move pane's pages and API under protected paths (say `/app` and
   `/api`) and change `access_apps()` in
   [infra/src/stacks/mod.rs](../../infra/src/stacks/mod.rs) from the whole
   host to `.protect_path(...)` for each, keeping the `/version.json`
   bypass and the Worker's own JWT check on every protected route.
2. Serve a static landing page at `/`: "pane, Jim's dashboard for the
   jimhillr projects", a Sign in button linking to `/app/`, nothing from
   behind sign-in. A visitor with a valid Access token is sent on to
   `/app/` by the page's link, not by a redirect from `/` (or `/` shows the
   app shell directly when the token is valid).
3. `/?next=<path>` keeps a same-host path for the button; reject anything
   that isn't a path starting with `/app/`.
4. Drop the signed-out redirect in `redirect.rs`: a signed-out request
   that reaches the Worker under a protected path gets `401` (API) or the
   landing page (HTML).
5. Claim `/` as a public surface in pane's `docs/threat.toml`; update the
   e2e tests in `cloudflare/tests/e2e.rs`.

The Access app change is a credential-adjacent IaC change: read the apply's
plan before Jim approves it. $0.
