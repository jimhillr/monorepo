---
kind: todo
priority: priority
tags: [agent-generated]
epic: "One app / Phase 2: no replay beside a curator's token"
order: 20
added: 2026-12-23
---

Keep PostHog's script off every page load that holds a curator's token. The management app loads no third-party script (COOK-T6), and [standards decision 0044](../../standards/docs/decisions/0044-one-app-per-product.md) item 4 allows none in a product that holds an adult's token, but Cookbook's `index.html` loads `public/posthog.js` on every page. A curator's sign-in comes back to `/` with a `code`, so the token would live in memory beside PostHog's script. In `posthog.js`, don't load PostHog when the address has `code`, `state` or `error` (the sign-in callback, which is the only page load that ever holds a token, since a reload drops it) or when the path is `/curators`. That also does the first half of [sign-in-code-reaches-analytics](sign-in-code-reaches-analytics.md). A curator can still open `/curators` by a link from a page where PostHog already runs, but signing in reloads the page, so no token is there until after the callback load. Add a test in `web/src/main.rs` beside `posthog_loads_only_on_production_for_real_visitors_with_inputs_masked`, and update COOK-T4 and COOK-T6. Check Cloudflare Web Analytics' beacon too, which Pages injects and the page can't skip: turn it off for Cookbook or say in COOK-T6 why it stays. $0.
