---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The web navbar shows Login before and after sign-in: it never says who is signed in and has no Sign out (`WebNavbar` in `cahokia/web/src/main.rs`). Signing in leaves an Auth0 session cookie on the tenant, so on a shared or library computer the next person who presses Login is signed straight in as the last one, and nothing on the page tells either of them. Desktop and iOS already show 'Signed in as <name>' and Sign out (CAHO-008, CAHO-009). Once `auth_sdk` implements `logout` (`auth_sdk/issues/web-provider-todo-panics.md`, which this depends on), show 'Signed in as' with the user's name (never the `sub`, reuse the desktop `display_name` rule) and a Sign out button that ends the Auth0 session through `/oidc/logout` and returns to the site root (already an Allowed Logout URL). Add a CAHO-003 accept line and a Playwright test with a stubbed provider, and update the sign-in section of `cahokia/docs/user/README.md`. Found by the [risk audit 2026-11-29](../../docs/audits/2026-11-29-cahokia-risk.md).
