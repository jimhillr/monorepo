# auth_sdk/access_ui

`auth_sdk_access_ui`: the **People and access** page every management
app mounts, the "no access" page with its **Request access** button, the
admin's "people are asking" notice, and the Worker half that answers them
([plan](../docs/plans/2026-12-request-access-button.md)).
Phase 2 of [auth_sdk decision 0002](../docs/decisions/0002-one-admin-appoints-access-levels.md)
(items 4 and 5), on top of phase 1, the
[appointed access levels](../authz/README.md#appointed-access-levels) in
`auth_sdk_authz`. A shared-plane library, not a service: each app
compiles its own copy, and no request passes through anything shared.

## What the admin sees

One page, shown only to someone with the schema's `appoint` permission
(the app's admin, from the sealed grant):

- **Asking for access:** each person who pressed **Request access** on
  the "no access" page, by email and the day they asked, with a level to pick and **Approve** or
  **Decline**.
- **People with access:** the admin, marked "set in the repo, so it
  can't be changed here", then everyone with a level, with a level picker
  to move them and **Remove** (which asks once more).
- **What each level can do:** the names and descriptions from the app's
  `authz/levels.toml`.
- **History:** every change, newest first, in plain words ("The admin
  gave ann@example.com the Domain expert level."). The history keeps
  account IDs, never emails, so someone who no longer has access shows
  as "someone who no longer has access".

Account IDs and relation names never show. Nothing links off the app's
own origin, and never to a forge. The admin's guide is
[Giving people access](../docs/user/README.md#how-to-give-people-access).

## Parts

| Feature | What it adds | Who turns it on |
| --- | --- | --- |
| (none) | `wire`: the JSON both halves exchange on `/api/access`, and every sentence a person reads | Both |
| `ui` | `ui::PeopleAndAccess` (loads and sends), `ui::PeopleAndAccessView` (draws, no I/O), `ui::NoAccess` and `ui::NoAccessView` (the "no access" page and its button), `ui::WaitingNotice`, and `ui::ACCESS_CSS` | The management app's browser build |
| `server` | `server::handle`, `server::handle_request`, `server::waiting` and `server::signed_in`, on `auth_sdk_authz::access::Access` | The management Worker |

### In the Worker

After `auth_sdk_token_check` verified the access token, route `/api/access`
to the handler:

```rust
use auth_sdk_access_ui::{server, wire::PATH};

if path == PATH {
    let reply = server::handle(&access, &user.sub, method, &body, now).await;
    return Response::from_body(reply.body)?.with_status(reply.status);
}
```

- `GET` answers the page; `POST` takes one `wire::Action` (`approve`,
  `decline`, `change_level`, `remove`) and answers the page after it.
- Anyone without `appoint` gets a 403 that names nobody, before the body
  is even read. A bad action is a 400, a store outage a 503 ("nothing was
  changed"), each with a sentence for the admin.
- **Approving takes the email from the stored request,** never from the
  page, and needs a request: nobody is appointed by an ID typed in.
- Loading the page deletes requests older than 30 days.
- Route `/api/access/request` (`wire::REQUEST_PATH`) to
  `server::handle_request(&access, &user.sub, email, method, now)` for
  anyone signed in: `GET` answers their own request (`wire::MyRequest`),
  `POST` asks for access. Nothing is stored until they press the button,
  so the app keeps no email of people who only looked. Someone who has
  access already gets a 409, and a sign-in with no verified email a 400
  that records nothing.
- **The email must come from a token the Worker verified,** never from
  a request body: the admin approves by it. Pass `user.email` from
  `auth_sdk_token_check`, which reads it from the `EMAIL_CLAIM` that
  `infra`'s `verified-email-for-managers` Action sets only for a verified
  email; when it is `None` the page tells people to ask the admin
  directly.
- Put `server::waiting(&access, &user.sub, now)` in the admin's `/api/me`
  answer: it is `None` for anyone but the admin. The app shows it with
  `ui::WaitingNotice` and names the tab with `wire::people_tab`.
- When an appointee opens the app, `server::signed_in(&access, sub,
  email)` keeps their row's email current.

### In the app

```rust
use auth_sdk_access_ui::ui::{NoAccess, PeopleAndAccess};

rsx! {
    if me.appoint {
        PeopleAndAccess { url: format!("{origin}/api/access"), token }
    }
    // For someone the Worker answered 403:
    NoAccess { app: "Blue Eel", email: Some(email), url: format!("{origin}/api/access/request"), token }
    // For the admin, on the app's main page:
    WaitingNotice { waiting: me.waiting.unwrap_or(0) }
}
```

The page links its stylesheet (`assets/access.css`, only design system
tokens, so it takes the app's theme) as a file, so a strict Content
Security Policy needs no inline styles. Its calls go to the app's own
origin (`connect-src 'self'`).

## Development

```bash
mise run ci   # fmt, clippy and tests with every feature, then wasm32 builds of each
```

The tests draw the page with server-side rendering and read the text a
person sees, and run the Worker half on `auth_sdk_authz`'s memory store.
Tests named `auth_00n_...` are the evals for `AUTH-00n` in
[requirements](../docs/requirements.md).
