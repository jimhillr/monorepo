# 0001. A person can change their account email and keep everything

- Status: Proposed
- Decided by: Jim (on approving the pull request that adds this record)
- Date: 2026-12-24
- Asked by: Jim, 2026-12-24: "it appears that Auth0 uses email as the
  unique key, so it wouldn't be possible for a user to change their email
  address for our account? What unique id are we using in our databases
  to track their data back to their account? I think being able to change
  email address but not lose your account is a very nice feature."
- Builds on: [auth_sdk 0008](../../../auth_sdk/docs/decisions/0008-delete-my-account.md)
  (the account service, the only holder of an Auth0 key that can change a
  user), [standards 0027](../../../standards/docs/decisions/0027-one-jimhillr-account.md)
  (one account, data keyed by its ID),
  [user trust](../../../standards/docs/user-trust.md)
- Goes with: [standards 0056](../../../standards/docs/decisions/0056-account-ids-not-emails.md)
  (databases refer to people by account ID, never by email)
- Lives here by [standards 0055](../../../standards/docs/decisions/0055-each-product-stands-on-its-own.md)
  item 10, which Jim approved on 2026-12-24: `auth_sdk` is only a generic
  sign-in library, and work on the shared account belongs in `account`.

## The answer to Jim's question

Email isn't the key. Auth0 gives each account a random ID when it is made
(`auth0|` and a string of letters and digits, called `sub`), and that ID
never changes. Every table we have finds a person by it. Email is only
how they sign in and where we write to them. Auth0 allows one account per
email, but lets the email on an account be replaced.

So a change keeps the account, its data, its access levels and its
passkeys. What is missing is a safe way to ask for it, and an end to the
copies of the email Blue Eel keeps, which standards 0056 removes.

An ID of our own
([to-do](../../../auth_sdk/issues/own-user-id.md)) isn't needed for this.
It matters if we ever leave Auth0.

## Why it needs care

**Whoever holds the email holds the account:** Auth0 sends password
resets there. A careless change locks a person out over a typo, or hands
the account to someone who guessed a password. In Blue Eel that account
can hold a child's practice.

## Decision

### Changing it

1. **On each product's own settings page.** **Change email** sits beside
   **Delete my account**, in the product's look and on its own address.
   Because the login is shared, it says so before anything happens: "Blue
   Eel uses a jimhillr account, so this also changes your sign-in for
   other jimhillr apps." If the person is waiting for an answer to a
   request in that product, it says the request will be cancelled (item 13).

2. **Sign in again first.** The person signs in again with a password or
   passkey, and the service accepts only a sign-in from the last 10
   minutes. A passkey is enough, so someone who has lost both their old
   mailbox and their password can still do this.

3. **Prove the new address before anything changes.** We send it a
   six-digit code, typed into the page that asked. It lasts 15 minutes
   and five tries. Until it is right nothing changes, so a typo costs
   nothing. A code, not a link: a link could be opened by a mail scanner,
   or by a stranger who doesn't know what they are agreeing to.

4. **Then switch, in one step.** The account service sets the new email at
   Auth0, already marked confirmed. Auth0 ends the person's sign-in
   sessions when an email changes, so they sign in again with the new
   address. The password and passkeys stay the same.

5. **Tell the old address at once.** The mail names the product the change
   was made in and the time, and has a **This wasn't me** link that works
   for 14 days. It doesn't show the new address in full
   (`a…@example.com`). We don't ask the old address to agree first: losing
   that mailbox is the most common reason to change.

6. **One change every 14 days,** so there is never a chain of changes to
   unpick while the link in item 5 works. An account that is being deleted
   can't change its email.

How a change runs:

```mermaid
stateDiagram-v2
    accTitle: Changing an account's email
    accDescr: After signing in again the person asks for a new address and a code is sent to it. The right code switches the email and tells the old address. For 14 days the old address can take the account back. After that the change is final and the old address is forgotten.
    [*] --> CodeSent: signed in again, new address typed
    CodeSent --> [*]: 15 minutes or 5 wrong tries, nothing changed
    CodeSent --> Changed: right code
    Changed --> Final: 14 days
    Changed --> TakenBack: This wasn't me
    Final --> [*]: old address forgotten
    TakenBack --> [*]: old owner sets a new password
```

