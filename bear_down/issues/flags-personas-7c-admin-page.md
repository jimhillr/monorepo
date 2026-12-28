---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 7: Bear Down"
order: 72
added: 2026-12-24
---

Give Bear Down's admin a page inside the app, now that Auth0 has its application (`Bear Down`, infra's `auth0` stack; its client ID is public, on the application's page in Auth0) and API (`AUTH0_AUDIENCE` in `live/wrangler.toml`): `/admin`, `noindex` and out of the sitemap and the fans' menu, with a **Sign in** button (never a redirect on its own, standards decision 0051), then the shared People and access and Flags pages from `auth_sdk/access_ui`, or its "no access" page with **Request access**. Copy how Cookbook put `/curators` in its app (`cookbook/web/src/curators.rs`).

- **Fans pay nothing:** no Auth0 code, call or storage on any other page. Bear Down's pages are static, so build `/admin` as its own page with its own bundle; don't use `--wasm-split`, which broke Blue Eel's sign-in (PR [#2000](https://github.com/jimhillr/monorepo/pull/2000)). A browser test proves the home page makes no call to `account.jimhillr.com` or `/v1/flags`.
- **Tokens in memory only** (decision 0044 item 3), and Auth0 in `connect-src` for `/admin` alone. Cloudflare Web Analytics stays off it.
- **Delete my account** ([auth_sdk decision 0008](../../auth_sdk/docs/decisions/0008-delete-my-account.md)): Bear Down now can hold a signed-in person's email and level, so answer the account service's calls and refuse a closed account in `live/src/glue/staff.rs`, as Blue Eel's `closing.rs` does. It must be live before anyone but Jim is asked to sign in.
- **What is wrong right now:** show the live service's `problems` (`GET /infoz`, `live/src/watch.rs`), each with its fix, at the top of the page. Then pane's **Bear Down live** light says only how many there are and links here ([what belongs in pane](../../pane/docs/mission.md#what-belongs-in-pane)).
- Update `docs/privacy.toml` (signing in is for the people who run Bear Down), the user guide (a section for the admin), `docs/requirements.md` and the threat model. Screenshots in the PR.

How a flag reaches a fan is decided here too: fans make no flag call, so a flag that is **on for everyone** has to be read when the site is built, not from the browser.
