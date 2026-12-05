---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`docs/threat.toml` (reviewed 2026-11-27) says "no stored user data", but the site sends visitor data to two stores it doesn't list: PostHog (recordings, events, IP address and a stored visitor id, decision 0001) and Auth0 (an account for anyone who signs up, in the tenant shared with Cahokia, `cahokia/issues/separate-auth0-tenant-per-product.md`). The `site` surface says `data = "public"`, and no threat covers PostHog itself (a third-party script that runs with full page access, with no Subresource Integrity, from `us-assets.i.posthog.com`, which also loads the recorder and other bundles at run time). Update the summary and the surface's `data`, add a threat for the third-party script with its mitigations (production host only, the CSP limited to the two PostHog hosts, no secrets in the page) and the residual exposure, make COOK-T4 match [sign-in-code-reaches-analytics](sign-in-code-reaches-analytics.md), and set `reviewed` to the day of the refresh. Run `chores threat-check --projects cookbook`. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-risk-risk.md).