### If the account was stolen

7. **This wasn't me gives the account back and shuts the thief out.** The
   link opens a page on the product's own site and does nothing until
   **Take my account back** is pressed. The account service then, in this
   order:
   1. blocks sign-in;
   2. replaces the password with a random one nobody knows;
   3. removes every passkey, since the thief may have added one;
   4. puts the old email back;
   5. unblocks the account and sends the old address a mail to set a new
      password.

   If a step fails, the account stays blocked and the hourly run carries
   on. The new address gets one line saying the change was undone. No
   further change is accepted for a day.

8. **If the old address has been taken meanwhile,** which a thief could do
   by signing up with it, step 4 can't work. The page then asks the owner
   for another address, proves it with a code, and uses that. The thief
   can't block the way back.

9. **Nobody changes an email by hand.** No admin or support button exists.
   Someone with no password, no passkey and no mailbox can't be told apart
   from a thief, so the page says to add a passkey while they can.

### An address that is already in use

10. **Only its owner is told.** Asking for any address gets the same
    answer, "We sent a code". Only after the right code do we say: "That
    address already has its own account. Sign in with it, or erase that
    account first and then come back." So nobody can use this to learn who
    has an account.

11. **Two accounts are never joined.** Joining could put a child's
    records, a teacher's access and a stranger's guess in one account.
    Erasing the unwanted one frees its address within a few hours; an
    account in its 90 days to undo still holds its address.

### Invitations and stored copies

12. **Access already given stays; an open invitation doesn't follow.**
    Access levels and shares are tied to the account ID. Blue Eel's codes
    and share links hold no email and still work. An invitation mailed to
    the old address can only be accepted by an account with that address,
    so the inviter sends a new one. Someone who later signs up with the
    old address gets a new, empty account.

13. **Products keep no copy to refresh, and pending requests are
    cancelled.** Under standards 0056 a product stores an email only
    on an open request or invitation, and looks up the current one to send a
    notice. So the next notice goes to the new address, even in a product
    the person hasn't opened since.

    The account service tells each product that an account's email
    changed, the way it already does for a delete: it says only whose, and
    one that is down is told again every hour. The product deletes that
    account's open requests, as Jim asked. The
    person can ask again. A take-back does the same.

    **Blue Eel's stored copies go first.** Until they do, a notice naming
    a child could still go to the old mailbox, so **Change email** isn't
    switched on before Blue Eel looks addresses up.

### What we keep

14. **The old address for 14 days, then nothing.** The account service
    keeps no email today. It will hold the new address for the 15 minutes
    the code lasts, the old one while the link works, and hashes in place
    of the code and the link. There is no other way to put the old one
    back, so this goes on the exceptions list of standards 0056. Erasing the account removes these
    too. Each product's privacy page says so.

15. **Limits, so nobody can flood a mailbox:** five codes a day for an
    account, three a day to any one address, and 100 mails a day in all.

## What Auth0's Free plan allows

| Needs | Auth0 | Status |
| --- | --- | --- |
| Set the email and mark it confirmed | `PATCH /api/v2/users/{id}` with `email` and `email_verified`; scope `update:users` | We hold it |
| Block, and set a random password | The same call; a password must go in a call of its own | We hold it |
| Send the mail to set a new password | `POST /dbconnections/change_password`, a public call | Needs no scope |
| Remove passkeys | `DELETE /api/v2/users/{id}/authentication-methods`; scope `delete:authentication_methods` | **New permission**, approved by Jim in one Infra Mint run |
| End sessions directly | The sessions API is Enterprise only | Not used: Auth0 says changing an email or password ends them |

