# 0005. A grown-up shares a learner's practice with an expert by email

- Status: Superseded by [decision 0006](0006-guardian-learner-expert-rights.md)
  item 5 (2026-12-22): sharing is a grant a signed-in guardian approves,
  confirmed by the consent form they sign. The device key, its routes,
  rate limits and tables were removed, and the tables dropped
  (`blue_eel_manage_worker/migrations/0011_blue_eel_no_device_sharing.sql`);
  they held nothing, since `LEARNER_SHARING` was never on. Proposed
  2026-12-13 (Jim's ask in the project thread).
- Decided by: Jim
- Date: 2026-12-13
- Builds on: [decision 0002](0002-blue-eel-accounts-and-roles.md)
  (learners never hold an account, item 4; people found by email but
  stored by `sub`, item 10; shared data stated plainly, item 11),
  [decision 0004](0004-learner-setup-links.md) (nothing about a learner
  leaves the device by default),
  [decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (Blue Eel's own D1 database through `product_db`)
- Changes: [SPRK-006](../requirements.md) (a grown-up may now share) and
  adds [SPRK-017](../requirements.md)

## Context

Jim, 2026-12-13: "For blue eel we need to ensure that every user gives
experts permission to see their data explicitly in settings somewhere in
the main app. So basically an expert can tell a user to go to a place and
permit access to user by email and then the user puts in the experts
email and it gives her access."

Asked what the grant should let the expert see, Jim chose "Progress and
drawings" (decision card, 2026-12-13), over progress counts only or the
grant alone. That reverses his 2026-12-08 "progress only, no drawings"
answer to decision 0002 question 2, for experts only.

Today Blue Eel's learners have no account and nothing about them leaves
the device (SPRK-006). There was no learner data on any server for an
expert to see, and no learner identity to grant from. Decision 0002 plans
learner keys handed out by a signed-in guardian, but parents can't sign
up yet (that phase waits on a consent review). So this needs the smallest
path that works without accounts.

## Decision

1. **The learner is a random key on their device.** The first time a
   grown-up shares, Blue Eel makes 32 random bytes
   (`crypto.getRandomValues`) and keeps them in `localStorage` beside the
   learner's progress (`blue_eel/src/share.rs`). The Worker keeps only the
   key's SHA-256 (`learner_id`), and the expert sees its first eight hex
   digits as a code (`9f86-d081`). No name, account or device detail is
   sent. Clearing the browser's data ends the link from that device; the
   expert's copy then stays until the expert is removed from the grants
   (see Downsides).
2. **A grown-up shares from Blue Eel's settings.** The settings panel has
   "Share with an expert": the plain list of what is shared, who sees it,
   what never leaves and how long it is kept (decision 0002 item 11), an
   email box, a box to tick ("I'm this learner's parent, guardian or
   teacher, and I agree to share what is listed above") and Share. Below,
   each expert this learner shares with, with Remove, and "Stop sharing
   and delete what was shared".
3. **Only appointed domain experts can receive a grant, matched by their
   verified email and stored by `sub`.** The Worker looks the email up
   among the experts the admin appointed (whose emails come from Auth0's
   verified-email claim, PR 1518) and stores that expert's `sub`. Any
   other email is refused, so a stranger can't talk a parent into sharing
   with them. The admin's own sealed grant can't receive one: a learner
   shares with one named expert, and nobody else sees them.
4. **What is shared, once shared:** for every letter or word the learner
   finishes from then on, which one, the level, whether Blue Eel's check
   passed it, the technique, the lettering version and the drawing (the
   canvas's guide lines and points, with each point's time). The Worker
   counts tries and passes per letter or word and keeps the newest 3
   drawings of each. Nothing from before sharing, nothing from a typed
   sequence or a `?practice=` link (those are typed), and never the name.
5. **What the expert sees:** a Learners page in the management app,
   listing only learners who share with their own `sub`, by code, with
   each letter's counts; "Show drawings" draws the kept drawings as SVG
   built only from numbers. Being the admin isn't enough, and an expert
   the admin removes loses the page at once (`tune` is checked on every
   call).
6. **Stopping deletes.** Remove ends one expert's access at once. When
   the last expert is removed, or the grown-up taps Stop sharing, the
   learner's counts and drawings are deleted in the same batch. Every
   grant, removal and stop is in `blue_eel_learner_grant_history`,
   append-only (triggers refuse updates and deletes), with the learner's
   hash and the expert's `sub`, never an email.
7. **The routes.** Blue Eel calls `/api/learner/grants` and
   `/api/learner/tracings` on the management app's Worker with
   `Authorization: Learner <key>`, from its two origins only (CORS and
   `LEARNER_ORIGINS`); its CSP's `connect-src` adds
   `https://manage.blue-eel.jimhillr.com` and nothing else. The
   management app reads `/api/learners` with the expert's Auth0 token.
   All of it goes through `product_db` (no raw SQL, the daily row budget).
8. **Off until a guardian approves each share.** `LEARNER_SHARING = "off"`
   in the Worker's `wrangler.toml`: until Jim turns it on, every learner
   route answers 503 and nothing about a learner is kept. A tick box on a
   device is not a verifiable consent method under COPPA, so sharing stays
   off until a signed-in, verified guardian approves each share
   ([decision 0006](0006-guardian-learner-expert-rights.md), its grants
   phase) with a verifiable parental consent method that decision's
   `consent.toml` names. Its lawyer review is pending, not blocking (Jim,
   2026-12-14). Then the device tick box becomes a share request, and
   turning sharing on is a one-line PR.

## Options considered

| # | Option | Money now | Verdict |
| --- | --- | --- | --- |
| 1 | **Random learner key on the device, grant by an appointed expert's email, progress and drawings in Blue Eel's D1** | $0 | **Chosen** (Jim picked drawings, 2026-12-13) |
| 2 | Same, progress counts only | $0 | Recommended on the card; Jim chose drawings too |
| 3 | Grant only, nothing shared yet | $0 | A grant that shows nothing doesn't answer the ask |
| 4 | Wait for guardian accounts and learner keys (decision 0002 items 4 to 6) | $0 | Weeks away, behind the parents phase and its consent review; the key here can become that learner key later |
| 5 | Grant to any email, matched at sign-in | $0 | A stranger could get a child's drawings by asking a parent for a grant; refused |
| 6 | Drawings in R2 instead of D1 | $0 on the free plan | Another binding and service for a few KB a drawing; D1 holds them well inside its free 5 GB |

## Cost at scale

"Projects" here are learners who share with an expert. A drawing is
typically 5 to 10 KB (a few hundred points), at most about 160 KB.

| Scale | Learners sharing | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 0 (off), then a handful | $0 | None near | This PR (about $10) and one flip PR |
| 5x | ~50 | $0 | Blue Eel's own 10,000 rows a day `product_db` budget: about 3 rows a tracing, so ~3,000 tracings a day across all learners | None |
| 100x | ~1,000 | $0 | D1's free 5 GB: ~1 MB a learner with 3 drawings of ~100 letters and words, ~1 GB; the row budget needs raising (D1 free allows 100,000 rows written a day) | One PR to raise the budget and add a rate limit (issue file) |

## Downsides

- **Children's data leaves the device for the first time.** Drawings and
  counts, tied to a random key, are personal information under COPPA in
  the US and GDPR-K in the EU and UK. The device tick box alone is not
  verifiable consent, so sharing ships off and turns on only after a
  verified guardian approves each share (decision 0006) with a
  verifiable consent method; the lawyer review is pending, not blocking
  (Jim, 2026-12-14).
- **The tick box doesn't prove who ticked it.** Anyone holding the
  device can share. It can share only with an appointed expert, who
  Blue Eel vetted, so the harm is bounded, and it stays off until guardian
  approval (decision 0006) closes it.
- **The learner routes have no Auth0 token.** Anyone can make keys. Caps
  (5 experts a learner, 3 drawings a letter, 200 learners an expert) and
  Blue Eel's own row budget bound the damage. Since 2026-12-15 a per-key
  and per-IP rate limit refuses a flood, and an expert can hide a
  learner from their own list (threat SPK-T9 in
  [threat.toml](../threat.toml)).
- **An expert's email can be guessed as "an expert".** Sharing with a
  non-expert's email says so, which tells whoever tries that an address
  is or isn't one of Blue Eel's few experts. Accepted: experts are adults
  who agreed to the role, and the refusal is what keeps strangers out.
- **A cleared browser orphans what was shared.** The key is gone, so the
  grown-up can't Remove from that device any more; the data stays until
  the expert is removed by the admin. An issue file asks for experts to
  be able to drop a learner themselves.
- **Different from decision 0002's learner keys.** These keys are made
  on the device, not handed out by a signed-in guardian. The parents
  phase should adopt them as the learner's key rather than start a
  second kind.

## Follow-up

- Guardian approval of shares and the lawyer's consent review (decision
  0006 and its issue files and human task), then a PR setting
  `LEARNER_SHARING = "on"`.
- Issue files: abuse limits (done 2026-12-15),
  [an end-to-end test of sharing](../../issues/blue-eel-learner-sharing-e2e.md).
