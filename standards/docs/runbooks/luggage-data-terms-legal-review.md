# Have a lawyer write and review luggage's data terms

- **Kind:** one-time, then on demand (when the terms change or luggage is
  offered in a new country)
- **Status:** not open. Jim chose on 2026-12-08 that luggage shares only
  with our own products, with no lawyer and no outside recipients
  ([plan, question 2](../../../luggage/docs/plans/2026-12-architecture.md#questions-for-jim)).
  Kept for the day he decides to let an outside company receive data:
  that decision opens a human task that links here.
- **Time:** about 2 hours of Jim's time across a few weeks: a briefing
  call, reading a draft, a sign-off
- **Cost:** not $0. A few thousand dollars upward as an estimate from
  general knowledge, to be replaced by real quotes. No free tier applies,
  so it needs Jim's own decision before any engagement
  ([cost/AGENTS.md](../../../cost/AGENTS.md)); it is booked in the
  financial ledger as paid by Jim only once actually spent.

## What it's for

Luggage lets a person hand a company chosen fields of their data for a
limited time. Technology can't stop the company keeping a copy once it
has opened the data, so the handover carries terms the company signs
first ([luggage decision 0002](../../../luggage/docs/decisions/0002-sharing-by-sealed-bags.md)).
Those terms are only worth something if a lawyer wrote them. Without
this, luggage can share only between a person and our own products,
under those products' own privacy notices, and no outside company can be
a recipient.

## Why a person

It is legal advice and a paid engagement. An agent can't give the first,
and only Jim can choose a lawyer, agree a fee and accept the result on
behalf of the people who will rely on it.

## Before you start

- Jim has decided to open luggage to recipients outside our own products
  (it is closed to them since 2026-12-08), and phase 4 (bags) is built,
  so there is a working flow to show.
- Have to hand: [section 7 of the architecture plan](../../../luggage/docs/plans/2026-12-architecture.md#7-terms-and-receipts)
  (the brief), the
  ["can and can't" table](../../../luggage/docs/plans/2026-12-architecture.md#what-technology-can-and-cant-enforce),
  and the [threat model](../../../luggage/docs/threat.md), model 4.
- Decide which countries matter first (where the first users and the
  first recipients are).

## Steps

1. Ask an agent thread for a two-page brief for the lawyer, built from
   the documents above, and for two or three candidate firms or solo
   practitioners with privacy and technology contract experience in the
   chosen countries.
2. Get quotes from at least two. Tell the thread the figures so it can
   put the choice to you with each option's cost.
3. Engage one. Ask for:
   - the standard terms a recipient signs: purpose limits; no copying
     beyond the purpose; no passing on, sale or model training; deletion
     of everything, backups included, by the end date or on notice;
     a signed confirmation of deletion; breach notice; the person's right
     to end the grant; governing law; what a breach costs;
   - an opinion on the questions the plan leaves open: whether terms
     proposed by a person's software and signed by a company's software
     bind as a contract; the recipient's role (controller or processor)
     under the GDPR and similar laws; whether a fixed breach amount
     holds up; what the person's consent screen may and may not claim;
   - a plain-language summary of the terms that the lawyer agrees matches
     the legal text;
   - a short list of standard purposes (provide a service, verify
     something once, research), each with its own terms if they differ.
4. Give the final texts to an agent thread. It commits them under
   `luggage/docs/terms/`, with their hashes, and builds phase 5 from
   them.
5. Read the consent screen wording the thread produces against the
   lawyer's opinion, and approve its PR.

## Where secrets go

None. The engagement letter and invoices stay with Jim; only the final
public terms go in the repo.

## Verify

- `luggage/docs/terms/` holds the legal text, the summary and the
  purposes, each naming the lawyer's review date.
- The luggage evals for LUGG-204 pass against the real text.
- Tell the luggage thread "done" so it deletes the human issue.

## Undo or rotate

Terms are versioned and named by hash, so a bag always points at the
exact text it was made under. To change them, repeat steps 3 to 5 for a
new version; existing grants keep the version they were signed under
until they end.
