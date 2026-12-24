# 0009. A first sign-in says what happened, and an unconfirmed email gets a limited day

- Status: Accepted (Jim approved [PR 2101](https://github.com/jimhillr/monorepo/pull/2101)
  on 2026-12-24, then asked the same day for the one daily cleanup job of
  items 8 and 9)
- Decided by: Jim
- Date: 2026-12-24
- Asked by: Jim, 2026-12-24, after testing Blue Eel: "The failure to
  sign-in interface in blue eel is pretty bad though. I just get a random
  red error in the upper left reading: 'Sign-in didn't work. Check the
  connection and try again.'. It was also not clear during sign-up that i
  was being rejected because my email wasn't verified. Is it possible to
  let folks log in for up to 1 day before email is verified. Maybe we
  don't let them request access to admin or expert or whatever until
  it's verified."
- Builds on: [decision 0005](0005-keep-universal-login-on-our-domain.md)
  (Auth0's page on `account.jimhillr.com` is the only place a password is
  typed), [decision 0008](0008-delete-my-account.md) (the account
  service, the only holder of an Auth0 key that can change users),
  [sparkhill decision 0006](../../../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md)
  item 2 (every adult action in Blue Eel needs a verified email; this
  record keeps that rule),
  [user trust](../../../standards/docs/user-trust.md)
- Changes: the Post-Login Action `verified-email-for-managers`
  ([`auth0.rs`](../../../infra/src/stacks/auth0.rs)), which today ends an
  unconfirmed sign-in at Auth0 (Jim, 2026-12-15)
- Applies to: every product that signs in with a jimhillr account. Blue
  Eel is the worked example because Jim was testing it.

## Context

What a person sees today when a sign-in to Blue Eel doesn't finish, read
from the code on `main`
([`device.js`](../../../sparkhill/blue_eel/src/device.js),
[`learner_session.rs`](../../../sparkhill/blue_eel/src/learner_session.rs)):

| What really happened | What Auth0 sends back | What Blue Eel says |
| --- | --- | --- |
| The email isn't confirmed yet | `access_denied`, with our sentence about the verification email | "Sign-in was cancelled. Nothing changed." |
| The account is blocked, such as one being erased | `unauthorized`, "user is blocked" | "Sign-in didn't work. Check the connection and try again." |
| The person pressed Back or closed the page | `access_denied` | "Sign-in was cancelled. Nothing changed." |
| The network dropped while finishing | nothing | "Sign-in didn't work. Check the connection and try again." |
| Anything else | another code | "Sign-in didn't work. Check the connection and try again." |

The app throws away the reason Auth0 gives, so two of five answers are
wrong and one blames the connection for a refusal that was correct. The
sentence is a small red line at the top left of the page. Cookbook's
management app has the same catch-all sentence
([`session.rs`](../../../cookbook/manage/src/session.rs)).

Three facts shape the design:

- **We don't own the sign-in page.** Wrong email or password, too many
  tries and the sign-up form are Auth0's screens (decision 0005). Our
  apps see only how a sign-in ended.
- **Blue Eel already refuses adult actions without a verified email.**
  Its API Worker answers "sign in with an email your jimhillr account has
  verified first" on sessions, guardians, grants, programs and schools.
  Auth0 ending the sign-in first only hides that, with a worse message.
- **There is one way to sign in.** The tenant has one database connection
  (email with a password or passkey) and no social sign-in, so Auth0
  never joins two accounts by email.

## The idea

Say what happened, in the middle of the page, in the app's own look. Let
a new account in before its email is confirmed, for one day, holding back
everything that touches another person, a child's data or mail. After
that day the account can only confirm or delete itself, it gets one reminder at
day 7, and an account that never confirmed is removed at day 14.

How an account's email standing changes:

```mermaid
stateDiagram-v2
    accTitle: An account's email standing from sign-up to confirmed or removed
    accDescr: A new account is limited for one day. Confirming the email at any time makes it full. After one day unconfirmed it can only confirm or delete itself. It is reminded once at day 7. After fourteen days unconfirmed it is removed.
    [*] --> Limited: sign up
    Limited --> Full: email confirmed
    Limited --> ConfirmOnly: one day passes
    ConfirmOnly --> Full: email confirmed
    ConfirmOnly --> ConfirmOnly: day 7, one reminder
    ConfirmOnly --> Removed: day 14, never confirmed
    Limited --> Removed: Delete my account
    Removed --> [*]
```

## Decision

### Messages

1. **One message per outcome, the same words in every product.** The
   words and the rule that picks them live in `auth_sdk`, so Blue Eel,
   Cookbook, Cued and the rest can't drift. The message is a card in the
   page's main area with a heading, one or two sentences and the next
   step as a button. It is announced to screen readers, and is never
   only a colored line.

   | Outcome | How the app knows | Heading | Says | Buttons |
   | --- | --- | --- | --- | --- |
   | Email not confirmed (until item 4 is built, and after it for a day-old account) | Our own code from the Action | **Confirm your email to carry on** | "We sent a link to the address you signed up with. Open it, then sign in again. It may be in spam." | **Sign in again** (and **Send it again** once item 6 is built) |
   | Account blocked | `unauthorized` with "user is blocked" | **This account can't sign in** | "If you asked us to erase it, that is under way and can't be undone. In a few hours you can make a new account with the same address. If you didn't ask, write to privacy@jimhillr.com." | **Back to the app** |
   | Left before finishing | `access_denied` without our code | **You left before signing in** | "Nothing changed." | **Sign in** |
   | Came back to a different tab or device, or took too long | The `state` doesn't match | **That sign-in started somewhere else** | "Start it again from this page." | **Sign in** |
   | The network dropped | The request to finish threw | **We couldn't reach sign-in** | "Check the connection and try again. Nothing changed on your account." | **Try again** |
   | Anything else | Any other code | **Sign-in didn't finish** | "Nothing changed on your account. Try again, and if it keeps happening tell us this code:" then the short code Auth0 sent, such as `server_error` | **Try again**, **Get help** |

2. **Only the code picks the message, never text from the address bar.**
   The app shows our own sentence for a code it knows. It never prints
   `error_description`, which arrives in the page's address and so could
   be written by anyone who crafts a link. The Action's refusal carries a
   fixed code (`email_not_confirmed`) in place of today's sentence.

3. **Nothing here tells a stranger whether an address has an account.**
   Every message in item 1 appears only after Auth0 has checked a
   password or passkey, or names no account at all. "Wrong email or
   password" stays one sentence on Auth0's page for both cases. A
   finished erase looks the same as an account that never existed. What
   Auth0's own sign-up form says about an address already in use is
   outside our pages, so the build checks it on the live tenant
   ([to-do](../../issues/first-sign-in-check-what-auth0-reveals.md)); the
   blocked message is used only if that check shows Auth0 gives the
   "blocked" answer after a correct password and not before.

### The limited day

4. **A new account signs in before its email is confirmed.** The Action
   stops refusing. For an unconfirmed account it puts no email in the
   token, as today, and adds when the account was made. `auth_sdk`'s
   token check turns that into one of three standings that every product
   reads the same way: **full**, **limited** (first 24 hours) or
   **confirm only** (after that).

5. **A limited account can do only what touches nobody else.** It sees
   one line at the top of every signed-in page: "One step left: confirm
   your email. We sent a link to the address you signed up with." with
   **Send it again**. Confirming takes effect at the next sign-in, so
   the confirm step also offers **I've confirmed it**, which signs in
   again.

   | A limited account can | It waits for a confirmed email |
   | --- | --- |
   | Sign in and out, and look around the signed-in app | Asking for any appointed level: admin, expert, educator, curator, tester |
   | Keep settings and things that are only its own, such as a watchlist or a favorite team | Anything about a child: adding a learner, a learner session, practice kept on our servers |
   | Send feedback, answered in the app | Sending, seeing or accepting an invitation, and any sharing |
   | Use **Delete my account** | Being found by email: nothing addressed to its address is shown, counted or hinted at |
   | | Any mail from us except the confirmation mail: support replies, guardian notices, receipts |
   | | Paying or sponsoring |

   The right column is one rule: **until the address is proven, we
   treat it as possibly someone else's.** So we don't mail it, don't
   attach anything waiting for it, and don't let it speak for a person.

6. **Send it again goes through the account service.** It already holds
   the one Auth0 key that may do this, and checks the person's own token.
   One mail every five minutes and five a day for an account, so the
   button can't be used to flood a stranger's inbox.

7. **After one day the account can only confirm or leave.** Signing in
   still works and shows one page: **Confirm your email to carry on**,
   **Send it again**, and **Delete this account** for someone who
   mistyped their address and wants to start over. Nothing the account
   kept is lost; it shows again once the email is confirmed.

8. **One reminder at day 7, removed at day 14, with nobody in the
   loop** (Jim, 2026-12-24: "7 days seems pretty short. maybe send a
   reminder in 7 days but delete after 14"). The reminder is the
   confirmation mail sent once more, so it stays inside item 5's rule on
   what we mail to an unproven address. At day 14 the account is erased
   through decision 0008's steps, with no undo window, since nobody
   proved it was theirs. The line in item 5 and the mail both give the
   date. This frees the address for its real owner.

9. **One daily job does it for every jimhillr account, and no app takes
   part** (Jim, 2026-12-24: "All accounts on jimhillr will behave this
   way and individual apps need not care about it. We can just have a
   simple job run each day and do an account cleanup process."). The
   job runs in the account service, which already holds the Auth0 key
   and already runs on a schedule. Each day it asks Auth0 for accounts
   whose email is unconfirmed and that were made 7 or more days ago,
   taking only each account's ID, the day it was made and whether it was
   reminded, never the address. It sends the reminder once and marks
   the account as reminded. At day 14, and never sooner than 7 days
   after the reminder, it reads that one account again and erases it
   only if the email is still unconfirmed. No person approves or starts
   a run, nothing about it is in pane, and products keep no list and
   show no page for it. It keeps no email address in its logs or its
   database: a run records counts only.

   Asking Auth0 for that list needs one more permission on the
   service's key, `read:users`. Auth0 has nothing narrower, and it can
   read every account's profile, email included; the job asks only for
   the three fields above. Jim agreed to that one approval on
   2026-12-24. It is made once, when the key is re-minted
   ([iam](../../../iam/AGENTS.md)), and never again per run.

10. **The confirmation mail says what to do if it wasn't you.** "Someone
    made a jimhillr account with this address. If that was you, confirm
    it. If not, do nothing: the account is removed 14 days after it was
    made and can't be used for anything that involves you until then."

### Blue Eel and children's data

11. **Nothing about a child is kept before the email is confirmed.**
    Sparkhill decision 0006 item 2 stands: the adult question, adding a
    learner, sessions, programs, schools, invitations and asking to join
    as an expert all need a verified email, and the API Worker already
    refuses them. A guardian's notices go to that address, so consent
    given from an unproven one would be consent we can't show. A limited
    account in Blue Eel sees the welcome page and what each role adds,
    and each first run shows the confirm step in place of its form. Guest
    practice stays free on the device as it is today. The consent human
    task ([HUM-EQXE, the lawyer review](../../../issues/human/review-blue-eel-guardian-consent-with-a-lawyer.md))
    is not changed by this record.

### Linking and invitations

12. **People are matched by account, and by email only when the token
    carries a verified one.** An invitation, a grant or an appointment
    made out to an address attaches only when an account signs in with
    that address verified, at the moment of accepting. A limited account
    is told nothing about what waits for its address. If a second way to
    sign in is ever added, such as Google, Auth0 must not join accounts
    by email unless both sides are verified, and that change needs its
    own decision.

### A code at sign-up, if Auth0's Free plan allows it

13. **Try confirming the email with a code on the sign-up page.** Auth0
    can send a one-time code during sign-up and create the account only
    once it is typed, so a new account is confirmed from its first
    second and never enters the limited day. That would be better than
    items 4 to 10 for new accounts: one step people know, and nobody can
    make an account on an address they can't read. It needs Auth0's
    Flexible Identifiers switched on for our connection. Whether the Free
    plan allows the code, and how it sits with passkeys, isn't stated in
    Auth0's docs, and on 2026-12-19 the same connection refused email
    one-time codes for signing in. So it is a
    [trial through IaC](../../../infra/issues/first-sign-in-code-at-sign-up-trial.md),
    not a promise. Items 4 to 10 are built either way: they cover every
    account that exists today and anyone whose code never arrives.

## Mockups

Drawn in plain HTML for this decision, in Blue Eel's colors. The built
card and line come from the design system.

Today, and the same refusal with item 1's card:

![Today's red line at the top left beside the new card that says to confirm the email](0009/before-after.png)

The other outcomes:

![Four cards: this account can't sign in, you left before signing in, we couldn't reach sign-in, sign-in didn't finish](0009/cards.png)

A limited account on Blue Eel's welcome page, and a guardian's first run
while the email is unconfirmed:

![The welcome page with the one step left line, and Set up your family showing the confirm step](0009/limited.png)

After one day:

![The confirm only page with Send it again and Delete this account](0009/confirm-only.png)

## What can go first

Items 1 to 3 need no change at Auth0 and no approval run: the app keeps
the code Auth0 sends and shows the right card. Until the Action sends its
fixed code, the app matches the Action's present sentence exactly. That
is one small pull request
([to-do](../../issues/first-sign-in-1-say-what-happened.md)) and fixes
what Jim saw, including the true answer for an account being erased.

## Options considered

| # | Option | Verdict |
| --- | --- | --- |
| 1 | **Clear messages now; a limited day, then confirm only, reminded at day 7, removed at day 14; try a sign-up code** | **Chosen** |
| 2 | Clear messages only, keep refusing at Auth0 | Kept as the first step. On its own a new person still bounces off the app once before they can use it |
| 3 | Let unconfirmed accounts in with no time limit | Rejected: accounts on other people's addresses would pile up, and the real owner could never sign up |
| 4 | Let unconfirmed accounts do everything for a day | Rejected: a stranger could ask for expert access, accept an invitation or add a child under someone else's address |
| 5 | Only the sign-up code | Not yet: unproven on the Free plan, and it does nothing for accounts that exist |
| 6 | Our own sign-up page | Rejected by decision 0005: passwords would pass through our code |

## Cost at scale

No new vendor, Worker or database. The account service gains one route
and one daily job, and its key gains one permission (`read:users`). The design adds no Action: Auth0's Free plan allows
5 Actions and Forms together, we use 2 Actions and 1 retired Form.

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 | Auth0 Free's 5 Actions and Forms: stays at 3, and 2 once the [retired form](../../../infra/issues/delete-verify-email-check-flow.md) goes | About 6 threads, one per to-do |
| 5x projects | $0 | Same; each new product reads the standing from `auth_sdk` and adds no Auth0 piece | About an hour per product to place the line and the card |
| 100x projects | $0 | Auth0's 25,000 monthly active users, where unconfirmed sign-ups now count for up to 14 days; resent mail is capped at 5 a day an account | Same per product |

## Downsides

- **An account can exist for 14 days on an address its maker can't
  read.** Today it can exist for ever, refused at every sign-in. In the
  limited day it can keep only its own settings. The real owner who then
  tries to sign up is told by Auth0 the address is taken until day 14;
  the confirmation mail tells them what happened.
- **If the real owner presses the link in a mail they didn't ask for,**
  the stranger's account becomes confirmed with their address. The mail's
  wording (item 10) is the guard today. The sign-up code (item 13) closes
  it, because the code is typed where the account is being made.
- **Whether an unconfirmed account can add a passkey isn't known.** If it
  can, a stranger's passkey would outlive a password reset by the real
  owner. The check is in the
  [to-do](../../issues/first-sign-in-check-what-auth0-reveals.md); day 14
  removal bounds it.
- **One more permission on a strong key.** `read:users` lets the
  account service read every account's profile. The key stays in the one
  Worker with no public address, the job asks for three fields and no
  email, and its logs hold counts only.
- **The first run meets every old unconfirmed account at once.** Each
  gets its reminder first and is removed no sooner than 7 days later, so
  nobody is removed without a mail. The job runs in a counting-only mode
  on the live tenant, and removes one test account, before removal is
  switched on.
- **Every product must fail closed.** Once the Action stops refusing, a
  management API receives tokens with no email. Each must refuse what
  item 5 lists, checked product by product before the Action changes
  ([to-do](../../issues/first-sign-in-4-products-hold-back.md)).
- **One more state to explain.** "Limited" is a third thing between
  signed out and signed in. One line and one button is all a person sees
  of it.

## Sources

Read on 2026-12-24. Auth0's own sites can't be opened from an agent
session, so these were read through search results; each point the
design leans on is checked on the live tenant by a to-do.

- Auth0 Community, [Blocked user redirected to a page with "Something went wrong..."](https://community.auth0.com/t/blocked-user-redirected-to-a-page-with-something-went-wrong/191659)
  and [How to display a specific message for blocked users](https://community.auth0.com/t/how-to-display-a-specific-message-for-bloked-users/10073):
  a blocked user comes back as `error=unauthorized`,
  `error_description=user is blocked`, and the app shows the message.
- Auth0 docs, [Post-login trigger](https://auth0.com/docs/customize/actions/explore-triggers/post-login):
  `api.access.deny` returns `access_denied` to the app.
- Auth0 Support, [Verify email address before signup completes](https://support.auth0.com/center/s/article/Verify-email-address-before-signup-completes)
  and Auth0 docs, [Activate and configure attributes for Flexible Identifiers](https://auth0.com/docs/authenticate/database-connections/activate-and-configure-attributes-for-flexible-identifiers):
  the code or link at sign-up, and that switching Flexible Identifiers on
  can be undone through the Management API.
- Auth0 docs, [Resend verification emails](https://auth0.com/docs/manage-users/user-accounts/resend-verification-emails):
  `POST /api/v2/jobs/verification-email`, scope `update:users`.
- Auth0, [pricing](https://auth0.com/pricing) and Community,
  [Change in free plan quotas?](https://community.auth0.com/t/change-in-free-plan-quotas/206441):
  Free allows 25,000 monthly active users and 5 Actions and Forms.

## Follow-up

The to-dos are the `first-sign-in-*` files, in order; the epic's note is
in [`auth_sdk/issues/README.md`](../../issues/README.md#a-better-first-sign-in).

1. [Say what happened](../../issues/first-sign-in-1-say-what-happened.md):
   the words, the card and Blue Eel. Goes first, alone.
2. [Check what Auth0 reveals](../../issues/first-sign-in-check-what-auth0-reveals.md).
3. [The standing in the token check](../../issues/first-sign-in-2-email-standing.md).
4. [Send it again, the reminder and day 14 removal](../../issues/first-sign-in-3-resend-and-remove.md)
   in the account service.
5. [Every product holds back](../../issues/first-sign-in-4-products-hold-back.md),
   with [Blue Eel's pages](../../../sparkhill/issues/blue-eel-first-sign-in-limited.md).
6. [The Action stops refusing](../../../infra/issues/first-sign-in-5-action-lets-unconfirmed-in.md),
   last, with the mail's new words.
7. [Trial the sign-up code](../../../infra/issues/first-sign-in-code-at-sign-up-trial.md),
   any time.
