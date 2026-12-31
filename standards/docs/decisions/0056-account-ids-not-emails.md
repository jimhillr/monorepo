# 0056. Databases refer to people by account ID, and an email lives only on an open request or invitation

- Status: Proposed
- Decided by: Jim (on approving the pull request that adds this record)
- Date: 2026-12-24
- Asked by: Jim, 2026-12-24:
  - "I think it is pretty important that we don't use emails as keys or
    references anywhere in our databases. A user requesting access should
    be a reference to user_id. [...] if an email is changed, then all
    pending requests get deleted along with it."
  - "I don't think we need a specific temporary table, but temporary data.
    [...] maybe the request includes the relevant data it needs (email,
    name, etc..) since performing the request grants permission to give
    that information to another user. Once the request is completed, then
    we can delete that data since it's no longer needed and all that
    remains is the request_id and the user_id for that request"
  - "Inviting someone to the platform who isn't already a user can work
    similiarly to the request. It's an invite which includes the email and
    once it's completed and the email logs in, then it becomes a user_id
    and the user email is removed."
- Builds on: [0027](0027-one-jimhillr-account.md) (data keyed by account
  ID), [0021](0021-tenant-scoped-product-data.md) (one database per
  product), [zero-downtime deploys](../../../deploy/docs/zero-downtime.md)
