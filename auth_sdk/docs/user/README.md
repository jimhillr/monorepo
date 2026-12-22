# auth_sdk user guide

## Who it's for

Two kinds of people use what auth_sdk ships:

- **The admin of a management app,** such as Blue Eel's or Cookbook's,
  who decides who else may use it. You don't need to know anything
  about code: you use the **People and access** page inside the app.
- **Developers adding sign-in or access levels to one of our apps.** The
  library gives you the jimhillr account sign-in (Auth0, through OpenID
  Connect) in the browser and on desktop, the role check, and the shared
  People and access page.

## Getting started

**Admins:** open your app's management app and sign in with your
jimhillr account. You are the admin because your account is written into
the app's settings in the repo, so you can always get in, even if the
app's access list can't be read. Open **People and access** from the
app's menu.

**Developers:** add the crates you need by path from your app (they are
not published):

| Crate | Folder | For |
| --- | --- | --- |
| `auth_sdk` | `auth_sdk/` | Sign-in in the browser (`web::WebAuthProvider`) and on desktop (`native::loopback::sign_in`) |
| `auth_sdk_token_check` | `auth_sdk/token_check/` | Checking an access token in a Worker |
| `auth_sdk_authz` | `auth_sdk/authz/` | The role check, and appointed levels with the `levels` and `d1` features |
| `auth_sdk_access_ui` | `auth_sdk/access_ui/` | The People and access page (`ui`) and its Worker half (`server`) |

