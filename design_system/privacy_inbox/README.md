# design_system/privacy_inbox

The Email Worker behind `privacy@jimhillr.com`, the contact on the
standard privacy page: a Cloudflare Worker, `jhr-sv-p1-22g4tq5b`
([record](../docs/resources/jhr-sv-p1-22g4tq5b.toml)), designed in
[design_system decision 0005](../docs/decisions/0005-privacy-inbox.md).

Jim, 2026-12-23: "I don't really want things going to my personal email
since I would mostly ignore it in that context. I think logging it to a
long term storage and surfacing it in pane as a human task is the way to
go." So nothing is forwarded anywhere and no mailbox exists. Rule PRIV-501
in [privacy-promises.md](../../standards/docs/privacy-promises.md).

## What happens to a message

Email Routing hands every message to `privacy@` to this Worker (the rule
in [`email_routing.rs`](../../infra/src/stacks/email_routing.rs)). The
`email` handler ([`src/glue.rs`](src/glue.rs)):

1. **Refuses it at the door** with a permanent SMTP error the sender sees
   when it is over 1 MB, when the sender already sent 5 today, or when
   100 came today from everyone ([`store::admit`](src/store.rs)).
2. **Keeps it** in its own D1 database (`DB`, [record](../docs/resources/jhr-db-p1-cpmpfs0h.toml),
   [`migrations/`](migrations/0001_requests.sql)): the raw message, the
   envelope sender, the `From` name and address, subject, `Message-ID` and
   up to 20,000 characters of plain text, due 30 days after it came. If
   the write fails the handler fails, so the sender's server retries
   instead of the request being lost.
3. **Answers it at once** with Email Routing's `reply()`, threaded under
   the message and marked `Auto-Submitted: auto-replied`
   ([`src/reply.rs`](src/reply.rs)): what the person can do themselves
   (Delete my account, Privacy choices, clearing site data) and the date a
   person will answer by. No answer goes to a bounce, a program address,
   an automatic message, bulk or list mail, a delivery report, or a sender
   whose SPF or DMARC failed ([`src/mail.rs`](src/mail.rs)); a sender gets
   at most one a day, and everyone at most 50 a day. `reply()` itself
   refuses a message without a passing DMARC result. Why a message got no
   answer is kept beside it.

## Pane

Pane lists every open request as a human task with its received and due
dates, and Jim closes each one as **Answered** (kept two years, then
erased by the daily sweep) or **Spam** (erased now). Pane reaches the
requests only through this Worker's Workers RPC methods,
`open_requests()` and `close_request(id, how)` ([`src/rpc.rs`](src/rpc.rs)),
over a service binding: they are not routes, so nothing on the internet
can read them. The binding is `PRIVACY_INBOX` in
[pane's wrangler.toml](../../pane/cloudflare/wrangler.toml); a first test
mail is still [to do](../../pane/issues/bind-privacy-inbox.md).

Answering is done by hand from Jim's own mail for now: pane shows the
address to answer. That is one email per request, inside the 30 days.

## Routes

Only the status routes answer over HTTP: `GET /livez`, `/readyz` (the
`DB` binding is there), `/startupz`, `/healthz`, `/health`,
`/version.json` and `/infoz`. Everything else is `404`.

## When it runs

- **Each message** to `privacy@`, from Email Routing.
- **Daily at 04:41 UTC** (`[triggers]` in [`wrangler.toml`](wrangler.toml)):
  the sweep erases answered requests whose two years are up.

## Cost

$0 a month: Email Routing, its Email Workers and `reply()` are free on
every plan; requests, D1 rows and one Cron Trigger are far inside Workers
Paid, which the account already has. Numbers at 5x and 100x are in the
decision.
