---
kind: todo
priority: priority
tags: [agent-generated]
epic: "One app / Phase 3: turn the curators' pages on"
order: 30
added: 2026-12-23
---

Turn on `/curators` on the live site: `ON` in `web/src/curators.rs` becomes `true` (or goes away), and the "no curators page yet" smoke test in `web/tests/curators.spec.ts` becomes one that the page asks a signed-out visitor to sign in.

Before that, all of these:

- [No session replay beside a curator's token](one-app-2-no-replay-for-curators.md) is done.
- Curators are in-app grants ([authz-phase-4-cookbook-grants](authz-phase-4-cookbook-grants.md)). Until then nobody holds `manage:cookbook`, so everyone would be told they aren't a curator.
- Curators have a second factor or passkey-only sign-in ([second-factor-on-auth0-free](../../auth_sdk/issues/second-factor-on-auth0-free.md)), or Jim accepts password-only curator sign-in in writing ([risk-model-claims-curator-mfa](risk-model-claims-curator-mfa.md)).

In the same PR: show a **Curators** link in the sidebar only to a signed-in curator; move the guide in `manage/docs/user/README.md` into `docs/user/README.md` as a section for curators; reword COOK-011 and COOK-012 in `docs/requirements.md`, which still say "the management app"; and check the release bundle against decision 0044 item 5 (on 2026-12-23 the page added 31 KB to 802 KB of compressed wasm, 3.9%, far under the 20% that needs a second bundle).
