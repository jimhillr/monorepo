---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-27
---

`WebAuthProvider::login` in `src/web.rs` always asks for `openid profile email read write offline_access`. `read` and `write` aren't scopes Auth0 defines for these apps, and `offline_access` asks for a refresh token that the SDK throws away (only the access token and ID token claims are kept), so the apps request more access than they use. `flow::Ask` already carries the scopes, and a native app sets its own (`LoopbackConfig::ask`); its default is still the old list. Let `WebAuthProvider` take an `Ask` too, and make the default `openid profile email`. Least privilege is part of AUTH-T1 in `docs/threat.toml`; note the change there.
