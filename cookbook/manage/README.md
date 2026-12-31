# cookbook/manage

Where the cookbook's two curators, Jim and his wife, look after the content
on its way to the book (always "management app", never "console"). The
plan is the "Management app" epic in the [roadmap](../docs/roadmap.md); how
to use it is in the [user guide](docs/user/README.md).

It is a Dioxus web app in the cookbook workspace. It reads the same
content as the public site through `cookbook_core` and `cookbook_data_md`,
so the two can never disagree on what a recipe is.

## What it does today

- **Sign-in** through `auth_sdk`, asking Auth0 for an access token for the
  management app's own API (`AUDIENCE` in `src/main.rs`). **Sign out** ends the
  Auth0 session too (`auth_sdk`'s `logout`), for shared computers.
- **Who may use it** is decided by the app's server, not by this page: the
  page calls `GET /api/me` with the token and shows the library only on a
  `200` naming the same user. A `403` shows "You can't use this app", a `401` asks to sign in
  again, and anything else lets nobody in (`src/access.rs`).
- **The library**: every recipe with its status and source, filtered by
  status, every week with how many of its recipes are book-ready, and the
  counts toward the book (`src/library.rs`, `src/views.rs`).

Until the management app has its own Auth0 application (`CLIENT_ID` is
empty in `src/main.rs`) the app says "Sign-in isn't set up yet". The
`infra` auth0 stack makes the `cookbook-manage` API, the
`manage:cookbook` permission, the `cookbook-manager` role and its
multi-factor Action (off, as Auth0's free plan has no second factor). It gets no application of its own: Jim (2026-12-19)
wants one app, so these pages fold into Cookbook
([one-app-with-authz](../issues/one-app-with-authz.md)). Nobody holds the role, and nobody will: curators get access as an
in-app level once the pages move, with Jim bootstrapped once as the
first admin ([authz-phase-4-cookbook-grants](../issues/authz-phase-4-cookbook-grants.md),
[auth_sdk decision 0006](../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)).

## Hosting

The release build (`dist/public`) is served as Workers static assets by
the management app's Worker, `jimhillr-cookbook-manage`, which runs only
for `/api/*`, the same pattern as pane. Static asset requests are free and
unlimited on the Workers Free plan.

## Development

```bash
mise run dev       # dx serve on http://localhost:8080
mise run ci        # fmt, clippy, build, cargo test
mise run release   # dx bundle into dist/
```

`cargo test` checks the library sums, the access rules, the pages (rendered
with `dioxus-ssr`, so no browser is needed) and that `public/_headers`
sends the same Content Security Policy as the page.
