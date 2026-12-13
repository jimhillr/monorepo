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

## Getting help

- **"Only the admin can see who has access."** You're signed in with an
  account that isn't the admin. Sign out and sign in with the admin's
  account.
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
