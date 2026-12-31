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
(the app's admins):

- **Asking for access:** each person who pressed **Request access** on
  the "no access" page, by the name they gave, their email and the day they
  asked, with a level to pick, what to call them, and **Approve** or
  **Decline**.
- **People with access:** everyone with a level, by the label the admin
  wrote or else their level and the day they got it, with **Rename**, a level picker to
  move them and **Remove** (which asks once more). In an app whose admins
  are in the app (`Access::in_app`, decision 0006), admins are listed
  here too, and anyone listed or asking has **Make admin**, which asks
  first and says who. The only admin can't be moved or
  removed, and a hint says to add a second. In an app that hasn't moved
  (`Access::new`), one row for the admin says "set in the repo, so it
  can't be changed here".
- **The admins changed:** each change to who is an admin in the last 14
  days.
- **What each level can do:** the names and descriptions from the app's
  `authz/levels.toml`.
- **History:** every change, newest first, in plain words ("The admin
  gave Ana, school therapist the Domain expert level."). The history keeps
  account IDs, never names or emails, so someone who no longer has access shows
  as "someone who no longer has access".

Account IDs and relation names never show. Nothing links off the app's
own origin, and never to a forge. The admin's guide is
[Giving people access](../docs/user/README.md#how-to-give-people-access).

## Parts

| Feature | What it adds | Who turns it on |
| --- | --- | --- |
| (none) | `wire`: the JSON both halves exchange on `/api/access`, and every sentence a person reads | Both |
| `ui` | `ui::PeopleAndAccess` (loads and sends), `ui::PeopleAndAccessView` (draws, no I/O), `ui::NoAccess` and `ui::NoAccessView` (the "no access" page and its button), `ui::BecomeAdmin` and `ui::BecomeAdminView` (the owner's way back in, on that page), `ui::WaitingNotice`, `ui::AdminChangesNotice`, `ui::FlagsAdmin`, `ui::PersonasAdmin` and `ui::PersonaSwitcher` (each with a view that does no I/O), and `ui::ACCESS_CSS`. An app that isn't in a browser gives its own way to send, once (`ui::app::send_with`) | The management app's browser build |
| `server` | `server::handle`, `server::handle_request`, `server::handle_owner`, `server::waiting`, `server::admin_changes`, `server::handle_flags`, `server::handle_personas` and `server::active_persona`, on `auth_sdk_authz`'s `access` and `flags` | The management Worker |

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
  `decline`, `change_level`, `make_admin`, `set_label`, `remove`) and answers the page
  after it. `admin` is refused as a level in `approve` and
  `change_level`: only `make_admin`, which the page confirms, gives it.
- Anyone without `appoint` gets a 403 that names nobody, before the body
  is even read. A bad action is a 400, a store outage a 503 ("nothing was
  changed"), each with a sentence for the admin. An admin who takes their
  own admin level away gets a 200 with `no_longer_admin` and nobody on it.
- **Approving needs a stored request:** nobody is appointed by an ID
  typed in. The request's email goes with it, and the page's label is kept
  instead; one with an `@` is a 400.
- Loading the page deletes requests older than 30 days.
- Route `/api/access/request` (`wire::REQUEST_PATH`) to
  `server::handle_request(&access, &user.sub, email, method, &body, now)`
  for anyone signed in: `GET` answers their own request and account ID
  (`wire::MyRequest`), `POST` asks for access, with an optional
  name (`wire::Ask`). The page shows them the
  ID. Nothing is stored until they press the button,
  so the app keeps no email of people who only looked. Someone who has
  access already gets a 409, and a sign-in with no verified email a 400
  that records nothing.
- Route `/api/access/owner` (`wire::OWNER_PATH`) to
  `server::handle_owner(&access, &owner, &user.sub, email, method, now)`
  for anyone signed in, with the `AUTHZ_BOOTSTRAP_ADMIN` secret as `owner`:
  `GET` answers whether they are the owner and may become an admin
  (`wire::OwnerPage`), `POST` does it. Everyone else gets a no, then a 403.
  It is how the owner gets back in when no admin can sign in.
- **The email must come from a token the Worker verified,** never from
  a request body: the admin approves by it. Pass `user.email` from
  `auth_sdk_token_check`, which reads it from the `EMAIL_CLAIM` that
  `infra`'s `verified-email-for-managers` Action sets only for a verified
  email; when it is `None` the page tells people to ask the admin
  directly.
- Put `server::waiting(&access, &user.sub, now)` in the admin's `/api/me`
  answer: it is `None` for anyone but the admin. The app shows it with
  `ui::WaitingNotice` and names the tab with `wire::people_tab`.
- Put `server::admin_changes(&access, &user.sub, now)` in the same
  answer: it is empty for anyone but an admin. The app shows it with
  `ui::AdminChangesNotice`.
- Route `/api/access/email` (`wire::EMAIL_PATH`) to
  `server::handle_email(&access, &user.sub, method, &body, find)` for
  **Show current email**: `POST` one person's account ID (`wire::EmailAsk`)
  and get the email they sign in with now (`wire::CurrentEmail`). `find`
  asks the account service (`Account::email_of`). Only an admin gets it, and
  only for someone with a level. Nothing keeps the answer. Pass its address
  as `email_url` to `PeopleAndAccess`; without it there is no button.
- On a store made with `moving` (Blue Eel's), someone with no label yet is
  shown by the email the app still keeps.

### In the app

```rust
use auth_sdk_access_ui::ui::{NoAccess, PeopleAndAccess};

rsx! {
    if me.appoint {
        PeopleAndAccess { url: format!("{origin}/api/access"), token }
    }
    // For someone the Worker answered 403:
    NoAccess {
        app: "Blue Eel", email: Some(email), url: format!("{origin}/api/access/request"), token,
        // The owner's **Become an admin** button, for when no admin can sign in:
        owner_url: format!("{origin}/api/access/owner"),
    }
    // For the admin, on the app's main page:
    WaitingNotice { waiting: me.waiting.unwrap_or(0) }
    AdminChangesNotice { changes: me.admin_changes }
}
```

The page links its stylesheet (`assets/access.css`, only design system
tokens, so it takes the app's theme) as a file, so a strict Content
Security Policy needs no inline styles. Its calls go to the app's own
origin (`connect-src 'self'`).

## Flags and personas

Phase 2 of [decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md)
(items 1, 5 and 9), on [`auth_sdk_authz::flags`](../authz/README.md#flags-and-personas).
Every management app gets these by depending on this crate:

- **Flags** (only the admin): each flag in `authz/flags.toml` with its
  description and choices; its state for everyone (**Off for
  everyone**, **On for everyone**, **Only the people listed**); the people
  with their own choice, their end date and why; a picker to give one
  person (the admin or anyone with a level, never a typed ID) their own
  choice, with an optional end date; **Clear**; and the history, in
  plain words. Every change needs a reason. A flag with `people_only` in
  `flags.toml` can't be set to **On for everyone**, and says why.
- **Personas** (the admin and testers): each persona in
  `authz/personas.toml`, the level it views as and its sample data (said once when they all
  share it), a
  button to turn it on for your own account (8 hours, or until
  **Stop**), and whether one is on now.
- **The switcher** (`ui::PersonaSwitcher`), the same thing in compact
  form for the account menu of the product app itself.
- **The banner**, `design_system_dioxus::PersonaBanner`, which the app
  shows on every page while a persona is on, with
  `wire::flags::banner_text` and `ui::stop_persona` for its **Stop**.
- **The tester level.** `auth_sdk_authz::levels::TESTER` is on every
  app's People and access page after its own levels, never in
  `levels.toml` (AUZ-007). It passes no permission check; a tester may
  only turn personas on for themselves.

### In the Worker

```rust
use auth_sdk_access_ui::{server, wire::flags::{FLAGS_PATH, PERSONAS_PATH}};

match path {
    FLAGS_PATH => server::handle_flags(&access, &flags, &user.sub, method, &body, now).await,
    PERSONAS_PATH => server::handle_personas(&access, &flags, &user.sub, method, &body, now).await,
    _ => ...
}
// In the "who am I" answer, for the banner:
let persona = server::active_persona(&flags, &user.sub, now).await;
```

- `/api/flags`: `GET` answers `wire::flags::FlagsPage`; `POST` takes one
  `FlagAction` (`set_state`, `set_for`, `clear_for`). Anyone without
  `appoint` gets a 403 before the body is read. `set_for` refuses anyone
  who isn't the admin or appointed (`server::PICK_FROM_LIST`).
- `/api/personas`: `GET` answers `PersonasPage`; `POST` takes
  `{"action":"start","persona":"<key>"}` or `{"action":"stop"}`, always
  for the caller (there is no field for anyone else). Anyone who is
  neither admin nor tester gets a 403.
- A bad action is a 400, a store outage a 503 ("nothing was changed").

### In the app

```rust
use auth_sdk_access_ui::ui::{FlagsAdmin, PersonaSwitcher, PersonasAdmin};
use auth_sdk_access_ui::wire::flags::banner_text;
use design_system_dioxus::PersonaBanner;

rsx! {
    if me.appoint { FlagsAdmin { url: format!("{origin}/api/flags"), token } }
    if me.appoint || me.tester { PersonasAdmin { url: format!("{origin}/api/personas"), token } }
    if let Some(p) = me.persona {
        PersonaBanner { text: banner_text(&p.name, p.expires_at), on_stop }
    }
}
```

While a persona is on, the app's telemetry sends
`wire::flags::SYNTHETIC_HEADER` (`x-jimhillr-synthetic: 1`), so persona
visits never count in product numbers or money; each app wires that in
its own adoption phase (Blue Eel, Bear Down).

## Delete my account

[Decision 0008](../docs/decisions/0008-delete-my-account.md). For any app
with accounts, not only management ones. Both need the sign-in's ID token
(`WebAuthProvider::id_token`), kept in memory only.

```rust
let sign_in = SignIn {
    url: format!("{api}{}", auth_sdk_access_ui::wire::account::PATH),
    access_token,
    id_token,
};
rsx! {
    AccountGate {
        sign_in,
        // Auth0 asks again only when the last sign-in is over an hour old.
        on_sign_in_again: move |()| again(),
        // Everything a signed-in person sees goes here.
    }
}
```

- `DeleteAccount` is the button and its confirm screen, for the account
  page and **Privacy choices**. `export` is the app's **Download my data**
  page, offered first when it has one. Its children, if any, show on the
  confirm screen: what the app erases at once, for example.
- `AccountGate` shows a deleted account only **Keep my account** and
  **Erase now instead**.
- `on_sign_in_again` calls `WebAuthProvider::sign_in_again(audience,
  Duration::from_secs(3600))`.

## A sign-in that didn't finish

[Decision 0009](../docs/decisions/0009-first-sign-in-says-what-happened.md)
items 1 to 3: one message for each way a sign-in can end without an account,
for any sign-in provider. `wire::sign_in` (no feature needed) picks it and
holds the words; `ui::SignInStopped` draws the card.

```rust
use auth_sdk_access_ui::{ui::SignInStopped, wire::sign_in::{AUTH0_BLOCKED, Ended, Refusals}};

// What your provider and your own rules in it send, word for word.
const REFUSALS: Refusals = Refusals {
    unconfirmed: &[("access_denied", "email_not_confirmed")],
    blocked: &[AUTH0_BLOCKED],
};

// From the address the browser came back to, or the token request.
let ended = Ended { code, description, threw, elsewhere };
rsx! {
    SignInStopped {
        outcome: ended.outcome(&REFUSALS),
        on_sign_in, // starts the sign-in again
        on_leave,   // back to the app, for a blocked account
        on_help,    // the app's own way to ask for help
        // Why your app blocks accounts, and who to ask.
        blocked: rsx! { "..." },
    }
}
```

- `elsewhere` is a `state` that doesn't match the one this tab sent.
  Check it first: it is what stops a link somebody made up.
- `threw` is a token request that got no answer. A refusal is an answer:
  pass its `error` as `code`.
- **Never show `description`.** It comes from the page's address. It is only
  compared with your `Refusals`; `Ended` leaves it out of its
  `Debug` text too.

## Development

```bash
mise run ci   # fmt, clippy and tests with every feature, then wasm32 builds of each
```

The tests draw the page with server-side rendering and read the text a
person sees, and run the Worker half on `auth_sdk_authz`'s memory store.
Tests named `auth_00n_...` are the evals for `AUTH-00n` in
[requirements](../docs/requirements.md).
