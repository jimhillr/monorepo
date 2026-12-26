---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

CAHO-004 says the CSP allows only the site, Auth0, WebAssembly and fonts, but the policy also allows `https://static.cloudflareinsights.com` scripts and `https://cloudflareinsights.com` connections, and its `csp` eval can't notice either way: the `test_csp_*` tests in `web/src/main.rs` only check that wanted sources are present (`contains`), and `tests/headers.rs` only checks that `_headers` matches the `<meta>` CSP. A new third-party script host would pass every eval. Replace them with one test that parses each directive and compares it to an exact expected set, so adding a host means changing the test and the requirement on purpose. Then either drop the Cloudflare Insights hosts until the beacon actually loads (`telemetry/issues/web-analytics-beacon-snippet.md`; nothing loads it today), or add them to CAHO-004's accept line. Found by the [risk audit 2026-11-29](../../docs/audits/2026-11-29-cahokia-risk.md).
