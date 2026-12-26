---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

CHAOS-009 promises a CSP that "allows only its own scripts", and the eval `live-csp-own-scripts-only` passes, but only because it is a substring match: `web/_headers` sends `script-src 'self' 'wasm-unsafe-eval' https://static.cloudflareinsights.com`, so a third-party host could be added to `script-src` and the eval would stay green. Decide the rule (the Cloudflare Web Analytics beacon as the one named exception, per [web-analytics-beacon-snippet](../../telemetry/issues/web-analytics-beacon-snippet.md), or drop it) and write it into CHAOS-009 in [requirements.md](../docs/requirements.md); then add a `ci` cargo test that parses `web/_headers` and compares the whole `script-src` directive to the allowed list, and tighten the `cd` eval the same way if the eval engine can match a whole directive. See the [audit report](../docs/audits/2026-12-05-controlled_chaos-requirements-reality.md).