- Goes with: [account 0001](../../../account/docs/decisions/0001-change-your-account-email.md)
  (changing an account's email)

## Context

Decision 0027 already says a product keys its data by account ID, and
every key does. But Blue Eel also keeps emails after the request that
needed them is over, and two of those copies do a reference's job:

- **Finding an expert.** A guardian types an email, and Blue Eel finds the
  expert by comparing it with the stored copies.
- **Writing to a guardian.** Notices that can name a child go to a copy
  that is refreshed only when that guardian next signs in to Blue Eel.

## Decision

1. **The account ID is the only reference to a person**, in every
   database. The rules are PID-101 to PID-108 in
   [account-ids.md](../account-ids.md).

2. **A request carries the name and email its receiver needs.** They sit
   on the request's own row, beside the account ID. Asking is the
   permission to share them, so the form says so: "Pat will see your name
   and ana@example.com."

   The email is the confirmed one from the person's sign-in at that
   moment. The name is what they typed for "What should they call you?",
   since Auth0 has none. Neither is guaranteed to be right later, so the
   receiver sees when they were given.

3. **When a request closes, both are erased in the same write.** Closed
   means approved, declined, withdrawn or out of time, 30 days at most.
   What remains is the request's ID and the account ID. A product may
   delete the whole row when its history already keeps the account ID, as
   Blue Eel does.

   If the person changes their email, their open requests are deleted. The
   change screen says so first, and they can ask again.

4. **An invitation works the same way, for someone with no account yet.**
   It carries the email the inviter typed, and we mail that address a
   link. The person signs up or signs in and accepts:

   - The link opens one invitation, and its email is compared with the
     account's. We never search for an invitation by email.
   - The account's email must be **confirmed** and the same. Otherwise
     anyone could sign up with that address and take the invitation.
   - Accepting puts the account ID on the row and erases the email.
   - An invitation nobody answers loses its email at its end date.

   An invitation handed over as a code, like Blue Eel's today, holds no
   email and stays as it is.

5. **After approval, a label.** The person who approves writes what to
   call them, starting from the name on the request: "Ana, school OT". It
   is kept with the access, by the account ID, and goes when the access
   does. A label with an `@` is refused.

   To check who someone is later, **Show current email** looks it up and
   shows it without keeping it. A person with no label shows as their
   level and the day it was given.

6. **Notices look the address up as they are sent.** The product asks the
   account service, "what is the current address of this account?", over
   its private connection. It gets an answer only for a confirmed email on
   an account that isn't blocked or being deleted. If there is no answer,
   the notice waits, as it does today when mail fails.

7. **Finding someone by a typed email asks, and forgets.** The product
   sends the typed address to the account service and gets back an account
   ID or nothing, then checks that ID in its own table. The person typing
   sees one answer for "no such account" and "not one of our experts".

8. **A product's first admin is named by account ID.** Until 2026-12-26 the
   secret `AUTHZ_BOOTSTRAP_ADMIN` was to hold Jim's email, and an app with
   no admin made whoever signed in with it the first one
   ([auth_sdk 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md)
   item 4). A secret isn't a database, but this email does a reference's
   job. If it ever passed to someone else, they would become admin of the
   next new app, and if Jim changed theirs, no new app would know them.

   The secret holds Jim's account ID instead: the same one for every
   product, no address, and nothing to update when the email changes. The
   sign-in must still have a confirmed email and a second factor (off for
   now: Auth0 Free includes none). Done in
   [auth_sdk 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md#amendments),
   amendment 2026-12-26.

   **Replaced 2026-12-27.** Jim chose "Only my verified email" for who may
   claim an app with no usable admin, so the secret holds the owner's email
   again: a lost account comes back with the same email, never with the same
   ID. It stays a secret and is in no database, and the admin's row is still
   keyed by account ID
   ([auth_sdk 0006](../../../auth_sdk/docs/decisions/0006-admin-is-an-in-app-role.md#amendments),
   amendment 2026-12-27, with what it costs).

9. **Two checks keep it so.** `product_db` allows an email column only on
   a table declared as requests or invitations, with an end date and an
   erase when it closes. `chores email-columns`, in the audit, reads every
   migration, including tables made without `product_db`, against a list
   that may only shrink.

A request, from asking to closed:

```mermaid
stateDiagram-v2
    accTitle: The life of the email on a request or invitation
    accDescr: An open request holds an account ID, a name and an email. An open invitation holds only an email. When either closes the name and email are erased and only IDs remain. An email change deletes the person's open requests.
    [*] --> Request: someone asks
    [*] --> Invitation: someone is invited
    Request: Open request (account ID, name, email)
    Invitation: Open invitation (email, no account ID)
    Closed: Closed (IDs only)
    Request --> Closed: approved, declined, withdrawn or out of time
    Invitation --> Closed: accepted by a confirmed email, or out of time
    Request --> [*]: the person changes their email
```

## The permission it needs

Requests and invitations need none: the sign-in carries the email. Items
5 to 7 need `read:users` at Auth0. Jim agreed to that permission on
2026-12-24 for the daily cleanup of unconfirmed accounts
([auth_sdk 0009](../../../auth_sdk/docs/decisions/0009-first-sign-in-says-what-happened.md)).
**This is a second use of it, and it returns an address.** Approving this
record approves the wider use.

Only the account service holds the key. A product can ask only about
account IDs it already has, or an address someone typed. The service logs
counts, never who, keeps nothing, and caps lookups for each product.

## What breaks the rule today

Every database migration in the repo, read on 2026-12-24:

| Column | What it's for | Becomes |
| --- | --- | --- |
| `blue_eel_access_requests.email` | Showing the admin who is asking | Stays: a request, and its row is deleted when it closes |
| `blue_eel_grant_requests.email` | Showing a guardian who is asking | Stays, the same |
| `blue_eel_appointments.email`, and the same table in every product that uses the shared roles library (Cookbook and Bear Down next) | The admin's list, and finding an expert | A label, and item 7 |
| `blue_eel_access_grants.email` | Showing a guardian who they shared with | A label |
| `blue_eel_adult_seen.email` | Sending a guardian notices | Nothing kept; item 6 |
| `blue_eel_mail_outbox.about` | Naming the expert in a waiting notice, 7 days at most | The label |
| Blue Eel's copies of requests and appointments, for an account in its 90 days to undo | Putting them back | No email in the copy, and no request put back: it has closed |
| `requests` in the privacy inbox: `envelope_from`, `from_addr` | Answering mail from people who may have no account | Stays, as an exception. It also counts mail by sender, which should use a hash ([to-do](../../../design_system/issues/privacy-inbox-counts-senders-by-hash.md)) |

No other project's migration on main has an email column. The roles
library was fixed once, for every product that uses it, on 2026-12-27
([auth_sdk AUTH-011](../../../auth_sdk/docs/requirements.md)), before a
second product stored real people. Bear Down's tables, still empty, changed
in one migration. Blue Eel keeps its emails until the steps below.

## Moving Blue Eel

In changes that follow [zero-downtime deploys](../../../deploy/docs/zero-downtime.md),
so the version before always still works:

1. **Add**: the label and name columns. Code writes old and new, and
   reads new first ([how](../../../sparkhill/blue_eel_manage_worker/README.md#names-labels-and-emails),
   done 2026-12-30).
2. **Stop**: code no longer reads or fills the old columns (done
   2026-12-31). They are `NOT NULL` with no default, so a new row still
   names them, with an empty string, until a migration gives them a default
   and the code stops
   ([to-do](../../../sparkhill/issues/blue-eel-emails-2-stop.md)).
3. **Remove**, alone and at least 7 days later: the old columns
   ([to-do](../../../sparkhill/issues/blue-eel-emails-3-remove.md)).

ZDD-009 keeps a copy of what a remove takes out for 30 days. Here the
copy holds the account IDs and leaves the addresses out: keeping them
would defeat the change, and nothing would read them.

## Options considered

| # | Option | Verdict |
| --- | --- | --- |
| 1 | **IDs only; the email sits on an open request or invitation; labels after, lookups at send time** | **Chosen** |
| 2 | Keep the copies and push each new email to every product | Rejected: copies still drift when a push fails, and it breaks Jim's rule |
| 3 | A separate short-lived table of names and emails | Rejected by Jim: the data belongs to the request, so it can sit there |
| 4 | No stored email at all; look every one up, open requests too | Rejected: each page would wait on Auth0, whose Free plan allows about 2 calls a second for everything |
| 5 | The account service sends every product's mail, so no product sees an address | Rejected: a child's nickname would pass through a shared service, and products run their own mail |

## Cost at scale

Scales are monthly active users over all products: 1,000 now, 5,000 at 5x
and 100,000 at 100x.

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 | Auth0's Management API, about 2 calls a second for the tenant; a few lookups a day | About 6 threads, one per to-do |
| 5x | $0 | Same: tens of lookups a day | None for a new product: the erase and checks come with `product_db` |
| 100x | $0 | Same: a few thousand lookups a day, sent one a second, take about an hour | Same |

## Downsides

- **A notice needs Auth0 to be up.** Today it needs only our database. It
  waits and is sent later.
- **People who have access today start with no label.** The admin or
  guardian sees "Domain expert, since 3 December" and can look the person
  up and name them.
- **Changing your email cancels what you were waiting for.** Safe, but a
  surprise if the screen didn't say it first.
- **A name someone typed can be false.** The page says they typed it; the
  confirmed email beside it is what to check.
- **An invitation only works for the address it was sent to.** Someone who
  signs in with another email is told so, and asks for a new invitation.
- **The check reads column names, not contents.** An email pasted into a
  note isn't caught.
