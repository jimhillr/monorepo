# auth_sdk user guide

## Who it's for

Three kinds of people use what auth_sdk ships:

- **Anyone with a jimhillr account,** who can delete it from any app.
- **The admin of a management app,** such as Blue Eel's or Cookbook's,
  who decides who else may use it. You don't need to know anything
  about code: you use the **People and access** page inside the app.
- **Developers adding sign-in or access levels to one of our apps.** The
  library gives you the jimhillr account sign-in (Auth0, through OpenID
  Connect) in the browser and on desktop, the role check, and the shared
  People and access page.

## Getting started

**Admins:** open your app's management app and sign in with your
jimhillr account. Open **People and access** from the app's menu. If it
lists you as **Admin**, admins are people in your app and you can make
more of them. If it says **The admin** is "Set in the repo", your app
hasn't moved yet and has that one admin.

**Developers:** add the crates you need by path from your app (they are
not published):

| Crate | Folder | For |
| --- | --- | --- |
| `auth_sdk` | `auth_sdk/` | Sign-in in the browser (`web::WebAuthProvider`) on desktop (`native::loopback::sign_in`) and on phones and tablets (`native::app_link::sign_in_with`) |
| `auth_sdk_token_check` | `auth_sdk/token_check/` | Checking an access token in a Worker |
| `auth_sdk_authz` | `auth_sdk/authz/` | The role check, and appointed levels with the `levels` and `d1` features |
| `auth_sdk_access_ui` | `auth_sdk/access_ui/` | The People and access page (`ui`) and its Worker half (`server`) |
| `auth_sdk_account` | `auth_sdk/account/` | **Delete my account**: what goes over the wire, and a product's delete handler (`product`) |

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

## How to delete your account

1. Open the app's account page, or **Privacy choices**, and press
   **Delete my account**.
2. Read what goes and when. Your account and everything you made with it
   go from every app you sign in to with it, not only this one. Press
   **Download my data** first if you want a copy.
3. Press **Delete my account** again. If you last signed in more than an
   hour ago, you sign in again first.

Everything is hidden at once. **To undo it,** sign in to any of the apps
within 90 days and press **Keep my account**. After 90 days everything is
erased for good.

If you don't want to wait, press **Erase now instead**. You can't undo
that, you can't sign in any more, and everything is erased within a few
hours.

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
   name they gave, the email they signed in with and the day they asked.
   You never need their account ID.
2. **Check it's them.** Approve only an email you recognize. If you're
   not sure, ask them before you approve.
