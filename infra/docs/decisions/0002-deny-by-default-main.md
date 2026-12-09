# infra 0002. Main is deny by default, and its doors are code

- Status: Accepted (Jim approved PR 1364 and its apply, 2026-12-09)
- Date: 2026-12-09
- Asked by: Jim
- Builds on: [standards 0007](../../../standards/docs/decisions/0007-infrastructure-as-code.md)
  (IaC), [standards 0010](../../../standards/docs/decisions/0010-credential-second-approval.md)
  (credential changes need Jim's second approval), forge decision 0007 (the
  gate is main's only writer)
- Amends: standards 0010, item 7 ("IaC never manages its own gate"), for
  ruleset bypass lists only
- Runbook: [Make main deny by default on GitHub](../../../forge/docs/runbooks/github-gate-ruleset.md)

## Context

On 2026-12-08 an infra apply created the `CI` ruleset with nobody on its
bypass list, and GitHub refused every landing the gate pushed for about
two hours ([incident](../../../operate/docs/incidents/2026-12-08-gate-ci-ruleset.md)).
Jim deleted it, then (2026-12-09): "I do like the idea of having a
ruleset defined by IaC. Maybe we make the default ruleset deny by default
and then only open up doors with our controlled one?"

Where things were:

- `Default`, made by hand: pull requests, code owner review, signed
  commits, no force pushes or deletion on main. The gate App is on its
  bypass list, set by hand. It can't go in IaC: provider 6.13.0 can't
  express `require_extra_approval_for_unattributed_changes`, so an update
  would silently turn it off.
- `CI` in IaC, with `ignore_changes` on its bypass list, because IAC-005
  said only Jim changes who may bypass a ruleset. That is what let a
  recreated ruleset come back with no doors.
- Nothing stopped anyone with write access from merging or auto-merging
  into main (the [2026-12-05 incident](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md)).

GitHub rulesets add up: every active ruleset's rules apply, and a bypass
only lets an actor past the ruleset that lists it. So a door can't live
in a second, "opening" ruleset; it has to be on each ruleset that would
otherwise stop the gate. The design below keeps Jim's idea, one wall and
doors we control, in that shape.

## Decision (proposed)

1. **One wall, in code.** A `Main` ruleset restricts updates to main
   (the `update` rule): nobody may push, merge, or auto-merge into main
   unless they are a door. The merge button fails for everyone.
2. **The doors are one list in code.** `DOORS` in
   [`infra/src/guard.rs`](../../src/guard.rs) holds every actor that may
   bypass a ruleset on main. Today it has one: the `jimhillr-gate` App
   (ID 5981137), mode `always`. Every ruleset that a gate push could trip
   (`Main`, `CI`) lists exactly `DOORS`, written by
   [`infra/src/stacks/github.rs`](../../src/stacks/github.rs).
3. **History has no doors.** A `Main history` ruleset blocks force pushes
   and deleting main, with nobody on its bypass list. The gate only
   fast-forwards, so it never needs one.
4. **Applied exactly, never ignored.** No ruleset ignores its bypass
   list. A bypass someone adds by hand is removed by the next apply, and
   a ruleset an apply recreates comes back with its doors.
5. **Two guards check every plan.**
   - IAC-005 now fails a ruleset that lets anyone outside `DOORS` bypass
     it (as well as any change to `infra-credentials`, as before).
   - New IAC-006 fails an active ruleset that turns on any rule other
     than `deletion` or `non_fast_forward` without every door: the plan
     that would lock the gate out of main never applies.
6. **Opening a door is Jim's.** Adding to `DOORS` means changing the
   `there_is_one_door_the_gate` test, and the PR says so in its Attention
   section. Like every `github` stack change it is a credential change,
   so it also waits for Jim's approval of the apply in `infra-credentials`
   (standards 0010).
7. **`Default` retires by hand.** Once `Main` is live and the gate has
   landed through it, Jim deletes `Default`. Its pull request and review
   rules no longer protect anything, because only the gate can update
   main, and the gate counts approvals itself. Until then the two stack
   safely: the gate already bypasses `Default`.
8. **Break-glass.** Jim, as repository admin, can still edit or disable
   a ruleset in an emergency (the DR plan's break-glass procedure). The
   next apply puts the code's version back, so a break-glass change must
   land as a PR or be reverted by hand.

## Options considered

| Option | What it means | Why not |
| --- | --- | --- |
| A. Keep IAC-005 as it was, drop `CI` from code | Bypass lists stay hand-made | The wall still isn't in code, and a hand-made list drifts silently. |
| B. Bring `Default` into IaC | Import and manage it | Provider 6.13.0 drops a rule it can't express. Revisit when the provider supports it. |
| C. Wall plus doors in code (chosen) | `Main` restricts updates; doors are one list; guards check both ways | Needs Jim to delete `Default` once. |

## Downsides

- **A wrong door is applied, not ignored.** If `DOORS` named the wrong
  App, the next apply would lock the gate out. The guard can't catch a
  wrong ID, only a missing one. Jim checks the App ID once (runbook
  step 1), and a test pins it.
- **Plans may not see bypass lists.** GitHub may hide `bypass_actors`
  from the read-only infra App, so PR plans could show the doors as
  being added on every run. Applies use the write App, which sees them.
  If the first plan shows this, it's noise, not a change.
- **Commits on main aren't signed today.** `Default` requires signed
  commits, but the gate bypasses it and its commits are unsigned. This
  design drops that rule rather than pretend; signing main stays with
  forge decision 0010.
- **The gate App is a single point of trust.** Anyone holding its key can
  write main. That was already true through `Default`'s bypass list.

## Consequences

- `infra/src/stacks/github.rs` drops the dormant `Gate` ruleset
  (`GATE_APP_ID`): the gate pushes its own commits, so a required gate
  status adds nothing once updates are restricted.
- [standards/docs/infra.md](../../../standards/docs/infra.md) lists
  IAC-006; the `github-main-ruleset` and `github-gate-bypass` settings
  checks now check the code's rulesets.
- [forge-only-gate-writes-main](../../../forge/docs/issues/forge-only-gate-writes-main.md)
  is done for GitHub once this applies and `Default` is gone; its GitLab
  half stays open.

## Cost at scale

No money: rulesets are free on a public repository, and the plan and apply
run in the existing infra workflow.

| | Now (1 repository) | 5x projects | 100x projects |
| --- | --- | --- | --- |
| Money a month | $0 | $0 | $0 |
| Tightest free limit | GitHub API calls in a plan: 3 more ruleset reads per plan, far under 5,000 an hour | the same, one repository | the same; rulesets are per repository, not per project |
| Claude Code effort | this PR, about 1 thread-hour | none more | none more; a new door is a one-line PR |
