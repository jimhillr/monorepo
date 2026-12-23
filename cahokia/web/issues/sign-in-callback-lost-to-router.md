---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-23
---

Signing in on the live site does nothing: Auth0 sends the reader back to `/?code=...&state=...`, but Dioxus' router (0.7) rewrites that address to `/` while it starts, before `auth_sdk` has read the code, so the page comes back signed out with no error. Seen 2026-12-23 by opening `https://cahokia.jimhillr.com/?code=made-up&state=made-up`: the address became `/`, and no token call and no error followed. Cookbook had the same fault. The fix is the same: in `App` in `web/src/main.rs`, read `auth_sdk::web::fetch_query_from_browser()` in a `use_hook` before the `Router`, and pass it to `WebAuthProvider::with_query` instead of calling `new`. Test it with a pretend Auth0, as `cookbook/web/tests/pretend-auth0.ts` does. $0.