Auth0's site can't be opened from an agent session, so this was read
through search results. The
[first to-do](../../issues/change-email-1-check-auth0.md) proves each
point on the live tenant before anything is built on it.

## Options considered

| # | Option | Verdict |
| --- | --- | --- |
| 1 | **Our code to the new address, then switch, with 14 days to take it back** | **Chosen** |
| 2 | Switch first and let Auth0 mail a confirmation link | Rejected: a typo locks the person out |
| 3 | Ask the old address to agree too | Rejected as a rule: it shuts out anyone who lost that mailbox. The 14 days cover theft instead |
| 4 | Wait some days before switching | Rejected: it delays everyone, and a thief with the password is inside either way |
| 5 | Make a new account and move the data | Rejected: every product would need a move |

## Cost at scale

Scales are monthly active users over all products: 1,000 now, 5,000 at 5x
and 100,000 at 100x, with 1% changing their email in a month and three
mails a change. No new vendor, Worker or database.

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 | Workers Paid's 3,000 mails a month, shared with sign-in mail: about 30 | About 4 threads, one per to-do |
| 5x | $0 | Same: about 150 | About half an hour per product for the screen |
| 100x | About $1 | Same: about 3,000, at $0.35 per 1,000 past the allowance. The 100 a day in item 15 is raised first | Same per product |

## Downsides

- **An old mailbox keeps its power for 14 days.** An employer who reads a
  former worker's mail could take the account back in that time. They
  could already have reset its password before the change, so this makes
  the old risk last longer but adds no new one.
- **A thief can still do harm in the meantime:** read, download or delete.
  Taking the account back stops them but can't undo what they saw.
- **An app already open keeps working for up to an hour** after a
  take-back, until its access token runs out.
- **The key can do one more thing.** `delete:authentication_methods` could
  remove anyone's passkeys. The same key can already block or delete an
  account.
- **A phone may still label the passkey with the old address.** It works;
  only the label is old. The check records what people see.

## Follow-up

In order:

1. [Check Auth0 on a test account](../../issues/change-email-1-check-auth0.md),
   no code.
2. [The lookup](../../../auth_sdk/account/README.md#looking-up-an-email)
   (done 2026-12-30), then
   [Blue Eel's names, labels and lookups](../../../sparkhill/blue_eel_manage_worker/README.md#names-labels-and-emails)
   (done 2026-12-30).
3. [The change in the account service](../../issues/change-email-2-account-service.md):
   the code, the switch, the notice and the take-back.
4. [Blue Eel's screens](../../../sparkhill/issues/blue-eel-change-email.md).
5. [Every other product with sign-in](../../issues/change-email-3-other-products.md).

## Sources

Read through search on 2026-12-24.

- Auth0 docs, [Update a user](https://auth0.com/docs/api/management/v2/users/patch-users-by-id)
  and [normalized user profiles](https://auth0.com/docs/manage-users/user-accounts/user-profiles/normalized-user-profiles)
  (the user ID is unique and never changes).
- Auth0 Support, [Changing certain profile attributes terminates session](https://support.auth0.com/center/s/article/Changing-email-verified-terminated-session);
  Auth0 Community, [Changing password/email via Management API](https://community.auth0.com/t/changing-password-email-via-management-api-forced-the-user-to-relogin/39431),
  though [some people report an old session surviving](https://community.auth0.com/t/spa-invalidate-all-sessions-on-password-change/52902/4).
- Auth0 Community, [The specified new email already exists](https://community.auth0.com/t/error-the-specified-new-email-already-exists/53773).
- Auth0 docs, [Delete all authentication methods](https://auth0.com/docs/api/management/v2/users/delete-authentication-methods)
  and [Manage user sessions](https://auth0.com/docs/manage-users/sessions/manage-user-sessions-with-auth0-management-api)
  (Enterprise only).
- OWASP, [Authentication cheat sheet](https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html):
  sign in again, confirm the new address, tell the old one. For accounts
  without a second factor it also asks the old address to agree, which
  option 3 turns down.
