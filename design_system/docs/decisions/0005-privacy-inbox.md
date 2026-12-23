# 0005. privacy@ mail goes to an Email Worker that keeps it, answers at once and shows it in pane, never to a personal inbox

- Status: Proposed (Jim decides by approving the PR that adds this record)
- Date: 2026-12-23
- Deciders: Jim
- Asked by: Jim, 2026-12-23: "I don't really want things going to my
  personal email since I would mostly ignore it in that context. I think
  logging it to a long term storage and surfacing it in pane as a human
  task is the way to go."
- Number: project-local, after [0004](0004-runway-bar-and-graceful-degradation.md).
- Builds on: [decision 0001](0001-privacy-and-consent.md) (open question 3
  named `privacy@jimhillr.com` as the contact), the
  [privacy policy](../privacy/policy.md) ("You'll get an answer at once
  with how to do it yourself, and a person answers the rest within 30
  days"), rule PRIV-501 in
  [privacy-promises.md](../../../standards/docs/privacy-promises.md),
  "Receiving email" in [email.md](../../../standards/docs/email.md), and
  [`email_routing.rs`](../../../infra/src/stacks/email_routing.rs), which
  turned Email Routing on for jimhillr.com with no rule (PR 1948).
- Built in: [`privacy_inbox/`](../../privacy_inbox/README.md).

## Context

The standard privacy page can't show `privacy@` until mail to it works
([standard-privacy-page](../../issues/standard-privacy-page.md)). The
promise has two halves: an answer at once with what a person can do
themselves, and a person's answer within 30 days. Jim will not read a
personal inbox for it, and we keep no mailboxes. Whatever we build holds
personal data (who wrote, about what) and faces the open internet, so
spam, forged senders and floods are the normal case.

## Options

| Option | Cost now | For | Against |
| --- | --- | --- | --- |
| A. Forward to Jim's own mail | $0 | Nothing to build | Jim ruled it out; a request read nowhere breaks the 30-day promise |
| B. A hosted helpdesk (Zendesk, Help Scout, Freshdesk) | $0 to $20+ a user a month | Inbox, assignment, templates | A new vendor holding personal data, another login, not in pane; a second and self-hosted seat on top (reliability decision 0002) |
| **C. Email Routing hands each message to our own Email Worker, which keeps it in its own D1, answers with `reply()` and serves open requests to pane over Workers RPC** | **$0** | Our code and data only, inside Cloudflare which already hosts everything; the task is where Jim already works | We build and keep a small Worker; answering is still by hand from Jim's mail |
| D. As C, but keep messages in R2 | $0 | Bigger messages | Pane needs to list and close requests, which wants rows; two stores for one thing |

## Decision

**C.** Each item is a default Jim can change by PR.

1. **Routing.** One Email Routing rule, `privacy@jimhillr.com`, action
   `worker`, to the Worker `jhr-sv-p1-22g4tq5b`
   ([`email_routing.rs`](../../../infra/src/stacks/email_routing.rs)).
   Nothing else on the zone gets a rule, so every other address still
   bounces, and nothing forwards anywhere.
2. **Refuse at the door, not after.** A message over 1 MB, a sixth message
   from one sender in 24 hours, or a 101st from everyone is refused with
   a permanent SMTP error whose text the sender sees (the answer tells
   people not to send attachments or ID documents anyway). Nothing
   refused is stored.
3. **Keep before answering.** The raw message (at most 1 MB) and its
   parsed sender, `From`, subject, `Message-ID` and text (at most 20,000
   characters) go into the Worker's own D1 database,
   `jhr-db-p1-cpmpfs0h`, before anything else. If that write fails the
   handler fails, so the sender's server tries again later; a request is
   never answered without being kept.
4. **Answer at once, only people.** One plain-text answer through Email
   Routing's `reply()`: what the person can do themselves and the date a
   person answers by (30 days from receipt), threaded under their message
   and marked `Auto-Submitted: auto-replied`. Never to a bounce, a program
   address (`mailer-daemon@`, `no-reply@`, `owner-*`, `*-request`), an
   automatic message, bulk or list mail, a delivery report, or a sender
   whose SPF or DMARC failed (RFC 3834); at most one a day per sender and
   50 a day in all. `reply()` is used rather than the Email Service
   `send_email` binding the to-do suggested, because it answers only the
   sender of the message in hand, needs that message's DMARC to pass and
   is free on every plan, so the inbox can't be made to mail anyone else.
   Replies to the answer come back to `privacy@` and are kept like any
   message, which meets EML-105.
5. **Pane is the task list.** Pane lists every open request as a human
   task with its received and due dates, the address to answer and what
   the automatic answer did, oldest due first, red once late. Jim closes
   each as **Answered** or **Spam**. Pane reads and closes requests only
   through two Workers RPC methods on the inbox, `open_requests()` and
   `close_request(id, how)`, over a service binding: no route serves
   them, so they can't be reached from the internet. Pane's own route
   answers only a signed-in person through Cloudflare Access, never a
   service token, so agents can't read the requests.
6. **How long we keep it.** Open requests are kept until closed. An
   answered request is kept two years after it was answered, to show what
   was asked and that we answered, then the daily sweep erases it. Spam
   is erased when Jim marks it. The privacy page states this period when
   the standard page ships.
7. **Encryption.** Cloudflare's encryption of D1 at rest and TLS in
   transit, nothing of our own (secrets decision 0005): only this Worker
   and its deploy can read the database.
8. **Answering by hand, for now.** Jim answers from his own mail client
   to the address pane shows. Answering from pane (a reply box that sends
   through `send_email` from `privacy@`) is a later step if the volume
   asks for it.

## Threat model

Kept in [threat.toml](../threat.toml) as DS-T4 to DS-T7.

| Threat | Mitigation |
| --- | --- |
| Spam or a flood fills the store and pane | Per-sender and daily limits refused at the door (item 2), 1 MB cap, Spam erases at once; Cloudflare's own spam filtering runs before the Worker |
| A forged sender turns `privacy@` into a mail cannon (backscatter) | No answer on an SPF or DMARC failure; `reply()` needs DMARC to pass; one answer per sender a day, 50 a day in all; never to programs, lists, bulk or automatic mail |
| Header injection through a subject or address | Every value from the message is made one line before it is written into the answer; the answer goes only to a plain single address; tested |
| Personal data in the store is read by someone else | No public route serves it (RPC only); pane's route needs a signed-in person through Access; logs carry IDs and reasons, never addresses or text; D1 encrypted at rest; answered requests erased after two years |
| Someone sends a request pretending to be another person | The answer goes to the sender only and never contains data about anyone; a person checks who is asking before acting on a request |
| Mail loops with another auto-responder | `Auto-Submitted: auto-replied` on our answer, and no answer to `Auto-Submitted` mail |

## Cost at scale

Scale is projects using the standard privacy page. Mail volume is a
guess: at most a few privacy requests a month per product, plus spam.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 5 in preview or live | $0: Email Routing, Email Workers and `reply()` are free; a few hundred requests, D1 rows and one Cron Trigger a month inside Workers Paid, which the account already has | None near: 100 messages a day is the inbox's own cap; D1 storage at 1 MB a message tops out under 3.7 GB only if every cap is hit every day for a month | This PR, then about half a session to bind pane once the Worker exists |
| 5x | 25 | $0 | Same; Jim's 30-day answers become the limit (minutes each) | Same |
| 100x | 500 | $0 for the inbox. The daily cap of 100 may refuse real mail on a bad day: raise it, and add answering from pane | D1's 10 GB per database if the 1 MB cap is often hit (two years of answered mail is kept) | About 2 sessions for answering from pane and a bigger cap |

## Consequences

- `privacy@` works without a mailbox, and every request is a dated task
  where Jim already looks, so the 30-day promise is checkable.
- The standard privacy page can show `privacy@`
  ([standard-privacy-page](../../issues/standard-privacy-page.md)).
- The inbox is a shared-plane service, kept to the minimum: one address,
  no product calls it, and it calls nothing.

## Downsides

- **Answering is still by hand**, from Jim's own mail, so the answer comes
  from his address, not `privacy@`, until answering from pane is built.
- **Deploy order.** Pane can bind the inbox only once the Worker exists
  (Cloudflare refuses a service binding to a missing Worker,
  [deploy-order-service-bindings](../../../standards/issues/deploy-order-service-bindings.md)),
  and the routing rule needs it too. So the Worker lands first, and pane's
  binding is its own small change ([bind-privacy-inbox](../../../pane/issues/bind-privacy-inbox.md)).
- **No virus scanning.** Pane shows text only and never opens the raw
  message, so attachments are never opened by us.
