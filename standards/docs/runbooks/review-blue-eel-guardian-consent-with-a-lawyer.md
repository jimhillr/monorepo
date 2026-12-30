# Review Blue Eel's guardian consent and learner data rights with a lawyer

- **Kind:** one-time (again when Blue Eel opens a new country, adds a new
  kind of shared data, or a children's privacy law changes)
- **Status:** open (issues/human/review-blue-eel-guardian-consent-with-a-lawyer.md)
- **Time:** about 1 hour of Jim's time to brief and answer, then the
  lawyer's turnaround (typically one to three weeks, unverified)
- **Cost:** a one-off legal fee, roughly $2,000 to $10,000 for a review
  of a children's privacy flow (unverified range; the lawyer quotes it).
  Book it in the financial ledger as actual spend owed back to Jim
  ([cost/AGENTS.md](../../../cost/AGENTS.md)). $0 if Jim reviews it
  himself instead.

## What it's for

[sparkhill decision 0006](../../../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md)
lets guardians keep their learners' progress and drawings in Blue Eel's
database and share them with experts and educators. That is collecting
and disclosing children's personal information, so it ships off. Until
this review answers, no learner data leaves a device: guardian sign-up,
learner sync, grants and decision 0005's `LEARNER_SHARING` all stay off.
The answers go into two files an agent writes, `sparkhill/authz/consent.toml`
and `sparkhill/docs/privacy/learner-notice.toml`.

## Why a person

Whether a consent flow meets COPPA, GDPR-K and the UK Children's Code is
a legal judgment; choosing and paying a lawyer is Jim's call; and agents
never approve putting users, here children, at hazard (AGENTS.md: user
trust, privacy and safety first).

## Before you start

- Read decision 0006 and the
  [plan](../../../sparkhill/docs/plans/2026-12-guardian-learner-expert-rights.md)
  (about 15 minutes), and decision 0005 in
  [PR 1543](https://github.com/jimhillr/monorepo/pull/1543).
- Decide whether to engage a lawyer (recommended) or review it yourself.

## Steps

1. Find a lawyer who handles COPPA and children's privacy for apps or
   ed tech (a state bar referral service or the IAPP member directory).
   Ask for a fixed-fee quote for the questions in step 3.
2. Send them decision 0006, the plan, decision 0005 and Blue Eel's
   current [privacy page and user guide](../../../sparkhill/docs/user/README.md).
3. Ask for written answers to each question:
   1. Is learner sync to the guardian's own account only (level 1) a
      case where "email plus" verifiable consent is enough?
   2. What consent method does sharing with an appointed expert need,
      and does an expert agreement (confidentiality, use only to improve
      Blue Eel) make the expert our service provider rather than a third
      party? Draft that agreement.
   3. What does sharing with an educator the guardian names need?
      Jim chose a signed consent form for sharing with experts and
      educators (2026-12-21), which the expert or educator collects
      outside Blue Eel and uploads: is that form
      ([consent-form.txt](../../../sparkhill/docs/privacy/consent-form.txt))
      and that flow enough, what must its wording change, and how long
      should Blue Eel keep the signed copy?
   4. Is a neutral year-of-birth question enough to confirm adults, for
      guardians and educators?
   5. Are the retention periods in decision 0006 item 8 acceptable, and
      what written retention policy and security program does the 2025
      COPPA amendment need from us? Since 2026-12-27 Blue Eel no longer
      deletes an account, or its learners, after 24 months without a
      sign-in: they stay until the guardian deletes them. Is that
      acceptable, or is a limit needed, and how long?
   6. Can a school authorize collection for school use (FTC guidance;
      FERPA; state student privacy laws), and what school terms do we
      need? Since 2026-12-27 a class has no end date: a child no guardian
      claimed is kept until a teacher deletes the school year. Is that
      acceptable for school-authorized collection under the 2025 COPPA
      amendment's retention rule, or does Blue Eel need a limit of its
      own, such as deleting a school no teacher has opened for a set time?
   7. Which countries can sign-up open in first, and what does each
      region need (GDPR consent age per country, a DPIA, the UK
      Children's Code, an EU or UK representative)?
   8. Review the notice wording once an agent drafts it.
   9. Since 2026-12-30 Blue Eel counts visits, a child's included, by
      hashing the address and browser for one UTC day
      ([decision 0010](../../../sparkhill/docs/decisions/0010-count-use-without-tracking.md)).
      Is that support for internal operations under COPPA, with the
      notice the privacy page gives, and what do the UK Children's Code
      and GDPR need?
4. Paste the answers (or attach the memo) in a thread and ask an agent to
   write `consent.toml`, the notice and any changes to decision 0006 in a
   PR.

## Where secrets go

None. The lawyer's memo is not a secret, but keep privileged advice out
of the public repo: the agent writes only the resulting rules.

## Verify

The PR that sets `reviewed = true` in `consent.toml` names this review's
date and who did it, and turns `open_while_review_pending` off. Until it
lands, guardian sign-up runs at level 0 in the United States (Jim,
2026-12-14: "We can deploy without lawyer review"), and levels 1 and 2
run only on a method Jim chose on a card; the review then confirms or
changes those, and guardians are asked again where it changes one. Then tell any
thread "done" so it deletes the issue.

## Undo or rotate

Nothing to undo. If a later review changes an answer, `consent.toml`
changes in a PR and guardians are asked again (decision 0006 item 6).
