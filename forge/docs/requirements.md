# forge requirements

What forge promises about how a change gets from a branch to `main`, for
Jim, who approves changes, and for everyone who relies on what `main`
holds. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-12-26 from the [mission](mission.md), the
[merger](../merger/README.md), [reviewer](../reviewer/README.md) and
[LFS store](../lfs_worker/README.md) READMEs and forge decisions 0001,
0005, 0007, 0008, 0018, 0019, 0021 and 0022. "The gate" is the merge gate
(`forge/merger`), and "both forges" are GitHub and GitLab. The musts that
have no check in production yet are in
[a to-do](../issues/requirements-production-proof.md).

## FORG-001: Only an approved change with green checks lands

- Priority: must
- Why: Jim's approval is the last step before a change goes live, so
  nothing may reach `main`, and the people using our products, without it.
- Accept: a change lands only when every review role it touches has
  approved its newest commit and every check on that commit has passed; a
  push after the approval needs a new one; a draft never lands; an agent's
  or a bot's approval doesn't count, except the reviewer bot's, and only
  on the small changes its written rules allow; when the gate can't tell,
  the change waits.

## FORG-002: A landed change is the same commit on both forges

- Priority: must
- Why: Either forge can take over when the other is down only if both
  hold the same `main`.
- Accept: after a landing, `main` has the same commit ID on GitHub and
  GitLab; a forge that missed a landing is brought up to date before the
  next change lands; if the two disagree in a way the gate can't explain,
  landings stop until a person looks.

## FORG-003: The gate is the only way onto main

- Priority: must
- Why: A change that skips the gate skips approval and checks, and splits
  the two forges, which stopped all landings on 2026-12-05.
- Accept: both forges refuse a direct push or force push to `main` from
  anyone but the gate, apart from the documented break-glass; if `main`
  moves to a commit the gate didn't make, landings stop and each approved
  change waiting is told why.

## FORG-004: Strangers can't use the gate, the reviewer or the file store

- Priority: must
- Why: All three answer on the public internet, and one forged request
  could land a change, approve one, or read files we may not share.
- Accept: a request without proof of who sent it is refused by the gate's
  lease, report and webhook addresses, the reviewer's webhook and both
  doors of the file store; the gate's queue is shown only after sign-in;
  a CI job can read big files but never write them.

## FORG-005: A big file is stored once and comes back unchanged

- Priority: must
- Why: Git keeps only a pointer to a big file, so if the store loses or
  changes the file, it is gone from every clone.
- Accept: a stored file downloads byte for byte, from a clone of either
  forge; the same file sent twice is kept once; an upload that doesn't
  match its own fingerprint or size is refused and nothing is kept; no
  stored file can be overwritten or deleted; a change whose big files
  aren't in the store waits until they are.

## FORG-006: An approved change lands within a minute

- Priority: should
- Why: Jim, 2026-12-08: "It should merge within 60 seconds."
- Accept: a change that is approved, green and out of draft is on `main`
  on both forges within 60 seconds when no other change is ahead of it;
  one that has waited 30 minutes pages Jim once, with the reason.

## FORG-007: One stuck change doesn't hold up the rest

- Priority: should
- Why: On 2026-12-23 one change that couldn't finish held every other
  landing for 15 minutes.
- Accept: a change with a conflict, a missing big file or a landing that
  failed steps aside while the next one lands; it is tried again when it
  can work, with no new approval unless it has a new commit; its author
  is told once what to do.

## FORG-008: Work goes on when one forge is down

- Priority: should
- Why: GitHub suspended our account on 2026-11-28 and all work stopped,
  which is why forge exists.
- Accept: with one forge down, changes on the other still land there;
  the forge that was away gets the same commits once it is back, with
  nobody doing it by hand.

## FORG-009: Every commit on main says who approved it

- Priority: should
- Why: Months later, anyone must be able to see who let a change in and
  that an agent, not Jim, wrote it.
- Accept: each landing names its pull request, who approved it and when,
  and the review roles that counted; its author is never Jim for an
  agent's work; its signature shows as verified on both forges.

## FORG-010: forge stays inside each forge's limits

- Priority: should
- Why: Going past a forge's limits got our account suspended once, and a
  limit answer that is ignored can do it again.
- Accept: when a forge says to slow down, the gate stops for as long as
  it asks and doesn't retry inside that time; the conformance tool stops
  all writes on a limit answer or once its write budget is spent.
