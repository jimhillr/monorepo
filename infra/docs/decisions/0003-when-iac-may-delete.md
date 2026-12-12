# infra 0003. IaC may delete, unless it loses data or causes downtime

- Status: Proposed (Jim's approval of this PR accepts it)
- Date: 2026-12-12
- Asked by: Jim, 2026-12-12 22:31 UTC: "Lets rethink our never deletes
  rule. It's okay to have IaC delete but we need clear standards when it
  is not okay to delete. If it would result in downtime (which can be
  approved/overriden if downtime is short) or if data will be lost."
- Amends: [standards 0007](../../../standards/docs/decisions/0007-infrastructure-as-code.md),
  item 8 ("IaC never destroys") and the IAC-001 guard in item 6
- Standard: "When IaC may delete" in
  [standards/docs/infra.md](../../../standards/docs/infra.md#when-iac-may-delete)

## Context

Decision 0007 made IaC never delete: IAC-001 failed any plan with a
delete or replace, and a resource left the code only through a `removed`
block (forget it, leave it running) and a `[[retired]]` entry for the
cleanup sweep. That kept a wrong plan from deleting an Auth0 application
or a ruleset, but it made every rename two PRs and a human step, even
for things that hold nothing and serve nobody. Moving the management
apps to nested hosts ([infra/issues/nested-manage-hosts.md](../../issues/nested-manage-hosts.md),
after [#1481](https://github.com/jimhillr/monorepo/pull/1481)) is the
case that showed it: two Workers custom domains had to be forgotten,
which needed new synth support for `removed` blocks, and then deleted by
hand later, while the plan could have swapped them in one apply.

## Decision

1. **IaC may delete or replace a resource** when doing so loses no data
   and takes nothing down that people or agents use, or when the downtime
   is approved under item 4.
2. **Never when data would be lost.** A resource holds data when it keeps
   anything the code can't bring back: user records, stored objects,
   history, analytics, role assignments, secrets. IAC-001 fails a plan
   that deletes or replaces one. The types that hold no data are listed in
   `DELETABLE_TYPES` in [guard.rs](../../src/guard.rs); every other type
   counts as holding data (deny by default), so a newly allowlisted type
   is protected until a PR checks it and adds it. To delete a resource
   that holds data, move its data out first and retire it through the
   cleanup sweep ([resources.md](../../../standards/docs/resources.md)),
   with Jim's approval.
3. **Not when it causes downtime, unless approved.** Downtime is any
   time a host, route, sign-in, API or access path people or agents use
   stops answering or starts refusing them. Avoid it by making before
   breaking: create the new resource in the same or an earlier apply, move
   every caller to it, then delete the old one (`create_before_destroy`
   for a replace).
4. **Short downtime can be approved by Jim.** When a delete or replace
   will take something down, the PR's Attention section says what goes
   down and for how long, and the PR gets `needs-human`. Jim approving
   the PR is the approval. Short means at most 15 minutes, applied when
   the thing has the fewest users; anything longer needs a make-before-break
   plan instead.
5. **Every delete is visible.** The guard reports each delete or replace
   it lets through; the plan summary lists them and Infra Plan labels the
   PR `iac-delete`. The Attention section names each one with "no
   downtime" and why, or with its downtime under item 4. Infra paths are
   never auto-approved, so Jim reads every one.
6. **`prevent_destroy` stays on every resource.** It stops a plan that
   would replace a resource by accident (an attribute that forces a new
   one). It doesn't stop a delete, because removing a resource from the
   code removes its lifecycle block too. A PR that means to replace a
   resource that holds no data turns it off for that resource only.
7. **Retiring still records the name.** A deleted host, URL or name gets
   a `[[retired]]` entry in `standards/resources.toml` in the same PR, as
   "Retire what you rename" in the root `AGENTS.md` requires, and
   the sweep marks it `deleted` once the apply has run, with nothing left
   for it to delete. Forgetting with a `removed` block stays available for a
   resource IaC should stop managing but not delete.

## Options considered

- **Keep "never delete"** (decision 0007). Safe, but every rename needs
  a forget step and a human deletion later.
- **Route every delete to Jim's second approval** in `infra-credentials`
  like a credential change. Jim already approves every infra PR, so a
  second click adds little for deletes that harm nothing.
- **Classify by type, label the rest (chosen).** The guard can tell data
  from no data by type; only a person can judge downtime, so the PR says
  it and Jim reads it.

## Downsides

- **The type list can be wrong.** A type listed as holding no data that
  does (say, a client whose deletion drops users' grants) would lose them.
  The list is short, each entry is reviewed, and unknown types are
  protected.
- **Downtime is a claim, not a check.** The guard can't know whether a
  deleted host still has callers. The `iac-delete` label and the Attention
  line make Jim read it, but a wrong claim gets through.
- **A replaced Auth0 client gets a new client ID,** which breaks sign-in
  until the app is redeployed. That is downtime and must be said in
  Attention.

## Consequences

- IAC-001 fails only deletes and replaces of types that hold data.
- `infra guard --report` writes `delete` and `deletes`; `scripts/tofu.sh`
  lists them in the plan summary and writes `delete=yes` to the result;
  Infra Plan adds `iac-delete`.
- [standards/docs/infra.md](../../../standards/docs/infra.md),
  [standards/docs/resources.md](../../../standards/docs/resources.md),
  the infra README and the runbooks that said "IaC never deletes" now
  give the real reason a person is needed.
- The nested manage hosts move no longer needs `removed` blocks or synth
  support for them: the plan creates the two nested hosts and deletes the
  two first-level ones in one apply. The old hostnames stop answering, so
  the PR states that in Attention (Jim is their only user, behind Access)
  and carries `[[retired]]` entries for them.
- [deploy-phase-1-iac-stateful-guard](../../../deploy/docs/issues/deploy-phase-1-iac-stateful-guard.md):
  D1, R2, KV and Durable Object types aren't allowlisted, so they already
  count as holding data under IAC-001; what that issue still adds is the
  contract-change exception, and `prevent_destroy` on those types once a stack uses them.

## Cost at scale

| | Now | 5x projects | 100x projects |
| --- | --- | --- | --- |
| Money a month | $0 | $0 | $0 |
| Tightest free limit | None: the guard runs inside the existing plan job | None | None |
| Claude Code effort | One PR; fewer follow-up PRs and human tasks per rename | Saves a forget PR and a human deletion per retired host | Same, and the type list grows only with new resource types, not projects |