Build the sign-in config from the tenant with
`ProviderConfig::auth0(domain, client_id, redirect_url)` and follow the
[README](../../README.md#configuration).

## How to sign in with a passkey

Every jimhillr app signs in on `account.jimhillr.com`, which offers a
passkey beside your password. A passkey is kept by your phone, computer
or password manager and unlocked with your face, fingerprint or screen
lock, so nobody can guess it or trick you into typing it on a fake page.

1. Sign in once with your email and password.
2. When the sign-in page offers to make a passkey, press **Create a
   passkey** and follow your device.
3. Next time, type your email (or pick it from the autofill list) and
   use the passkey instead of the password.

Your password still works, so you can sign in on a device without your
passkey. A passkey works only on `account.jimhillr.com`, the address it
was made for. To remove one, delete it from your device or password
manager.

## How to give people access

You decide who can use your app, and at what level. Each app names its
own levels, such as "Domain expert", and the page says what each one can
do under **What each level can do**.

1. **Ask them to sign in and press Request access.** Send them the
   app's address. When they sign in, they see "You don't have access to
   this app" and a **Request access** button. Once they press it, the
   app tells you wherever you are in it ("1 person is asking for
   access"), the People and access tab shows how many are waiting, and
   their request shows on that page under **Asking for access**, with the
   email they signed in with and the day they asked. You never need
   their account ID.
2. **Check it's them.** Approve only an email you recognize. If you're
   not sure, ask them before you approve.
3. **Approve.** Pick a level next to their email and press **Approve**.
   They can use the app the next time they do anything there, usually
   after reloading the page.
4. **Or decline.** **Decline** removes the request. They aren't told;
   they can press **Request access** again. A request nobody answers is
   deleted after 30 days.

To **change someone's level**, pick a new one next to their email under
**People with access**. It works straight away.

To **take access away**, press **Remove**, then **Yes, remove**. It stops
working the next time they do anything in the app.

**History** lists every change, newest first. Someone who no longer has
access shows as "someone who no longer has access", because the history
never keeps emails.

Your own row says "Set in the repo, so it can't be changed here": nobody,
you included, can make someone an admin or remove the admin from the
page.

## How to make someone a tester

Every app has a **Tester** level beside the ones it names. A tester can
turn a persona on for their own account (see below) and can do nothing
else in the app. Give it like any level: pick **Tester** when you
approve their request, or next to their email under **People with
access**.

## How to set flags

A flag is a switch the app has in its code, such as "The sponsor buttons
on the home page". Flags change how the app looks and behaves, never what
anyone may do. Open **Flags** in the management app (only the admin sees
it).

1. **Say why.** Every change needs a reason in the **Why** box; it goes
   in the history.
2. **For everyone,** pick **Off for everyone**, **On for everyone** or
   **Only the people listed**, and press **Save**.
3. **For one person,** pick them (the admin or anyone with access, so
   you never type an account ID), pick their choice, add an end date if
   it should stop by itself, and press **Give them this choice**. Their
   choice wins over the one for everyone.
4. **To undo one person's choice,** press **Clear** next to them.

Changes work the next time that person loads a page. **History** lists
every change to flags and personas, newest first.

## How to see the app as someone else (personas)

A persona is a kind of user the app knows about, such as "New fan" or
"Guardian". Turning one on shows the app to you as it looks for them, so
you don't need an account for each. Only the admin and testers can.

1. Open **Personas** in the management app, or the persona picker in
   the app's own account menu.
2. Press **See the app as ...** (or pick one and press **View as**).
3. Every page now shows a banner saying whose view it is. Press **Stop**
   on the banner when you're done; it also stops by itself after 8
   hours.

A persona only ever hides things: it never gives you more access than
you have. For a role you don't hold, such as a guardian, it uses sample
data, so nobody's real data is shown or changed, and your visits as a
persona don't count in the app's numbers.

## How to add the People and access page to an app

1. Give the app's schema an `admin` relation and `permission appoint =
   admin`, and list its levels in `authz/levels.toml`
   ([appointed access levels](../../authz/README.md#appointed-access-levels)).
2. In the Worker, turn on `auth_sdk_authz`'s `levels` and `d1` features,
   commit `access::Sql::new("<tenant>").migration()` as a D1 migration,
   route `/api/access` to `auth_sdk_access_ui::server::handle` and
   `/api/access/request` to `server::handle_request`, and put
   `server::waiting` in the admin's "who am I" answer
   ([how](../../access_ui/README.md#in-the-worker)).
3. In the app, mount `PeopleAndAccess` for someone with `appoint`, and
   `NoAccess` for someone the Worker answered with "no access", and
   `WaitingNotice` on the admin's main page
   ([how](../../access_ui/README.md#in-the-app)).
4. For flags and personas, declare them in `authz/flags.toml` and
   `authz/personas.toml`, route `/api/flags` and `/api/personas` to
   `server::handle_flags` and `server::handle_personas`, mount
   `FlagsAdmin`, `PersonasAdmin` and `PersonaSwitcher`, and show
   `design_system_dioxus::PersonaBanner` while a persona is on
   ([how](../../access_ui/README.md#flags-and-personas)).
5. To read the flags in the app, generate its list from
   `authz/flags.toml` in `build.rs` with
   `auth_sdk_authz::flags::codegen::rust_for`, `include!` it, and call
   `READER.load(api, token)` once the person is signed in (or with no
   token when they aren't). An app with no flags gets a reader that never
   calls anything ([how](../../README.md#flags-in-the-browser)).

## Getting help

- **"Only the admin can see who has access."** You're signed in with an
  account that isn't the admin. Sign out and sign in with the admin's
  account.
- **"Only the admin can see and change flags."** Flags are the admin's
  alone; sign in with the admin's account.
- **"Only the admin and testers can use personas."** Ask the admin to
  give you the **Tester** level.
- **"Your sign-in has run out."** Reload the page and sign in again.
- **"There's no request from them to approve."** They were approved or
  declined already, or asked more than 30 days ago. Ask them to press
  **Request access** again.
- **"The access list couldn't be read or changed."** The app's database
  didn't answer, and nothing was changed. Try again in a minute. You can
  still sign in, because the admin doesn't come from that list.
- **Someone you approved still sees "You don't have access to this
  app".** Ask them to reload the page.
- **"Your sign-in has no verified email."** (Someone asking for access
  sees this.) The admin approves people by their email, so a request
  needs one. Verify the email on the account, or ask the admin directly.
- **Lost the admin's account?** Nobody can appoint until a new admin is
  set in the repo; ask the people who run the app.

To report a problem, use the feedback button in the app where there is
one, or tell the person who runs the app.
