---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`cahokia/docs/threat.toml` (reviewed 2026-11-27) no longer matches the code. Its summary says 'no stored user data', but every sign-in creates or uses an Auth0 account holding the person's email. The desktop and mobile surface says 'Sign-in is a TODO there until auth_sdk supports native platforms', but both apps now sign in (CAHO-008, CAHO-009) with a separate native client ID (`CAHOKIA_NATIVE_CLIENT_ID`) whose callbacks, `http://127.0.0.1:53682-53685/callback` and `com.jimhillr.cahokia://callback`, are in neither `[auth] callbacks` nor `infra`. CAH-T1 relies on `github-main-ruleset`, but `main` is now written by the forge gate and mirrored to GitHub. CAH-T3 says the callbacks are 'tested in web/src/main.rs', where only `redirect_url_for_origin` is tested; the real list is in `infra/out/auth0/main.tf.json`. And there is no information-disclosure threat at all. Update the summary, the native surface and its callbacks, CAH-T1 and CAH-T3, add threats for Auth0 account data and the shared tenant, set `reviewed`, and bring the native app into `infra/src/stacks/mod.rs` (an `Auth0App::import`) so its callbacks are reviewed like the web app's. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-cahokia-risk.md).
