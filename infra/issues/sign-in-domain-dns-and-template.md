---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sign-in page in the www look"
order: 20
added: 2026-12-12
---

Finish `account.jimhillr.com`. The DNS-only `CNAME` for `account` (`Target::DnsOnly` in `src/stacks/zones.rs`, to `SIGN_IN_ORIGIN`, which the auth0 stack prints as the `sign_in_origin` output) went in with the PR that added this paragraph. Once it is applied: add `auth0_custom_domain_verification` to the auth0 stack (regenerate the auth0 bindings with it in `terrars_auth0.json`), then set `CUSTOM_DOMAIN_VERIFIED` in `src/stacks/auth0_branding.rs` so the page template (`src/stacks/login_page.html`) is applied, with the branding waiting on the verification. If Auth0 answers 402 for the template on the free plan even with a verified domain, stop and ask Jim (the only fix is a paid plan). Screenshot the live page for the PR and check it in light and dark, on a phone and a desktop. Each product moving its `AUTH0_DOMAIN` to the new name is [own-sign-in-domain](../../auth_sdk/issues/own-sign-in-domain.md).
