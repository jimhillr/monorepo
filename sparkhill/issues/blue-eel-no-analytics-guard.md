---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

SPRK-006 (a must) accepts "no sign-in, cookie or third-party script", and Blue Eel is analytics-free, but the root issue `issues/infra-blue-eel-web-analytics.md` asks an agent to turn Cloudflare Web Analytics on for `sparkhill_webapp` in `infra/src/stacks/mod.rs`. Pages would then inject the `static.cloudflareinsights.com` beacon into the HTML. The CSP would block it, so no eval would notice: `connects-only-to-itself-live` checks only `connect-src`, the privacy smoke test sees no blocked request, and http evals can't assert text is absent. Delete that issue, add a Rust test in `infra` that `sparkhill_webapp` has no Web Analytics site, and add to the privacy smoke test a check that every `<script>` on the page is same-origin or inline. Found by the requirements actor ([report](../docs/audits/2026-11-29-requirements-requirements-reality.md)).
