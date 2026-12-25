# Sending email

How anything we run sends email, so it reaches the inbox and people can
trust it. Today the only mail is sign-in email (verification links and
password resets) that Auth0 sends through Cloudflare Email Service from
`sign-in@jimhillr.com`
([runbook](runbooks/auth0-email-provider.md),
[`email_sending.rs`](../../infra/src/stacks/email_sending.rs)), and
Blue Eel's guardian emails (a share waiting, started, renewed, ended or
ending, a learner deleted, the 21-month warning) that Blue Eel's API
Worker sends through the same service from `blue-eel@jimhillr.com`
([`retention/mail.rs`](../../sparkhill/blue_eel_manage_worker/src/retention/mail.rs)).

Jim, 2026-12-15: "It came from email sign-in@jimhillr.com. I wonder if that
is typical? Normally it's something like no-reply@jimhillr.com. can you
research best practices and make sure we are following them."

## Sources

Checked 2026-12-15:

- Google's [email sender guidelines](https://support.google.com/mail/answer/81126):
  every sender needs SPF or DKIM, valid forward and reverse DNS, TLS, RFC
  5322 messages and a spam rate under 0.3% in Postmaster Tools; past
  5,000 messages a day to Gmail, SPF and DKIM and DMARC, aligned, and
  one-click unsubscribe on marketing mail. Yahoo's rules match.
- Deliverability guidance across vendors (for example
  [AuthSMTP](https://www.authsmtp.com/deliverability/avoid-no-reply-addresses/)
  and [Suped](https://www.suped.com/knowledge/email-deliverability/sender-reputation/are-no-reply-email-addresses-bad-for-customer-experience-and-deliverability)):
  avoid `no-reply@` addresses, show a clear sender name, and give people a
  way to get help.
- Cloudflare's [DMARC Management](https://developers.cloudflare.com/dmarc-management/enable/):
  free aggregate (`rua`) reports for a zone apex.

## Rules

| ID | Rule | Enforcer | State |
| --- | --- | --- | --- |
| EML-101 | Mail shows a sender name people recognize, such as `jimhillr account`. | Review; Infra Mint sets it | Sign-in: set by [`auth0_email.rs`](../../infra/src/mint/auth0_email.rs), falling back to the bare address if Auth0 refuses a name. Blue Eel: `Blue Eel` |
| EML-102 | The From address says what the mail is (`sign-in@`, `billing@`), never `no-reply@` or `do-not-reply@`. | Review | Met: `sign-in@jimhillr.com`, `blue-eel@jimhillr.com`, `privacy@jimhillr.com` (`jimhillr privacy`) |
| EML-103 | Every sending domain passes SPF and DKIM aligned with the From domain, and publishes DMARC at `p=quarantine` or `p=reject`. | Cloudflare makes and locks the records when `email_sending.rs` onboards a domain | Met: `p=reject`; Jim's Gmail test passed SPF, DKIM and DMARC on 2026-12-15 |
| EML-104 | Someone reads DMARC aggregate reports for each sending domain. | Review | Open: [dmarc-reports](../../infra/issues/dmarc-reports.md) |
| EML-105 | A reply has a place to go, or the mail says replies aren't read and where to get help. | Review | Sign-in: Jim chose no mailbox (2026-12-15), so replies bounce. Auth0's Free plan can't edit the email text, so the "replies aren't read" line waits for a paid plan. Blue Eel: every email says replies aren't read and links Blue Eel and its privacy page |
| EML-106 | Sign-in and other transactional mail never shares a sending domain with marketing or bulk mail; bulk mail, if we ever send it, goes from its own subdomain (such as `news.jimhillr.com`) with one-click unsubscribe. | Review | Met: no bulk mail |
| EML-107 | Sending stays within the vendor's free or budgeted volume, and a spam complaint rate over 0.1% is an incident. | Billing check; [incident runbook](../../operate/docs/runbooks/incident-response.md) | Met: sign-in volume is far under Workers Paid's 3,000 a month; Blue Eel's guardian emails stop at 60 a day (at most 1,860 a month) |

## Receiving email

We keep no mailboxes and, but for one short exception below, forward nothing to a personal inbox (Jim,
2026-12-23: "I don't really want things going to my personal email since
I would mostly ignore it in that context."). The `cloudflare` stack turns
on Cloudflare Email Routing for jimhillr.com
([`email_routing.rs`](../../infra/src/stacks/email_routing.rs)), and each
public address gets a rule that hands its mail to an Email Worker. The
Worker stores the message in long-term storage, sends an automatic
reply and shows it in pane as a human task. The first is
`privacy@jimhillr.com`, the contact on the standard privacy page
([design_system decision 0005](../../design_system/docs/decisions/0005-privacy-inbox.md),
[`privacy_inbox`](../../design_system/privacy_inbox/README.md)). Its automatic
answer goes through Email Routing's `reply()`, threaded under the
person's message, from `privacy@` with the name `jimhillr privacy`;
replies to it come back to the same Worker (EML-105).
Anything else sent to the zone bounces (no catch-all).

A product's own address is the plus form, such as
`privacy+blue-eel@jimhillr.com`, with a rule for that exact address
([decision 0055](decisions/0055-each-product-stands-on-its-own.md) item 3,
which has the trial's result). It needs no subaddressing switch. No page
shows one until the product's own inbox answers there
([to-do](../../design_system/issues/privacy-inbox-as-a-library.md)).
Until then it bounces.

One address forwards to Jim for now: `jimhillr-gate@jimhillr.com` (Jim,
2026-12-24), so Jim can click the links that confirm it on each forge
([forge decision 0022](../../forge/docs/decisions/0022-gate-signs-with-one-ssh-key.md)).
The forward is deleted once both have
([issue](../../forge/issues/gate-signing-turn-on.md)).

Every forward goes to the Cloudflare account member's address with the plus
tag `+jimhillr`, never the bare address (Jim, 2026-12-24). `email_routing.rs`
builds it from the account at plan time, and a test fails any other
destination. The address itself is never written in the repo, a plan or a PR.

## Not doing

- **BIMI** (a logo beside the sender in the inbox). The DNS record is free
  and our `p=reject` qualifies, but Gmail and Apple Mail show the logo only
  with a Verified Mark Certificate, which costs about $1,000 a year and
  needs a registered trademark. Revisit when a product is promoted to its
  own domain.
- **A Reply-To header.** It needs a mailbox someone reads (EML-105).