3. **Approve.** Pick a level, write what to call them ("Ana, school
   therapist"; it starts as the name they gave) and press **Approve**.
   Their email is erased then, so the label is how you'll know them. It
   can't be an email.
   They can use the app the next time they do anything there, usually
   after reloading the page.
4. **Or decline.** **Decline** removes the request. They aren't told;
   they can press **Request access** again. A request nobody answers is
   deleted after 30 days.

To **change someone's level**, pick a new one next to their name under
**People with access**. It works straight away.

To **take access away**, press **Remove**, then **Yes, remove**. It stops
working the next time they do anything in the app.

To **change what someone is called**, press **Rename**. Someone nobody
named shows as their level and the day they got it, such as "Tester
(access since Dec 12, 2026)": press **Name them**.

**History** lists every change, newest first. Someone who no longer has
access shows as "someone who no longer has access", because the history
never keeps names or emails.

Blue Eel still shows the emails of the people it gave access to, and has
no labels yet.

In an app that hasn't moved yet, the admin's row says "Set in the repo, so
it can't be changed here": nobody can make someone an admin or remove the
admin from the page.

## How to make someone else an admin

An admin can do everything in the app, including making and removing
admins. Keep at least two, so nobody is locked out if one can't sign in.
The page reminds you while there is only one. Ask each admin to sign in
with a [passkey](#how-to-sign-in-with-a-passkey), because an admin's
account can change everyone's access.

1. They need a level already, or a request waiting under **Asking for
   access**.
2. Press **Make admin** next to their name.
3. Check who the question names, then press **Yes, make admin**.

Every admin sees a notice about it for 14 days, wherever they are in the
app. If you see one you didn't expect, open **People and access** and
check who is an admin.

To **stop someone being an admin**, pick another level next to their
name, or press **Remove**. Any admin can do it to any other, and to
themselves. The last admin can't be changed or removed: make someone else
an admin first.

**A new app** has no admin until its first one signs in. That is the
app's owner, by the email the people who run the app saved for it. Anyone can copy
their own account ID from the "You don't have access to these pages"
page. It stays the same when their email changes.

## How to make someone a tester

Every app has a **Tester** level beside the ones it names. A tester can
turn a persona on for their own account (see below) and can do nothing
else in the app. Give it like any level: pick **Tester** when you
approve their request, or next to their name under **People with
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
   commit `access::Sql::new("<tenant>").migration()` and
   `.admin_migration()` as D1 migrations, open the store with
   `Access::in_app`, call `Access::bootstrap` for each signed-in person
   ([admins in the app](../../authz/README.md#admins-in-the-app)),
   route `/api/access` to `auth_sdk_access_ui::server::handle` and
   `/api/access/request` to `server::handle_request`, and put
   `server::waiting` and `server::admin_changes` in the admin's "who am
   I" answer
   ([how](../../access_ui/README.md#in-the-worker)).
3. In the app, mount `PeopleAndAccess` for someone with `appoint`, and
   `NoAccess` for someone the Worker answered with "no access", and
   `WaitingNotice` and `AdminChangesNotice` on the admin's main page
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

## How to say why a sign-in didn't finish

Every app should say what happened, not only "Sign-in failed". Tell the
library which refusals your sign-in provider uses for an unconfirmed email
and a blocked account, and mount `SignInStopped`: it picks one of six
messages (confirm your email, the account is blocked, you left, it started
in another tab, the connection dropped, anything else) and gives the next
step as a button ([how](../../access_ui/README.md#a-sign-in-that-didnt-finish)).

## How to add Delete my account to an app

Do this as soon as an app keeps something on our side for a signed-in
person. It takes one pull request:

1. In [account_worker/wrangler.toml](../../account_worker/wrangler.toml),
   add the app to `PRODUCTS` (its name, binding, API audience and Auth0
   client IDs) and a `[[services]]` entry for its Worker.
2. In the app's Worker, add a `[[services]]` binding named `ACCOUNT` to
   `jhr-sv-p1-aa57ecnj`, mount `auth_sdk_account::product::route` before
   anything else, and answer 403 to every signed-in call of an account
   that `OwnedTables::closed` says is closed
   ([how](../../account/README.md)).
3. In the app, wrap what signed-in people see in `AccountGate`, and put
   `DeleteAccount` on the account page and under **Privacy choices**
   ([how](../../access_ui/README.md#delete-my-account)).
4. Say on the privacy page what is kept after a delete (PRIV-304).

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
  didn't answer, and nothing was changed. Try again in a minute. If admins
  are people in your app, you can't manage it until the database is back.
- **Someone you approved still sees "You don't have access to this
  app".** Ask them to reload the page.
- **"Your sign-in has no verified email."** (Someone asking for access
  sees this.) The admin checks who is asking by their email, so a
  request needs one. Verify the email on the account, or ask the admin directly.
- **"They're the only admin."** Make someone else an admin first, then
  change or remove this one.
- **Lost an admin's account?** Another admin can remove it and make a new
  one. If there is no other admin, the app's owner can sign in with their
  own email, open the admin pages and press **Become an admin**. Only the
  owner sees that button, and every admin sees that they used it. If that
  doesn't work either, the people who run the app can
  [start again with a new first admin](../runbooks/break-glass-admin.md).

To report a problem, use the feedback button in the app where there is
one, or tell the person who runs the app.
