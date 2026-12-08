# luggage 0002. Sharing by sealed bags, a gatekeeper's half-key, and signed terms

- Status: Proposed (waiting on Jim)
- Date: 2026-12-07
- Asked by: Jim (project thread, 2026-12-07: "share our data for a
  limited time with some companies that have a SaaS ... field level
  decryption where a user provides only what they are permitting for the
  saas which expires. I understand once it is decrypted that it can be
  copied but the payload should include legal bindings that state that
  this is not allowed and any data retained MUST be deleted per the
  payloads requirements.")
- Plan: [2026-12-architecture.md](../plans/2026-12-architecture.md#6-sharing-grants-bags-and-the-gatekeeper)
- Builds on: [0001](0001-sealed-closet-on-dumb-lockers.md),
  [0003](0003-cryptographic-suite.md),
  [user trust](../../../standards/docs/user-trust.md)

Not legal advice.

## Context

The third requirement (LUGG-201 to LUGG-209) is the hard one. A company's
service must get some fields of a person's data, for a time, without the
storage vendors or anyone else gaining anything, and with as much of the
"for a time" enforced as can be. Jim's ask ends "So we can enforce it
fully through technology but we can enforce it as much as possible via
legal policies"; we read the first "can" as "can't", in line with the
sentence before it.

The limit is not ours to design around: whoever can read data can copy
it. The [survey](../prior-art.md) found the same wall in DRM, in usage
control for industrial data spaces, and in the research on proving
deletion. So the decision is how to do everything short of that wall, and
how to be plain about the wall.

## Decision (proposed)

1. **A recipient gets a new sealed object, never a key to the closet.**
   The person's device builds a **bag**: only the granted compartments,
   re-sealed under a fresh key for that one recipient. No key that opens
   anything in a locker ever leaves the person's devices for a recipient.
2. **The bag key is in two halves.** One is sealed to the recipient. A
   **gatekeeper** holds the other and releases it only after the
   recipient signs the terms for that grant, only inside the grant's
   window, and only while the grant has not been ended. The gatekeeper
   can open nothing.
3. **Every bag carries its terms**: the legal text by hash, a
   machine-readable policy (ODRL with the Data Privacy Vocabulary), the
   purpose, the end date and the duty to delete.
4. **Every step leaves a signed receipt** (granted, accepted, released,
   deleted, overdue, ended), in the shape of an ISO/IEC TS 27560 consent
   record, stored in the person's closet.
5. **Recipients prove who they are** with keys published at their own web
   address, shown to the person before they approve.
6. **Per-recipient markers** go in fields that allow them, so a leak can
   be traced to a grant.
7. **Apps that can work on the person's device do, with scoped keys,**
   and receive no bag at all. That is the preferred way to build on
   luggage.
8. **The product says what is technical and what is contractual** on
   every consent screen, and never says a recipient is unable to keep a
   copy.
9. **Ongoing grants are refreshed by the person's own device or their own
   steward.** We host nothing that holds a person's keys.
10. **A person can revoke any grant and demand deletion now** (Jim,
    2026-12-07). Revoking stops key releases at once and sends the
    recipient a signed deletion demand. The terms give it a fixed time to
    delete and confirm, after which the grant shows as overdue
    (LUGG-210).

## Options

Money is ours a month at now, 5x and 100x (about 0, 1,000 and 100,000
people). Effort is Claude Code sessions to a first working version.

| Option | What | Post-quantum today? | Vendor stays dumb? | Expiry that technology enforces | Money now / 5x / 100x | Effort |
| --- | --- | --- | --- | --- | --- | --- |
| A. Give the recipient keys to stored objects | Wrap chosen compartment keys for the recipient, who fetches from the locker | Yes | No: lockers must serve recipients | None after the first read, and those keys open past and future versions until everything is re-sealed | $0 / $0 / $0 | 8 to 10 |
| B. Proxy re-encryption | A proxy re-targets ciphertext to the recipient without the person online | No practical scheme | No: a computing proxy | Until the proxy stops | $0 / compute for proxies / the same, larger | 20 or more, plus new cryptography to review |
| C. Attribute-based encryption | Policies in the ciphertext; an authority issues keys | No | Yes | Weak: revocation is hard | $0 / $0 / $0, plus an authority to run | 20 or more |
| D. A server that decrypts and applies rules | An API in front of plain data, with OAuth-style tokens | Yes | No: it reads everything | Until the token ends, enforced by a server that sees all | $0 / $0 / about $20 to $30 | 10 to 12 |
| **E. Sealed bags with a gatekeeper's half-key and signed terms (recommended)** | This decision | Yes | Yes | No first opening after the end or before signing; nothing new after the end | $0 / $0 / about $20 to $30 for the bellhop | 20 to 30 |
| F. Recipients must run in attested hardware | As E, and the half-key goes only to approved code in an enclave | Partly | Yes | Strongest, while the hardware holds | As E, plus each recipient's own hardware cost | 30 or more, and very few recipients |

E is A's field-level precision without A's permanence, B's goal without
B's missing cryptography, and D's simplicity without a server that
reads. F is kept as an optional level on top of E, not a requirement,
because it would shut out nearly every recipient.

## Consequences

- The **bellhop** becomes luggage's one service: relay and gatekeeper. It
  needs a small runtime database (grant state and half-keys), which gets
  its own decision when phase 4 starts.
- A **recipient library** (trolley for services) is part of the product:
  it signs acceptance, keeps keys in memory only and sends deletion
  receipts.
- **No outside recipients for now** (Jim, 2026-12-08): bags go only to
  our own products, under their privacy notices. Standard terms written
  with a lawyer are the first step if he later opens luggage to outside
  companies ([runbook](../../../standards/docs/runbooks/luggage-data-terms-legal-review.md), not open).
- **Our own products are the first recipients,** so the flow is proven
  before any outside company is asked to adopt it.
- Cube definitions gain per-field notes: compartment, sensitivity, alias,
  answers.

## Downsides

- **The limit stays.** A recipient that chooses to break its signed word
  can keep what it opened. The design shrinks, binds and traces; it
  doesn't prevent.
- **Expiry depends on an honest gatekeeper** for bags not yet opened. A
  gatekeeper that colludes with a recipient can release late, which is no
  worse than the recipient cheating alone.
- **The person's device must be online to make a bag.** Ongoing grants go
  stale while it is off, unless they run a steward.
- **The bellhop learns who shares with whom,** under per-recipient ids,
  while a grant is live.
- **Signed terms from software are untested law.** Whether they bind as
  intended, in which countries, is the lawyer's question.
- **Recipients must integrate,** which is how earlier personal data
  stores stalled.
- **Markers work only for some fields,** and a careful recipient can
  strip them.

## Cost at scale

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 27, none on luggage | $0: nothing deployed | None | 20 to 30 sessions for phases 4 and 5 |
| 5x | 135, about 1,000 people | $0: about 20,000 bellhop requests a day | Workers' 100,000 requests a day, then D1's 100,000 rows written a day | About 1 session a month |
| 100x | 2,700, about 100,000 people | About $20 to $30 on Workers Paid, which needs Jim's cost decision; less if people run their own bellhops | Workers free requests, passed at about 5,000 active people | About 1 session a week |

No lawyer is planned: Jim chose our own products only, at $0
([plan, question 2](../plans/2026-12-architecture.md#questions-for-jim)).

## Questions for Jim

1. Accept E? Recommended: yes ($0 until about 5,000 active people, then
   about $20 to $30 a month at 100x).
2. Accept that we host no steward, so ongoing grants need the person's
   own device or machine online? Recommended: yes ($0). The alternative,
   a hosted steward, would cost compute per person and hold their keys.
3. Should the first outside recipients wait for the lawyer's terms?
   **Answered (Jim, 2026-12-08): our own products only**, no lawyer and
   no outside recipients until he decides otherwise ($0).
