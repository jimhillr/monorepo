# pay requirements

What the payment libraries promise the people who pay, the people who use a
site whose data they guard, and Jim, who keeps the books. The format and the
rules are in [standards/docs/evals.md](../../standards/docs/evals.md); the
evals that check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-12-29 from the [README](../README.md), the
[user guide](user/README.md), the [risk model](threat.toml) and cost
decisions [0001](../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md),
[0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)
and [0006](../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md).
A "site pass" is what a product's page gets after a check that a person is
there, and sends with each request for data. The musts that have no check in
production yet are in [a to-do](../issues/requirements-production-proof.md).

## PAY-001: Data meant for a site is never open to anyone else

- Priority: must
- Why: Bear Down's live scores come from a vendor whose terms allow no open
  feed, and an open one would let a script spend what fans need.
- Accept: a request with no site pass is refused with a 403 that says the
  data is for the product's own site, and gets none of the data.

## PAY-002: A site pass can't be passed on, changed or kept

- Priority: must
- Why: A pass that worked anywhere would open the data to everyone after one
  visit.
- Accept: a pass works only at the address (or home network) it was given
  to, only for the API it was made for, and for 12 hours at most; one that
  was changed, made up or signed with a key we no longer use is refused.

## PAY-003: A key is never shown

- Priority: must
- Why: Whoever holds a payment key can act as us at the vendor, and whoever
  holds a pass key can make passes.
- Accept: no error, log line or printout of the libraries' own types
  contains a vendor key or a pass key.

## PAY-004: Money is exact to the cent

- Priority: must
- Why: A person must be charged what they chose, and the books must balance.
- Accept: every amount is a whole number of cents, never a decimal that can
  drift; the vendor is asked for exactly the amount chosen; the amount, fee
  and net it reports are kept as reported; a currency we don't take is an
  error, never converted.

## PAY-005: Every payment keeps the app and the link it came from

- Priority: must
- Why: Sponsors pick an app, and the books have to say which one and what
  brought them.
- Accept: the app and the placement chosen at checkout come back with the
  settled payment, for one gift and for every month of a sponsorship; a link
  we don't recognize is recorded as `other`, never dropped.

## PAY-006: A visitor's address is never kept

- Priority: must
- Why: Counting visitors to keep the service fair must not become a record
  of who visited.
- Accept: pay counts addresses only in memory, as a hash with a random salt
  that is thrown away each UTC day; a pass holds only a keyed hash of the
  address; the check that a person is there isn't sent the address; no
  printout shows one.

## PAY-007: One visitor can't use up everyone's share

- Priority: should
- Why: A script with a few passes could spend the day's allowance and leave
  fans with nothing.
- Accept: each address (or home network) has its own limit of reads a minute
  and a day, and of passes and connections an hour; past one it is told to
  slow down or wait, and others aren't affected.

## PAY-008: A checkout we shouldn't take never starts

- Priority: should
- Why: A slip of the finger shouldn't cost thousands, and a tiny gift can
  cost more in fees than it brings.
- Accept: an amount under $5 or over $1,000, or a return address that isn't
  secure, is refused before the vendor is asked; the person's card is only
  ever typed on the vendor's own page.

## PAY-009: A refund or dispute is tied to its payment

- Priority: should
- Why: Otherwise the books show money leaving with no app to take it from.
- Accept: every refund and dispute names the payment it reverses, so it is
  booked to the same app.

## PAY-010: We can change payment vendor without changing the apps

- Priority: could
- Why: A vendor can close an account or raise its price, and people should
  still be able to pay.
- Accept: a second vendor takes a test payment and reports it settled in the
  same form as the first, with no change to any app's pages.
