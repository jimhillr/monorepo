# Zero-downtime deploys and rollbacks

- Status: In force with
  [deploy decision 0004](decisions/0004-deploy-deliver-distribute.md)
  (items 27 to 32), accepted by Jim on 2026-12-24; each rule binds once
  its enforcer is built
- Source: Jim, 2026-11-28 ("we need ZDD protections as a part of our
  deployment") and 2026-12-24 ("We should have standards around ZDD
  (zero downtime deployment) and rollbacks")
- Background: section 5.12 of the
  [deploys plan](plans/2026-11-multi-forge-deploys.md)

**The rule under all the rules:** versions N and N-1 both work with
everything either of them wrote. They run side by side during every
delivery, and a shift back puts N-1 in front of N's data.

| ID | Rule | Enforced by |
| --- | --- | --- |
| ZDD-001 | **Add or remove, never both.** A migration is an add (new tables, nullable or defaulted columns, indexes) or a remove (a drop, a rename, a rebuild, a new constraint on existing rows). One change holds one kind. | Migration lint, a merge check ([to-do](issues/deploy-phase-1-zdd-checks.md)) |
| ZDD-002 | **A remove lands alone.** The change that removes has no code in it, and nothing in `main` still uses what it drops. | Migration lint |
| ZDD-003 | **Applied migrations never change.** A migration on `main` is fixed; new ones append in order. | Migration lint |
| ZDD-004 | **Every migration goes both ways.** It has an `up` and a `down`; up then down leaves the schema as it was, and up, down, up works. | The migration runner's tests, a merge check ([to-do](../issues/three-d-15-migrations-roll-back.md)) |
| ZDD-005 | **Old code runs on the new schema.** N-1's tests pass against N's schema and against data N wrote. | The rollback test, a merge check |
| ZDD-006 | **Stored formats are versioned.** N reads what N-1 stored and N-1 reads what N stored, for every format in the product's `docs/data-formats.toml`. | Golden fixtures, a merge check |
| ZDD-007 | **Old clients keep working.** A route or field is removed only by a remove change. | Client contract tests, a merge check |
| ZDD-008 | **Remove waits for add.** A remove names the add it finishes and its flag, and is allowed only when a version with the add has had 100% of traffic, and the flag has been at `everyone` or gone, for the soak time (7 days by default). Read from the deploy records and the flag history, at merge and again right before it is applied. | The contract gate ([to-do](../issues/three-d-35-contract-gate.md)) |
| ZDD-009 | **A remove keeps a copy.** What it takes out goes to a `retired_` table, and its `down` puts it back. Deletion requests erase from the copy too. | Migration lint; `s1` |
| ZDD-010 | **Purge after 30 days, and only then.** The copy is dropped by a purge migration 30 days after the remove was delivered, held by the same gate. Purge has no way back. | The contract gate |
| ZDD-011 | **A restore point before anything that can't be undone.** CD records a point-in-time bookmark before every remove and purge. Restoring one is break-glass and Jim-only. | CD, at deploy time |
| ZDD-012 | **Risky moves are rehearsed.** A change that earns the `s1` tag is taken up, down and up again in `s1`, on generated data of production's size, before it is deployed. | The `s1` gate ([to-do](../issues/three-d-25-s1-gate.md)) |
| ZDD-013 | **Automatic shift-back never crosses a remove.** After a remove, a failed delivery pins the target and pages Jim. | The delivery controller |

How far back: code, the last 100 versions of a Worker; schema and data,
down migrations while the retired copies exist (30 days); behind that,
the point-in-time restore (30 days, loses later writes). Past 30 days,
forward only.
