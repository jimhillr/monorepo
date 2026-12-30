---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Native sign-in / Phase 3: Auth0 native app"
order: 30
added: 2026-11-27
---

Auth0's free plan has room for ten applications and all are in use (the test `the_auth0_applications_fit_the_free_plan`), so a new one for cahokia fails when it is applied, as Blue Eel's did on 2026-12-30. Either let cahokia's own application return to its installed app too, as `installed_too` in `infra/src/constructs.rs` does for Blue Eel (cahokia's is a `WebApp` there), or retire one first. What was planned: Add a native Auth0 application for cahokia desktop and mobile to the auth0 stack (`app_type = "native"`, callbacks `http://127.0.0.1:<port>/callback` for each port in auth_sdk's loopback list, `auth_sdk::native::loopback::DEFAULT_PORTS` (53682 to 53685) and the mobile custom scheme `com.jimhillr.cahokia://callback` (`cahokia/mobile/src/auth.rs`), `token_endpoint_auth_method = "none"`, grant `authorization_code` and `refresh_token`). It is a new application, so it's created, not imported, and its client ID (public, not a secret) goes into cahokia's desktop and mobile config (set `NATIVE_CLIENT_ID` in `cahokia/desktop/src/auth.rs` and `cahokia/mobile/src/auth.rs`, which read `CAHOKIA_NATIVE_CLIENT_ID` until then). This is a credential change: label the PR `credential-change` and `needs-human`; it applies only after Jim approves its run in `infra-credentials` (decision 0010). First check whether Auth0 now accepts a wildcard loopback port and, if so, use one callback. Plan: auth_sdk/docs/plans/2026-11-native-sign-in.md.
