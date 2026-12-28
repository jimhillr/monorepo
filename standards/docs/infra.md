# Infrastructure as code

Settings we used to click through vendor dashboards (Auth0 applications,
GitHub repository settings and rulesets, Cloudflare Web Analytics) live as
Rust in the [`infra`](../../infra) project, which writes OpenTofu
configuration that CI plans on every PR and applies on merge. The design is
[decision 0007](decisions/0007-infrastructure-as-code.md); state is
[decision 0009](decisions/0009-opentofu-state-http-backend.md) and the
credential rules are [decision 0010](decisions/0010-credential-second-approval.md)
and [decision 0011](decisions/0011-mint-secrets-by-workflow.md). This page is
the rules; [infra/README.md](../../infra/README.md) has the details of each
command, guard and workflow.

## The rule

**A setting made in a dashboard goes into `infra` when a provider covers
it.** Before asking Jim to click something, or writing a human task for
it, check whether the OpenTofu provider for that vendor has the resource.
If it does, add it to `infra` instead. Only what no provider can express
(or what would put a secret in state, below) stays a human task or a
settings check in [`standards/settings.toml`](../settings.toml).

## How it fits together

1. **Constructs** in `infra/src/constructs.rs` say what we mean, such as
   `WebApp::new("cookbook").sign_in(Auth0App::import(...))`.
