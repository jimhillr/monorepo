---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sign-in page in the www look"
order: 20
added: 2026-12-12
---

After [HUM-E6PV](../../issues/human/auth0-card-for-custom-domain.md) (a card on file in Auth0) and the auth0 apply that creates `auth0_custom_domain.sign_in`, finish `account.jimhillr.com`: add a DNS-only (not proxied) `CNAME` for `account` in `src/stacks/zones.rs` to the custom domain's `origin_domain_name` from the apply, which Auth0's managed certificates need (a zone host kind for a DNS-only CNAME, since every host there is proxied today); add `auth0_custom_domain_verification` to the auth0 stack; then set `CUSTOM_DOMAIN_VERIFIED` in `src/stacks/auth0_branding.rs` so the page template (`src/stacks/login_page.html`) is applied. If Auth0 answers 402 for the template on the free plan even with a verified domain, stop and ask Jim (the only fix is a paid plan). Screenshot the live page for the PR and check it in light and dark, on a phone and a desktop. Each product moving its `AUTH0_DOMAIN` to the new name is [own-sign-in-domain](../../auth_sdk/issues/own-sign-in-domain.md).
