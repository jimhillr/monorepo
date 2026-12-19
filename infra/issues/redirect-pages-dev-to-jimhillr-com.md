---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "jimhillr.com / Phase 5: tidy up"
added: 2026-12-19
---

Send each moved Pages site's production `jimhillr-<project>.pages.dev` host to its `<name>.jimhillr.com` custom domain with a 301 (same path and query), so search engines and links settle on one host (WEB-103 in [standards/docs/web.md](../../standards/docs/web.md)). Today the canonical link does that job alone: the sites keep answering on pages.dev (me, cookbook, cahokia, bear_down, controlled_chaos, sparkhill). A `_redirects` file in the site can't do it: Pages `_redirects` matches paths, not hosts, and the custom domain serves the same deployment, so a catch-all rule would loop. pages.dev is not in our zone, so the redirect is an account-level Bulk Redirect (a list of `jimhillr-<project>.pages.dev` to `https://<name>.jimhillr.com` entries plus the `http_request_redirect` account ruleset) in infra's cloudflare stack, built from the `Host` list in [zones.rs](../src/stacks/zones.rs) so it can't drift. Leave subdomain matching off so preview deploys (`<hash>.jimhillr-<project>.pages.dev`) still load. The infra apply token needs the account Bulk URL Redirects permission, asked for through the IAM approval ([iam/AGENTS.md](../../iam/AGENTS.md)); check the free plan's Bulk Redirect limits first. Then change each project's pages.dev cd eval (`live-old-address-canonical` in me/evals.toml and the `*-old-address` evals elsewhere) to expect the 301, and its threat model surface.
