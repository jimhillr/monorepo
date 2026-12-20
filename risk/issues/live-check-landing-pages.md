---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-20
---

Make the weekly live check ([security.md, Live check](../../standards/docs/security.md#live-check))
enforce [security rule 11](../../standards/docs/security.md#rules)
([decision 0051](../../standards/docs/decisions/0051-no-automatic-sign-in-redirect.md)).
Today `risk/model/src/live.rs` requires a `cloudflare-access` surface to
redirect to `*.cloudflareaccess.com`. Change it so that, for every web app
surface (product apps and Access-protected tools): `/` with a browser user
agent answers `200` on the same host, and a redirect from `/` to any other
host (Auth0, `*.cloudflareaccess.com`, anything) fails, with the fix in the
run's `kind: fix` issue file. Protected paths may still redirect to Access.
Also check that the HTML at `/` has no `meta http-equiv="refresh"`. Land it
after pane's and secret management's fixes
([pane](../../pane/issues/landing-page-no-access-redirect.md),
[secrets](../../secrets/issues/approve-link-landing-page.md)), or as a
warning first so the check doesn't go red on day one. The forge merger's
`/v1/coordinator` and `/v1/parity` are API paths: confirm no browser is
meant to open them, and answer `401` there if Access allows it. $0.
