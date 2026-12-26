# secrets requirements

What secret management promises about the keys and tokens that run
jimhillr, for Jim, who approves who gets in, and for everyone whose data
those keys could reach. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-12-26 from the [mission](mission.md), the
[stance](stance.md), the [service README](../service/README.md) and secrets
decisions 0001 to 0006. "Secret management" is the live service in
`service/`, and a "session" is an agent at work, such as a Claude thread.
SECR-001 to SECR-005 began in the
[zero-trust plan](plans/2026-12-zero-trust-dev-plane.md#proposed-formal-requirements-for-follow-up-standalone-pr)
and were checked against what has shipped. SECR-004, that every sign-in rule
is kept in code, is a promise `infra` keeps, so it is left for infra's
requirements and the number stays unused here. Promises that aren't kept
yet, and musts with no check in production, are in
[a to-do](../issues/requirements-production-proof.md).

## SECR-001: Strangers get nothing from secret management

- Priority: must
- Why: It answers on the public internet and holds the keys that write our
  code, so one open door could put someone else's code in front of the
  people using our products.
- Accept: a request with no proof of who sent it, or with a wrong key, is
  refused on every address except the health check, the version and the
  start of a sign-in, and none of those three gives out a secret; Jim's
  pages open only after he signs in.

## SECR-002: A missing setting locks the door

- Priority: must
- Why: A setting lost in a deploy must stop work, not let everyone in.
- Accept: with no agent key set, no key is accepted; with no sign-in
  settings, Jim's pages refuse everyone; with no forge key, no token is
  handed out.

## SECR-003: A session never holds a standing key

- Priority: must
- Why: A token that never changed leaked into a session's log on
  2026-11-28. Jim, 2026-12-20: "Yes let's remove the static key."
- Accept: what a session can read stops working within 24 hours; the
  standing proof that lets Claude threads in is added to their requests
  outside the session, and Jim can end it at Cloudflare; the old shared
  agent key opens nothing.

## SECR-005: Secret management is free to run

- Priority: should
- Why: Jim pays for everything until there is revenue, and a safer door
  shouldn't be a reason to spend.
- Accept: the service and the sign-in in front of it stay inside
  Cloudflare's free plans, at $0 a month.

## SECR-006: No secret's value is written where it can be read later

- Priority: must
- Why: Git history, logs and saved infrastructure state are copied and
  kept, so a value that lands in one has leaked for good.
- Accept: no key, token or password is in the repo's history, in a log of
  secret management or a CI job, or in OpenTofu state, not even encrypted;
  one that does land there is replaced, not just removed.

## SECR-007: Every credential handed out expires soon

- Priority: must
- Why: A copy that leaks is only dangerous for as long as it works.
- Accept: a forge token lasts at most an hour; a sign-in lasts 24 hours
  and can be renewed for at most 5 days, after which Jim approves a new
  one.

## SECR-008: A session can do only its own work

- Priority: must
- Why: Agents read text written by strangers, so a tricked one must not be
  able to change what people use without Jim's approval.
- Accept: a session's own token can read the one repo and change nothing;
  through secret management it can push only to agents' `claude/` branches,
  never to `main`, a tag or any other branch, and it can't approve or merge
  a change, or alter settings.

## SECR-009: A new sign-in works only after Jim approves it

- Priority: must
- Why: Anyone can ask for a sign-in, so Jim's tap is what makes it real.
- Accept: a sign-in nobody approved gives nothing and runs out; only Jim,
  signed in, can approve one, and another website can't press the button
  for him; an approved sign-in is handed over once.

## SECR-010: Access can be cut off at once

- Priority: should
- Why: When something leaks, waiting for it to expire is too slow.
- Accept: Jim ends any one sign-in with one press, and its tokens stop
  working right away; using an old renewal token a second time, the sign
  of a stolen copy, ends that sign-in by itself.

## SECR-011: A runaway session can't use up a forge's patience

- Priority: should
- Why: GitHub suspended our account on 2026-11-28, and a thread stuck in a
  loop could bring that on again.
- Accept: at most 30 tokens an hour are asked for on each forge; when a
  forge says to slow down, secret management stops asking for as long as
  the forge says, from a minute to an hour; sign-in requests are capped at 30 an hour.

## SECR-012: Jim can see who was given what

- Priority: should
- Why: After a leak, the first question is what that key was used for.
- Accept: every token handed out, every sign-in and every change to a
  secret is on record with who asked, who approved it and when, never the
  value; Jim can read the record on pane.

## SECR-013: Every key that lasts is replaced on schedule

- Priority: should
- Why: A key that never changes stays useful to anyone who ever copied it.
- Accept: each long-lived key has one owner, one place it is kept and a
  date it is due; none is past its date, and a missed one reminds Jim.
