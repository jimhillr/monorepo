# 0005. Every privacy request has a button in its product; mail gets one answer; a person sees only what automation can't finish

- Status: Proposed
- Decided by: Jim (on approving the pull request that adds this record)
- Date: 2026-12-24
- Asked by: Jim, 2026-12-24: "What all types of inquiries do we need to
  handle by law/rule? Can we just always ensure there is a way to handle
  those in the app and if someone does happen to email privacy then we
  just respond with a cookie cutter response pointing them to the
  workflow in the app to self service?" Then: "I want to not just
  consider COPPA but also USA law, california law and EU law." And, on
  what reaches pane: "I am only one person so I want as much automation
  as possible to help users resolve their issue. It should only hit pane
  once the automation has reached it's limit. Pane should also include a
  dashboard light for if any privacy issues are currently present and we
  should have some e2e test that properly tests the entire workflow
  every 90 days." And, the same day: "a privacy concern should be related
  to a specific product unless a user wants it all deleted from every
  product ... the privacy emails ending up in pane is likely not right,
  they should end up in the blue-eel admin interface."
- Builds on: [standards decision 0055](../../../standards/docs/decisions/0055-each-product-stands-on-its-own.md)
  (each product stands on its own: its own privacy address, inbox and
  Admin area; pane shows only counts), [decision 0004](0004-self-serve-data-deletion.md) (every
  promise is a feature; delete is one button),
  [design_system decision 0005](../../../design_system/docs/decisions/0005-privacy-inbox.md)
  (the `privacy@` inbox Worker),
  [design_system decision 0001](../../../design_system/docs/decisions/0001-privacy-and-consent.md)
  and its [policy](../../../design_system/docs/privacy/policy.md),
  [sparkhill decision 0006](../../../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md)
  (guardians' rights in Blue Eel),
  [auth_sdk decision 0008](../../../auth_sdk/docs/decisions/0008-delete-my-account.md)
  (the account service), auth_sdk decision 0009 (what an unconfirmed
  email may do, proposed in
  [PR 2101](https://github.com/jimhillr/monorepo/pull/2101)) and
  [operate decision 0003](../../../operate/docs/decisions/0003-job-engine.md)
  (the job engine).
- Changes: design_system decision 0005 item 4 (what the answer says),
  what a product's Admin inbox lists, and the 30-day due date, which
  becomes 28. Standards decision 0055 already moved the inbox out of
  pane and into each product; this record says how each inbox behaves.
- The law behind it: [requests-law.md](../../../design_system/docs/privacy/requests-law.md).
  **Not legal advice.** Nobody who wrote this is a lawyer, and the
  session that wrote it could not open official texts, so that page
  marks how far each row can be trusted. A lawyer's review is
  [a human task](../../../issues/human/review-privacy-request-handling-with-a-lawyer.md),
  pending and not blocking, as Jim chose for Blue Eel's consent review.

## Context

Decision 0004 made deleting an account one button. Jim's question is
the general one: can every kind of request be a button, so that mail to
a privacy address gets one standard answer and he reads almost none of
it? Standards decision 0055 then made privacy each product's own: its
own address, its own inbox inside its own Worker and database, answered
in its own Admin area. Everything below happens once per product, from
one shared library.

The answer from the law page, in one paragraph: **yes for doing the
work, no for closing the door.** Every law we found lets the app carry
out a request, and the EU's text encourages it. But in the EU and UK a
request counts however it arrives, and three groups can never use a
button: people who can't get into the account, people who have no
account, and people asking on behalf of someone else. Complaints,
regulators and legal demands are not requests at all. So the design is a
ladder: the app first, an automatic answer second, a second automatic
nudge third, and a person last, only where the ladder runs out.

## The kinds of inquiry

Thirteen kinds, from the law page. "Door" is where each one is meant to
be handled.

| # | Kind | Door |
| --- | --- | --- |
| 1 | See what you hold about me | App |
| 2 | Give me a copy | App |
| 3 | Correct it | App |
| 4 | Delete it | App |
| 5 | Stop or pause a use; take back consent | App |
| 6 | Don't sell or share it, no targeted ads | Nothing to do: we never do. The policy says so, and privacy signals are honored |
| 7 | I'm the child's parent or guardian | App, if they hold the account. Otherwise a person |
| 8 | I act for someone (agent, lawyer, estate) | Person |
| 9 | We are the school | App, in the school's account |
| 10 | You refused; look again | Person |
| 11 | A complaint | Person |
| 12 | A regulator or a legal demand | Person, at once |
| 13 | A child is in danger | Person, at once |

## Decision

### 1. Every right is a button, listed in one table per app

Each app's `docs/privacy.toml` gets a `[rights]` table with one entry
for each of kinds 1 to 5: the route or component that does it, or
`nothing_held = "why"` when the app keeps nothing that right could act
on. `chores privacy check` fails an app with sign-in or server-side
personal data that leaves one out (this widens PRIV-102, which names
only delete and export). The privacy page prints the table as "How to do
it yourself", so the page, the automatic answer and the check read one
source.

What each product does today, read from the repo's docs on 2026-12-24
and not re-tested:

| Product | Holds on our side | See | Copy | Correct | Delete | Stop |
| --- | --- | --- | --- | --- | --- | --- |
| Blue Eel, guardians | Learners, practice, grants, history | Data page | Export | Edit | Learner, Blue Eel data, or the account with 90 days to undo | Pause, lower consent |
| Blue Eel, educators and experts | Programs, school places, notes, tracings | In their pages | **Gap** ([to-do](../../../sparkhill/issues/blue-eel-export-for-every-adult.md)) | Edit | Account delete | Leave a grant |
| Blue Eel, school accounts (behind a flag) | Class learners, counts | Class pages | **Gap** | Edit | Ends with the class; **no "delete this pupil now" for the school that we found** | End the link |
| Cookbook, Cued | Sign-in only; nothing kept for the account yet | Nothing to show | Nothing | Nothing | **Gap: no delete button**, so a person who only used Cookbook can't remove their sign-in. Closed by [delete-this-product-first](../../../auth_sdk/issues/delete-this-product-first.md): the sign-in goes when no product holds anything | Privacy choices |
| Bear Down | No accounts. Feedback with no ID, about 90 days | Can't be tied to a person | Same | Same | Ages out; **device button is a to-do** ([delete-this-device-data](../../../design_system/issues/delete-this-device-data.md)) | Privacy choices |
| Feedback and support | Signed-in feedback, support requests | In the app | **Gap** | **Gap** | **Gap** ([to-do](../../../feedback/issues/delete-with-the-account.md)) | Not applicable |
| Sponsor | Payments at Stripe, entries in the financial ledger | **Not checked** | **Not checked** | **Not checked** | Payment records are kept as the law requires (PRIV-304) | Not applicable |
| The jimhillr account (Auth0) | Email, sign-in times | **Gap: no page shows it** | **Gap** | **Gap: no way to change the email that we found** | When the last product is deleted, or by **Delete everything in every jimhillr app** (standards 0055 item 4) | Not applicable |
| Each product's privacy inbox | The mail itself, two years | The sender has their own copy | Same | Not applicable | **Gap: only by a person** | Not applicable |

The gaps become to-dos (below). A product shows, copies and corrects
what that product holds, under its own name. The shared account itself
(its email and sign-in times) is seen, copied and corrected in one
place, which belongs to the `account` project (standards 0055 item
10), never to `auth_sdk`. No request and no table refers to a person by
email: a request made in the app holds the user ID, and a request that
came by mail holds the sender's address only as part of that message.

### 2. One answer to everyone, and it is also the identity check

Mail to a product's privacy address (`privacy@blue-eel.jimhillr.com`,
or the form the
[mail spike](../../../infra/issues/product-mail-address-spike.md)
proves) still gets one automatic answer, in the product's name. Its
text changes:

- **It lists every right with where its button is**, from that product's
  `[rights]` table, in place of today's three bullets. For seeing and copying it
  stops saying "we will answer" and names the button.
- **It says why we point to the app:** "An email can't show us that an
  account is yours. Signing in does." That makes the answer the identity
  step the law lets us ask for, not a brush-off.
- **It says how to reach a person, in one line:** "If you can't sign in,
  have no account, are writing about a child or for someone else, or
  would simply rather we did it: reply to this message and a person will
  help by" the date.
- **It links to the product's help page**, `/privacy/help` on the
  product's own host, rendered from the same library: the same
  list, the paths in section 4 for people who can't use the app, and
  how to complain, including to a regulator. A web page is easier to
  keep right than mail text, and California's SB 923 expects a web
  route from 2027.
- **The date is 28 days out, not 30.** A calendar month can be 28 days.

### 3. A person sees a request only when automation has run out

Every message is still kept, with its clock running from the day it
came. What changes is which ones the product's Admin inbox lists, and
so which ones pane counts. Each message lands in one
of four lanes, by rules that are code and a word list in the repo, never
a model's judgment:

| Lane | Rule | Shown in the Admin inbox? |
| --- | --- | --- |
| **Answered** | The automatic answer went out, and none of the rules below match | No. Counted only |
| **Needs a person** | The sender wrote again: a reply to our answer (its `In-Reply-To` or `References` names our answer), or any further message from that sender while the first is open | Yes |
| **Needs a person** | The answer could not be sent to something that looks like a person: sender failed SPF or DMARC, the daily cap was reached, or the send failed. Otherwise a real request would get silence | Yes, marked "couldn't answer" |
| **Needs a person, urgent** | The message matches the word list (court, subpoena, warrant, attorney, solicitor, regulator, authority, complaint, police, and the like, in [`words.toml`](../../../design_system/privacy_inbox/README.md)) or comes from a government or regulator domain | Yes, at the top |
| **Not a person** | Bounces, bulk mail, automatic messages, delivery reports, program addresses | No. Erased after 30 days |

Then, for the Answered lane:

- **Day 14, one automatic nudge:** "Did that sort it out? If not, reply
  and a person will help. If we don't hear from you we'll close this on"
  day 28. It obeys every limit the first answer does.
- **Day 28, closed as "no reply"**, kept two years like an answered
  request. A later reply reopens it into Needs a person.

The word list errs toward showing Jim too much. A missed word costs
nothing lasting, because the person's reply always reaches him.

**Does the law allow this?** California's rules do in terms (the law
page, "Can the app be the only way?"), and they don't bind us. COPPA
names no channel. Under GDPR and UK GDPR it holds if the answer is a
fair identity step and a person is one reply away, which is what section
2 makes it. This is the row a lawyer should confirm (question 1 on the
law page). Until then it is the same call Jim made for Blue Eel's
consent: ship it, keep the review open.

### 4. People who can't use the app

Automation goes first here too. The help page gives each of these its
own short path, so most never write a second mail.

| Who | What automation does | Where it runs out |
| --- | --- | --- |
| Locked out, still has the email | The help page points to Auth0's reset on the sign-in page. Then every button works | Reset mail never arrives: a person |
| Locked out, lost the email address too | Nothing can prove the account is theirs, so nothing is shown or deleted on request. The page says so, and that an unused account is deleted at 24 months (PRIV-306) | A person, if they can show control some other way. Expect to refuse |
| "Someone made an account with my address" | auth_sdk decision 0009: an unconfirmed account can't act for or be found by that address, and is removed after 7 days. The page says so | None |
| No account; data only in their browser | **Delete this site's data on this device**, or the browser's own settings | None |
| No account; sent anonymous feedback | We can't tell whose it is (GDPR article 11), and it ages out in about 90 days. The page says so | None |
| No account; wrote to the privacy address or support and wants that mail gone | Their reply lands in Needs a person | A person closes it with **Erase**. Worth automating only if it becomes common |
| Named in someone else's data (a second parent, a person in a note) | None | A person |
| A parent whose child is in a school's class | A guardian can already claim a class learner with a code from the teacher, and then holds every right. Otherwise the school answers, because the record is the school's and we act on its word | The school won't act: a person, and a lawyer's question |
| A parent whose child is in another adult's account | The account's guardian can invite them as a second guardian, which gives them everything | They can't or won't ask that adult: the parent form, below |
| A child asking for themselves | The page sends them to their guardian | A person, rarely |
| An agent, lawyer or estate | None | A person: written authority, and the person confirms by signing in where they can |
| Someone writing to one product about another | The answer comes from the product they wrote to. One operator is one controller in law, so the request counts | A person answers where it arrived and acts in the other product's Admin area (standards 0055 item 4.5) |
| Anyone who won't use the app | Their reply lands in Needs a person | A person does it for them after the identity check in the last row of this table |
| Identity for anything a person does by hand | A reply from the account's verified address that passes DMARC shows control of that mailbox | It never shows more than that. It is enough to delete or export an account whose email it is. It is not enough for a child's data in someone else's account |

**The parent form.** For a parent outside the account, a person (Jim)
checks them with a signed form, the method Blue Eel's level 2 consent
already uses: the child's nickname, the account holder's name or email,
and a signed statement that they are the parent or legal guardian. Until
it is checked, the answer never says whether such a child exists. COPPA
asks for a check before a parent may *review* a child's data; deleting
or stopping needs less, but a false claim could erase a family's
learner, so we hold deletion to the same form. Whether the account's
holder is told is a lawyer's question, because the two adults may be in
dispute.

**How this fits the first sign-in design.** auth_sdk decision 0009 lets an
account with an unconfirmed email use **Delete my account** and keep
what is only its own. This record adds: such an account may also see and
copy what it made itself, since nobody else's data can be in it, and a
request that depends on an address (a mail from it, an invitation to it)
counts only for a confirmed one. The rule in both records is the same:
until an address is proven, treat it as possibly someone else's.

### 5. Complaints, regulators and legal demands

- They go to the urgent lane by the word list and sender domain, and
  the automatic answer still goes out, so a complaint is acknowledged
  well inside the UK's 30 days.
- A **runbook** says what Jim does with each: answer a complaint and
  say where else the person can take it; for a regulator, read the
  deadline in the letter and get a lawyer; for a legal demand, disclose
  nothing on an email's word, keep what it names, check it is real, get
  a lawyer; for a child in danger, act the same day.
- **Every refusal says why, how to ask for another look (reply), and
  where to complain.** That covers the appeal most US states require
  and what GDPR article 12(4) requires.
- Legal papers usually come by post to a registered address. We have
  none while there is no company. That is on the lawyer's list.

### 6. Pane shows a count and a color, per product

Requests are answered in the product's Admin inbox, never in pane
(standards 0055 item 8). Pane's **Products** strip shows each product's
row from the product's `attention()` call, which carries counts and
dates only. This record adds three fields to its `privacy` part, still
with no name, address or text:

```json
{ "privacy": { "open": 2, "urgent": 0, "oldest_due": "2027-01-05",
               "test_passed": "2026-12-20" } }
```

`open` counts only requests that need a person. The product's row is
the privacy light Jim asked for:

| Row | When |
| --- | --- |
| Not shown | Nothing needs a person, and the product's workflow test passed in the last 90 days |
| Yellow | Something needs a person and none is within 7 days of its date; or the test last passed 60 to 90 days ago |
| Red | Something urgent is open; or a request is within 7 days of its date or past it; or the test has not passed in 90 days; or the product didn't answer |

Mail to `privacy@jimhillr.com`, which standards 0055 keeps for the
shared account and the jimhillr site, follows the same lanes and shows
as one more row, wherever Jim's answer to that decision's question 3
puts it.

The law page gets a `review` row in
[`standards/repo-health.toml`](../../../standards/repo-health.toml), as
the Google search audit has: yellow at 150 days since someone re-read
it, red at 180.

### 7. A test of the whole workflow, per product, on the job engine

A job, `privacy-workflow`, on our own job engine, never a forge's
schedule and never an agent. It runs once for each product that has a
privacy inbox, reading the product's address and host from its
`docs/product.toml`. It uses a throwaway account and mailbox address,
marks everything it makes as a test so none of it shows in the Admin
inbox or counts toward pane, and removes it all afterwards. Blue Eel is
first.

1. Send a request to the product's privacy address through real mail.
   Check the answer comes back in the product's name with a reference,
   a date 28 days out and a line for every right in its `[rights]`
   table.
2. Follow the answer in a real browser as a new account in the product:
   see the data, take the copy and check it holds what was just made,
   correct a field, delete the product account, choose **Erase now
   instead**. Check its rows are gone, the deletion record is there, and
   the sign-in went too because no other product held anything.
3. Reply to the answer. Check the request moves to Needs a person, the
   Admin inbox lists it and `attention()` counts it.
4. Send one message with a word from the list. Check it lands in the
   urgent lane.
5. Move the clock on a test request. Check the day 14 nudge and the day
   28 close.
6. Erase every test row and the throwaway account, check none remain,
   and record the pass in the product, where `attention()` reads it.

It runs **every 30 days**, with the row going red at 90 days without a
pass. Jim asked for every 90 days; running it monthly costs nothing and
gives a failed run two more tries before the row turns red. Question 3
asks him to confirm.

## Rules

In [privacy-promises.md](../../../standards/docs/privacy-promises.md)
as PRIV-502 to PRIV-508, each open until its to-do lands.

## To-dos

Jim's yes on 2026-12-24 covers the lanes, the count in pane and the
test. All three build on the inbox becoming a library
([privacy-inbox-as-a-library](../../../design_system/issues/privacy-inbox-as-a-library.md),
from standards 0055), so the lanes land with that move and not twice. In
order:

1. [Only stuck requests reach the Admin inbox](../../../design_system/issues/privacy-inbox-lanes.md)
2. [The answer names every button](../../../design_system/issues/privacy-answer-names-every-button.md)
3. [Pane's row turns red for privacy](../../../pane/issues/products-strip-privacy-red.md)
4. [The whole-workflow test, per product](../../../operate/issues/jobs-privacy-workflow.md)
5. [`[rights]` in every app's privacy.toml, and the check](../../../chores/issues/privacy-rights-table-check.md)
6. [A help page in each product](../../../design_system/issues/privacy-help-page.md)
7. [See and copy the shared account](../../../account/issues/see-and-copy-the-account.md); correcting its email is [already a to-do](../../../account/issues/change-email-2-account-service.md)
8. [Feedback: see and copy your own](../../../feedback/issues/see-and-copy-your-own.md)
9. Blue Eel: a parent outside the account: done, with [the parent form](../../../sparkhill/docs/privacy/parent-form.txt) and [its runbook](../../../standards/docs/runbooks/blue-eel-parent-outside-the-account.md)
10. [Blue Eel: a school deletes a pupil now, and parents are sent to the school](../../../sparkhill/issues/blue-eel-school-record-requests.md)
11. [Sponsor: what a sponsor can see and remove](../../../sponsor/issues/sponsor-data-rights.md)
12. [Runbook for complaints, regulators and legal demands](../../issues/privacy-legal-demands-runbook.md)
13. [Re-read the law page against the official texts](../../issues/privacy-law-recheck.md)

Deleting a sign-in where a product keeps nothing else is already
[delete-this-product-first](../../../auth_sdk/issues/delete-this-product-first.md).

## Cost at scale

Scale is projects. Request volume is a guess: a handful a month now.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | about 35 (5 with sign-in or server-side personal data) | $0. The nudge and close are two more statements in the inbox's daily sweep; the test is one job-engine run a month for each product; the help page is static | None near. The inbox's own cap of 50 answers a day now also covers nudges | This PR, then 13 to-dos of half a day to a day each. A lawyer, if Jim engages one, is not $0 and is his decision |
| 5x | about 175 | $0 | Jim's time on Needs a person, now spread over one Admin inbox per product. The lanes exist to keep that near zero | One `[rights]` table per new product |
| 100x | about 3,500 | $0 for the software | Jim's time, then the 50-a-day cap. Past a few stuck requests a week, automate the most common one first (mail-confirmed delete for people who won't sign in) | About 2 sessions for that |

## Downsides

- **A request can end with nobody having read it.** Someone who writes
  once, ignores two automatic mails and never signs in is closed at day
  28. That is the trade Jim asked for. The identity-step wording is what
  makes it fair, and it is the part to put to a lawyer.
- **The word list will miss things** written in other languages or other
  words. The reply path catches them; the urgent lane is a shortcut, not
  the guarantee.
- **Unanswerable mail is mostly spam**, and it shows in the Admin inbox so that a
  real person with broken mail isn't dropped. One tap marks it Spam.
- **The table in section 1 was read, not tested.** The `[rights]` check
  and the workflow test are what make it true.
- **The law page was written without opening an official text.** Its
  marks say so row by row.

## Questions for Jim

1. **Close after two automatic mails and 28 days of silence?** The
   alternative is that every unanswered request shows in the Admin inbox
   on day 21,
   which is safer in the EU and UK and means reading more mail. The
   design uses the close, because Jim asked for automation to its limit.
2. **Hold deletion by a parent outside the account to the signed form?**
   The alternative is to delete on a lighter check, which is faster for a
   real parent and lets a false claim erase a family's learner.
3. **Run the test monthly, red at 90 days?** Or every 90 days exactly, in
   which case one failed run turns the light red until it is fixed.
4. **Engage a lawyer for the seven questions on the law page**, or review
   them himself? Not $0. Pending, not blocking, unless he says otherwise.
