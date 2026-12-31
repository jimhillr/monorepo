# 0057. Everyone is on the newest agreement: products keep the version each person agreed to and ask again when it changes

- Status: Proposed (Jim decides by approving the PR that adds this record)
- Date: 2026-12-24
- Deciders: Jim
- Asked by: Jim, 2026-12-24: "we should track what version of any
  documentation a user agrees to and store that in product databases, so
  we always have a path to upgrade them to the newest disclosures. We
  don't want to support a long history of differing disclosures."
- Builds on: [user trust comes first](../user-trust.md),
  [privacy promises](../privacy-promises.md),
  [0021](0021-tenant-scoped-product-data.md) (one database per product),
  [0055](0055-each-product-stands-on-its-own.md) (each product stands on
  its own),
  [sparkhill 0006](../../../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md)
  item 6 (one versioned notice)

## Context

Blue Eel is the only product where people agree to something as an account.
What it did before this decision:

| Document | Who agrees | Version kept | Asked again when it changed |
| --- | --- | --- | --- |
| School notice | A teacher, for each school | Yes | Yes, before another learner is added |
| Learner notice | Guardians and teachers | Yes, but never read back | No, though the notice and the privacy page said guardians would be |
| Expert agreement | Domain experts | No, only the day | No. A fifth term (agents may read experts' words, without names) was added on 2026-12-24, and experts who had accepted four were never asked about it |
| Consent form | A guardian, for each share | Yes | Not at a renewal |

Visitors' choices about cookies and analytics are in the browser, not a
database. They already ask again when what they cover changes
(`design_system`'s consent banner), so they need nothing new.

Two ways of handling a change were possible. Keep every version live, and
serve each person under the one they agreed to: code, support and privacy
answers then depend on when someone joined, and that history only grows.
Or keep one version live and move everyone to it. Jim chose the second.

## Decision

1. Every document a person agrees to follows the
   [AGR rules](../agreements.md): one committed file, one live version, the
   version and time kept by user ID in the product's own database.
2. A person on an older version is asked again at their next visit, with
   what changed in one sentence. Until they agree, the server refuses
   anything new for them. Their rights over what is kept never wait.
3. No code supports an older version. Older words are in git's history.
4. People who never come back stay as they are, with nothing new kept or
   shared. Accounts unused for 24 months are deleted (PRIV-306), so an old
   version can't outlive that. Blue Eel stopped doing so on 2026-12-27
   (Jim), so there an old version stays until the person comes back or
   deletes their account.
5. A share or signed form runs to its end (90 days for an expert, at most a
   year) under the version it was agreed under, and renews only under the
   newest.
6. No agreement service and no shared table: each product keeps its own.
   The pattern is about 100 lines in Blue Eel, so it becomes a library when
   a second product needs it.

### In Blue Eel, in the PR that adds this record

- The expert agreement moves to a versioned file. Everyone who accepted it
  before has no version, so every expert is asked again at their next
  visit, and until then an agent can't read their notes or answers.
- Guardians and teachers on an older learner notice are asked on My
  learners or My students. Until they agree they can't add or invite, start a
  session or share.
- A renewal needs a signed form with today's words.

## Alternatives

- **Email everyone when something changes, and count silence as yes.** Less
  friction, but nobody can show they agreed, and it is the wrong default
  for children's data.
- **Block the whole app until they agree.** Simpler, but it would hold
  someone's own data and the delete button behind a new agreement.
- **Keep every version's words in the database.** Git already has them, and
  a table of old versions invites code that serves them.

## Cost at scale

| Scale | People who agree | Money a month | Rows written when a version changes |
| --- | --- | --- | --- |
| Now | Under 100 | $0 | Under 200 |
| 5x | 500 | $0 | 1,000 |
| 100x | 10,000 | $0 | 20,000, spread over people's next visits, against 50 million a month in Workers Paid |

Each person's check is one more column in a row already read, or one more
indexed read on an action that writes. The cost is attention: every change
interrupts everyone who agreed, once, so batch small changes.

## Downsides

- A child can't start a new practice session until their guardian taps
  agree. The guardian is there to start it, so this is one tap; a session
  already running isn't cut off, and practicing with no account never asks.
- A share can run up to a year under an older version (item 5). Ending
  shares early would take away something a guardian chose.
- Two documents changing at once ask twice, on two pages, of someone who is
  both an expert and a guardian.
- Asking often teaches people to tap without reading. `changed` is one
  sentence to help, and AGR-103 keeps typo fixes from asking.