2. **Stacks** in `infra/src/stacks/` (`auth0`, `cloudflare`, `github`)
   expand constructs into provider resources, using typed bindings that
   [terrars](https://github.com/andrewbaxter/terrars) generates into
   `infra/src/tfschema/`.
3. **Synth** (`mise run synth`) writes one OpenTofu root module per stack
   to `infra/out/<stack>/main.tf.json`. It is committed (the one exception
   to "no build artifacts in git" in [mise.md](mise.md)), and `infra`'s CI
   fails when it differs from a fresh synth.
4. **OpenTofu** plans every PR that changes `infra/` (Infra Plan), and on
   `main` plans again and applies exactly that saved plan (Infra Apply).
   Merging the PR is the approval to apply, except for credential changes
   (below).

## Changing a setting

Edit the construct or stack, run `mise run synth` in `infra`, and commit
`src/` and `out/` together. `mise run ci` checks they match and that
`tofu validate` accepts the output. Read the plan in the PR's Infra Plan
job summary before marking the PR ready: it should change only what you
meant to.

## Adding a resource

1. **Check it can't bill and isn't a secret.** A resource that can cost
   money, or whose attributes the provider marks sensitive, doesn't belong
   in `infra` (IAC-002 and IAC-003 below). Secrets are minted by the Infra
   Mint workflow instead ([decision 0011](decisions/0011-mint-secrets-by-workflow.md)).
2. **Generate its binding.** Add the type to the `include` list in
   `infra/terrars_<provider>.json` and run `mise run bindings`. Generate
   only what is used; a whole provider is hundreds of thousands of lines.
   `terrars` is pinned with `=`, so bump it only together with
   regenerated bindings.
3. **Allowlist it** in `infra/src/guard.rs` (IAC-004) in the same PR. A
   test fails if a stack uses a type that isn't listed. If it can change a
   credential (a token, a grant, an Access policy, anything in the `github`
   stack), it must also be in the credential lists there.
4. **Import what already exists.** Every live resource comes in with an
   `import` block, so the first plan changes only what you intend and
   creates nothing that is already there. Claim it in
   [`standards/resources.toml`](../resources.toml) if it isn't claimed.
5. **Add it to a construct** when it is part of how a project is set up
   (a web app's sign-in or analytics), so the next project gets it by
   writing one line. Test the construct's expansion with unit tests, as in
   `constructs.rs`.
6. **Add a provider** only as a new stack with its own read and apply
   credentials, declared in `infra/docs/secrets.toml` (Infra Mint makes
   them), and a row in the stack
   table in `infra/README.md`.

## The guards

`cargo run -- guard plan.json` reads every plan before it is shown or
applied, and fails it when:

| ID | Fails when |
| --- | --- |
| IAC-001 | it deletes or replaces a resource that holds data, or of a type not in `DELETABLE_TYPES` ([infra 0003](../../infra/docs/decisions/0003-when-iac-may-delete.md)) |
| IAC-002 | any sensitive attribute would hold a value in state |
| IAC-003 | it creates anything that can bill, or goes past a free-tier budget in `standards/radar/limits.toml` |
| IAC-004 | it uses a provider or resource type that isn't allowlisted |
| IAC-005 | it changes the `infra-credentials` environment, or lets anyone not in `DOORS` (`infra/src/guard.rs`) bypass a ruleset ([infra 0002](../../infra/docs/decisions/0002-deny-by-default-main.md)) |
| IAC-006 | an active ruleset turns on a rule a gate push would trip (anything but `deletion` and `non_fast_forward`) without every door in `DOORS`, which would lock the merge gate out of main ([infra 0002](../../infra/docs/decisions/0002-deny-by-default-main.md)) |

Never weaken a guard to get a plan through. If a guard is wrong, fix it in
its own PR with a test on a fixture plan in `infra/tests/fixtures/plans/`.

## When IaC may delete

Jim, 2026-12-12: "It's okay to have IaC delete but we need clear
standards when it is not okay to delete. If it would result in downtime
(which can be approved/overriden if downtime is short) or if data will be
lost." The rules ([infra 0003](../../infra/docs/decisions/0003-when-iac-may-delete.md)):

1. **Deleting is allowed** when it loses no data and takes nothing down.
   Remove the resource from the code and the plan deletes it.
2. **Never when data would be lost.** IAC-001 fails a delete or replace
   of any type not in `DELETABLE_TYPES` in `infra/src/guard.rs`: the
   tenant, roles, the repository, environments, analytics sites and every
   type not yet checked. Move the data out first, then retire the
   resource through the cleanup sweep ([resources.md](resources.md)).
3. **Not when it causes downtime, unless Jim approves.** Downtime is any
   time a host, route, sign-in, API or access path people or agents use
   stops answering or starts refusing them. Make before breaking: create
   the replacement, move every caller, then delete. If downtime can't be
   avoided, the PR's Attention section says what goes down and for how
   long, the PR gets `needs-human`, and Jim's approval is the override.
   Only short downtime (at most 15 minutes, at the quietest time) can be
   approved; longer needs a make-before-break plan.
4. **Every delete is visible.** The plan summary lists each delete and
   replace the guards let through, Infra Plan labels the PR `iac-delete`,
   and Attention names each one with "no downtime" and why, or its
   downtime.
5. **Record the name.** A deleted host, URL or name gets a `[[retired]]`
   entry in `standards/resources.toml` in the same PR; the sweep marks it
   `deleted` once the apply has run.

Every resource keeps `prevent_destroy`, which stops an accidental replace
(an attribute that forces a new resource); a PR that means to replace one
that holds no data turns it off for that resource. Removing a resource
from the code drops its lifecycle too, so deletes are governed by the
guard, not by `prevent_destroy`. To stop managing a resource without
deleting it, add a `removed` block (OpenTofu forgets it and leaves it
running). Removing a URL or setting inside a resource is an update and
applies normally.

## Credentials

- **Secrets are never in git or state** (Jim, 2026-11-26), not even
  encrypted. OpenTofu never generates or copies one; IAC-002 enforces it.
- **Credential changes wait for Jim.** A plan that changes a credential
  (listed in the job summary, and labelled `credential-change` on the PR)
  applies only in the `infra-credentials` environment, after Jim approves
  that run. The whole `github` stack counts as credential changes.
- **New credentials are minted, not requested.** Add a credential to
  `infra/docs/secrets.toml` (Infra Mint makes it once the PR lands) and a
  row to [secret-rotation.md](secret-rotation.md),
  rather than writing a human task. A person makes only the bootstrap
  credentials ([runbook](runbooks/infra-credentials-environment.md)).

## How state works

State is kept by the `jimhillr-tofu-state` Worker with D1, through
OpenTofu's `http` backend, one URL per stack with locking
([decision 0009](decisions/0009-opentofu-state-http-backend.md)). It is
encrypted by OpenTofu with a passphrase in the `TOFU_STATE_PASSPHRASE`
secret, and it is never committed. PR plans and drift checks read it with
`-lock=false` and a read-only password; only the `main` jobs, in the
`infra` concurrency group, write it. With IAC-002 it holds only IDs and
settings already public in the committed JSON, so encryption is defence in
depth. To use it locally, `infra backend-config <stack> <origin>` prints
the `tofu init` arguments, but routine work never needs local state: CI
plans every PR.

## Fixing drift

The [infra drift check](../../operate/docs/runbooks/infra-drift.md) runs a refresh-only plan of every stack each Monday, on our job runner. Drift
means someone changed a managed setting in a dashboard. Fix it with a PR,
one of these ways:

- **The dashboard change was deliberate:** change the construct or stack to
  match, synth, and check the PR's plan shows no changes for that setting.
- **It wasn't:** re-run Infra Apply on `main` (or merge any `infra`
  change), which sets it back to the code.
- **Or neither: the plan never settles.** When the same resource shows an
  update on every plan and applying changes nothing, the code and the
  provider write the same setting differently, or the plan can't read it.
  Name the attribute (`chores creds runs --run <id> --plan`) and make the
  code ask for what the provider reads back. Ignore an attribute only when
  the vendor writes it itself, that one attribute only, with the reason
  beside it. Settings GitHub hides from the read App are handled in
  `infra/plan_rules/src/hidden.rs`
  ([infra README](../../infra/README.md#settings-the-read-credential-cant-see)).

Ask Jim which it was when you can't tell; don't overwrite a dashboard
change he may have made on purpose. A stack whose secrets aren't set up
yet is skipped with a warning, not failed.
