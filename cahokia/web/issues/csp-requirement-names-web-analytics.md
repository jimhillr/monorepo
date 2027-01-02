---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2027-01-01
---

CAHO-004 says the Content Security Policy allows only the site itself, Auth0, WebAssembly and fonts, but the policy also allows Cloudflare Web Analytics: a script from `https://static.cloudflareinsights.com` and its reports to `https://cloudflareinsights.com`, which `infra` turns on for Cahokia. `test_csp_allows_exactly_these_sources` in `web/src/main.rs` now lists every source, so nothing else can slip in, but the requirement and the site still disagree. In a PR of its own, for Jim to approve, add Web Analytics to CAHO-004's accept line, or turn it off for Cahokia and take both hosts out of the policy. Left from the [risk audit 2026-11-29](../../docs/audits/2026-11-29-cahokia-risk.md).
