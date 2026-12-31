# auth_sdk requirements

What auth_sdk promises the people who use what it ships. These cover the
People and access page (`access_ui/`) that every management app mounts
([decision 0002](decisions/0002-one-admin-appoints-access-levels.md));
the sign-in flows still need theirs
([issue](../issues/write-requirements.md)). Format:
[standards/docs/evals.md](../../standards/docs/evals.md).

## AUTH-001: An app's admin can see and change who has access, in plain words

- Priority: must
- Why: Jim appoints domain experts and curators himself, from the app,
  without a PR or knowing anyone's account ID (decision 0002).
- Accept: the page lists who is asking (by name, email and day), who has
  which level (by the label an admin wrote), what each level can do, and every change in plain sentences;
  approve, decline, change level and remove each take one or two clicks;
  no account ID or relation name is ever shown.

## AUTH-002: Only the admin can see or change who has access

- Priority: must
- Why: who may use a management app protects the product's users; a
  mistake or an outage must never let someone in.
- Accept: anyone without the app's `appoint` permission gets "no" and
  learns nobody's email; an admin set in the repo can't be changed from
  the page, and one in the app only as AUTH-010 says; approving needs a request from that person and shows
  the email they signed in with, not one typed into the page; a
  database outage changes nothing and says so.

## AUTH-003: The access pages never send anyone off the app

- Priority: should
- Why: applications never link to GitHub or any forge (AGENTS.md, Jim
  2026-12-05).
- Accept: the People and access and "no access" pages have no link to a
  forge or another site.

## AUTH-004: Someone without access can ask for it with one button

- Priority: should
- Why: Jim, 2026-12-12: "if you don't have access, it should just
  generically say so and have a button to request access. That button
  should send a notification to me somewhere requesting access for that
  user id." A person who signs in and sees nothing needs to know what
  happens next, without asking anyone for an account ID.
- Accept: the "no access" page says generically that the account has
  no access, shows no account ID, and offers a **Request access**
  button; nothing about the person is stored until they press it; after
  pressing, it says the request was sent and when, that the admin will
  see it in the app, to reload once approved, and that an unanswered
  request is deleted after 30 days; a sign-in with no verified email
  records nothing and says to ask the admin directly.

## AUTH-005: The admin is told about requests inside the app

- Priority: should
- Why: Jim wants the request to reach him "ideally within the
  management app", so he doesn't have to open People and access to find
  out someone is waiting.
- Accept: while anyone is asking, the admin sees "N people are asking
  for access" wherever they are in the app and the People and access tab
  shows the count; nobody else learns the count; a store outage hides
  the notice rather than failing the app.

## AUTH-006: An app's admin sets flags in plain words, for everyone or one person

- Priority: must
- Why: Jim, 2026-12-14: "I want all the apps to function in similar
  ways ... a way to flip a flag for a particular user (in this case me)"
  ([decision 0007](decisions/0007-per-user-flags-and-personas.md) item 1).
- Accept: the Flags page lists each flag the app declares with its
  description, its state for everyone and the people with their own
  choice (with its end date and why); the admin sets the state for
  everyone, gives one person a choice with an optional end date, and
  clears it; every change and the history read as plain sentences; no
  account ID is ever shown.

## AUTH-007: Only the admin sees or changes flags, and only for people the app knows

- Priority: must
- Why: flags change what people see; a typed account ID or a forgotten
  reason makes a change nobody can explain later (decision 0007 items 1
  and 9).
- Accept: anyone without the app's `appoint` permission gets "no" and
  learns nobody's email; one person's choice can go only to the admin or
  someone with a level, picked from a list; every change needs a reason;
  a database outage changes nothing and says so.

## AUTH-008: The admin and testers see the app as a persona, on their own account only

- Priority: must
- Why: Jim, 2026-12-14: "turn on a persona for my account such that I
  don't need a slew of accounts to try different flags and personas"
  (decision 0007 item 5).
- Accept: every app has a **Tester** level the admin can give, which
  grants nothing else; the admin and testers can turn any declared
  persona on and off for themselves, from the Personas page or a
  switcher, and never for anyone else; everyone else gets "no"; while
  one is on, a banner names it with a **Stop** button; it ends by itself
  after 8 hours.

## AUTH-009: Anyone can delete their account from any app, and change their mind for 90 days

- Priority: must
- Why: Jim, 2026-12-23: "If it is one click to create an account, it
  should be one click to remove it." (risk decision 0004, PRIV-201, 202,
  302 and 303).
- Accept: one button and one confirm screen that says what goes and when;
  a sign-in older than an hour is made again first; every product hides
  the person's data at once and refuses their calls; signing in within 90
  days shows only **Keep my account** and **Erase now instead**, and
  keeping it brings everything back; after 90 days, or two hours after
  **Erase now instead**, every product erases its rows, and only then is
  the Auth0 user deleted; a product or Auth0 being down delays that and
  loses nothing.

## AUTH-010: Admins make other admins, and an app always has one

- Priority: must
- Why: Jim, 2026-12-14: "at some point we can give someone else admin
  through the app itself. There always needs to be one but we shouldn't
  have to store anything in the repo once it's bootstrapped"
  ([decision 0006](decisions/0006-admin-is-an-in-app-role.md)).
- Accept: in an app whose admins are in the app, only an admin can make,
  move or remove an admin, and only someone who has a level or asked for
  access; the page confirms who first; the last admin can't be
  removed or moved, by the page or by a query on the database; every
  admin sees each change for 14 days; one admin alone is told to add
  another; the first admin is only whoever signs in with the owner's
  verified email, while the app has none; when no admin can sign in, that
  same person, and nobody else, becomes one with one button; the "no access" page shows
  people their own account ID; a database outage makes nobody
  an admin.

## AUTH-011: Nobody's email is kept once their request is answered

- Priority: must
- Why: a list of who has access doesn't need anyone's address, and a
  database that holds none can't leak one
  ([standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md)
  items 1 and 5).
- Accept: asking for access offers an optional name, and says who will see
  the name and email and that both are erased once answered, or after 30
  days; approving, declining or making an admin deletes the request; the
  person who approves can write a label, starting from the name, and
  change it later; an email as a name or label is refused; someone with no
  label shows as their level and the day it was given; no access or flag
  table holds an email after an approval, or after the first admin gets
  in. Blue Eel, which had real people first, keeps names and labels too,
  and still fills its old email column until
  [its next step](../../sparkhill/issues/blue-eel-emails-2-stop.md).

## AUTH-012: A product can ask for an account's current email, and learns nothing else

- Priority: must
- Why: a product that can ask doesn't have to keep a copy that goes stale
  ([standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md)
  items 5 to 7).
- Accept: a registered product gets the confirmed email of an account ID,
  or the account ID for an email somebody typed; it gets the same nothing
  when the account is unknown, unconfirmed, blocked or being deleted; when
  Auth0 is down or a daily limit is reached it gets an error, never a
  nothing; the account service keeps and logs only counts by product and
  reason.
