# operate requirements

What operate promises the services that use it. The format and the rules
are in [standards/docs/evals.md](../../standards/docs/evals.md); the evals
that check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-12-23 from
[decision 0004](decisions/0004-event-hub.md), so these cover the event hub
only. Its evals run in `ci`: the hub has no public address to check live.

## OPER-001: The event hub loses no event and repeats none

- Priority: should
- Why: A lost "landed" means Jim is asked about a change he already
  handled, which is why the hub exists.
- Accept: every event the hub takes reaches each subscription that asked
  for its type, oldest first; a subscriber that was down gets it later,
  for up to 7 days; an event published twice is kept once; a retry carries
  the same ID, so the subscriber can drop a repeat.

## OPER-002: Someone is told when a subscriber stops listening

- Priority: should
- Why: A subscriber that fails quietly looks the same as a quiet day.
- Accept: a subscription failing for a day is parked with an alert that
  names it and why; one that missed events which left the log has an alert
  too; both alerts end when it catches up.

## OPER-003: Telling the hub is quick

- Priority: should
- Why: The merger tells the hub in the middle of landing a change, so a
  slow hub would slow every landing.
- Accept: `publish` answers in under 100 ms for 95 of 100 calls and under
  250 ms for 99 of 100, at 1, 20 and 50 calls a second, on the machine
  that runs the test.
