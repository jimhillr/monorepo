# Review consent for sharing a Blue Eel learner's practice with an expert

- **Kind:** one-time (again whenever what is shared changes)
- **Status:** open (issues/human/review-blue-eel-learner-sharing-consent.md)
- **Time:** about 30 minutes to read and decide; longer if a lawyer reviews it
- **Cost:** $0 unless you engage a lawyer

## What it's for

Blue Eel's learners are children with no account. [sparkhill decision
0005](../../../sparkhill/docs/decisions/0005-learners-share-with-experts.md)
lets a grown-up on the learner's device share that learner's practice
(each letter or word finished, whether it passed, and the drawing) with
one of Blue Eel's appointed domain experts, by typing the expert's email
and ticking that they are the learner's parent, guardian or teacher and
agree. The code is landed but switched off (`LEARNER_SHARING = "off"` in
[the Worker's wrangler.toml](../../../sparkhill/blue_eel_manage_worker/wrangler.toml)):
every learner route answers 503 and nothing about a learner is kept.
Without this review, sharing stays off and experts see no learners.

## Why a person

Whether a consent step meets children's privacy law (COPPA in the US,
GDPR-K in the EU and UK) is a legal judgment. Agents never approve a
change that puts users at hazard ([user trust](../user-trust.md)).

## Before you start

- Nothing to sign in to. Read the decision above and the plain list in
  [share.rs](../../../sparkhill/blue_eel/src/share.rs) (`WHAT_IS_SHARED`),
  which the settings panel shows word for word.
- Optional: open Blue Eel, then Settings, to see the "Share with an
  expert" panel (it works, but Share answers "sharing with experts isn't
  open yet" while the switch is off).

## Steps

1. Read decision 0005's Decision and Downsides sections, and
   [SPRK-017](../../../sparkhill/docs/requirements.md).
2. Decide whether a ticked box on the learner's device is enough consent
   for what is shared, given that only appointed experts can receive a
   share, the learner is a code (never a name), and stopping deletes
   everything.
3. If yes: tell the thread or the coordinator "HUM-8CPH done, turn
   learner sharing on". An agent opens the PR setting
   `LEARNER_SHARING = "on"`; approve it.
4. If no: say what must change (wording, a parental verification step,
   less data, a privacy page). An agent writes it up as issue files.

## Where secrets go

None. This task makes no secret.

## Verify

After the PR that turns it on is deployed, an appointed expert asks a
grown-up to share a test learner, traces a letter on that device, and
sees it on the management app's Learners page. Then the grown-up taps
Stop sharing and the learner disappears.

## Undo or rotate

A PR setting `LEARNER_SHARING = "off"` stops it at once: learner routes
answer 503 again. To delete what was already shared, each grown-up taps
Stop sharing, or an agent writes a migration that empties the
`blue_eel_learner_*` tables (keeping the history), in a PR for Jim.
