# 0002. One Cloudflare deploy token per project, in its own environment, scoped to what it deploys

- Status: Proposed (Jim accepts it by approving its PR)
- Date: 2026-12-12
- Deciders: Jim
- Asked by: Jim, 2026-12-12: "Lets start working the action items",
  on the adversarial review's finding AR-02 (its issue file
  `iam/issues/deploy-token-per-plane.md`, from
  [PR 1487](https://github.com/jimhillr/monorepo/pull/1487)).
- Number: project-local, the second in this domain.
- Related: [iam decision 0001](0001-iam-domain.md) (least privilege,
  phase 4, pulled forward for this token),
  [secrets decision 0004](../../../secrets/docs/decisions/0004-mint-and-approve-in-pane.md)
  (declarations drive the mint), the
  [main-only production environment](../../../standards/docs/runbooks/move-deploy-token-to-production.md),
  and [deploy/issues/deploy-token-reaches-project-build-code.md](../../../deploy/issues/deploy-token-reaches-project-build-code.md)
  (the other half of AR-02: build without the token).

## Context

One token, `jimhillr-deploy` (Pages Write, Workers Scripts Write and D1
Write on the whole account), deploys every project. Each project's
`mise run deploy` runs with it in its environment, after the project's
own `build.rs`, dependencies and `mise.toml` have run in the same job.
The reviewer bot approves product-plane agent PRs with no person, so
that code may be code nobody read. One product's build can therefore
replace the secrets broker, the merger, the reviewer, sponsor or another
product, and read their secret bindings. Moving the token to the
main-only `production` environment (PR 1470) stopped branches from using
it, not projects on `main` from using each other's.

Products are separate companies (AGENTS.md), so a product should hold no
credential that reaches another product or a shared- or dev-plane
service.

## Options considered

| Option | What one project's build can reach | Cost Now / 5x / 100x |
| --- | --- | --- |
| A. Keep one shared token | Every Worker and Pages project in the account | $0 / $0 / $0 |
| B. One token per plane (dev, shared, product) | Every project of its plane: a product still reaches every other product | $0 / $0 / $0 |
| C. **One token per project, scoped to its named Workers, in its own `deploy-<project>` environment** | Its own Workers; for a Pages site, every Pages project (Cloudflare has no per-project Pages scope) | $0 / $0 / $0 |
| D. C, plus required reviewers on every deploy environment | As C, but each deploy waits for Jim | $0, and a card per deploy for Jim |

## Decision

C.

1. **One token per project.** `infra/docs/secrets.toml` declares a
   `cloudflare-deploy-<project>` credential for each top-level project
   that deploys to Cloudflare, named `jimhillr-deploy-<project>` at
   Cloudflare, with the `project`, the `workers` and `pages` it deploys,
   and an `active` switch. Infra Mint makes and rolls them like every
   other declared credential.
2. **Least scope.** A Worker gets the Workers Editor role on that Worker
   by name and on no other, never the legacy account-wide Workers Scripts
   groups. A Pages site gets Pages Write, account-wide because Cloudflare
   can't scope Pages to one project; it reaches no Worker. Nothing else
   unless its deploy reads it (pane: Access apps read, for `ACCESS_AUD`).
   No zone, D1 or account settings permission.
3. **Checked before stored.** The mint tries each new token: its own
   Workers and Pages projects must answer, and a Worker another project
   deploys must refuse it. A token that fails is deleted at once and
   nothing is stored. (Cloudflare documents scoping a token to named
   Workers but not the API's resource key for it, so this check is what
   proves the key.)
4. **Its own environment.** Each token is stored as
   `CLOUDFLARE_API_TOKEN` in the project's own GitHub environment,
   `deploy-<project>`, which the `github` stack in `infra` makes, limited
   to `main` like `production`. GitHub hands a job only the secrets of the
   environment it names, so a project's deploy job holds its own token and
   no other.
5. **The mapping is reviewed.** `chores deploy-envs` reads
   `infra/docs/secrets.toml` to name each deploy job's environment, never
   the project's own files: changing who gets which token is a credential
   change that only Jim approves.
6. **Switched on per project.** A token starts `active = false`, so the
   project keeps deploying with `production`'s shared token while Infra
   Apply makes its environment and Infra Mint makes and checks the token
   (HUM-Z3G2). A later PR turns each one on. Once every deploy uses its
   own, the shared token leaves `production` and the fallback goes
   ([iam/issues/deploy-token-retire-shared.md](../../issues/deploy-token-retire-shared.md)).

Required reviewers on the dev-plane deploy environments (option D for
`secrets` and `forge`, as the finding suggests) need the GitHub provider
bindings in `infra` regenerated with the `reviewers` block; that is
[iam/issues/deploy-environment-reviewers.md](../../issues/deploy-environment-reviewers.md).

## Consequences

- A product's build can no longer touch the broker, the merger, the
  reviewer, pane, sponsor, telemetry or another product's Worker.
- A Pages project's token can still replace another Pages site (no
  secrets live there). Moving sites to Workers static assets would let
  them be scoped too
  ([iam/issues/pages-deploys-scoped.md](../../issues/pages-deploys-scoped.md)).
- A project that deploys a new Worker adds it to its `workers` in the
  same PR; the first deploy of a brand-new Worker needs Workers Admin,
  which no project token has, so that PR says so and Jim approves a
  one-time scope.
- 13 more Cloudflare tokens and 13 GitHub environments; Infra Mint rolls
  each quarter.
- Builds still run in the same job as the deploy, with the project's own
  token; splitting them is the deploy domain's half of AR-02.

## Cost at scale

| Scale | Projects deploying | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 13 | $0 | Cloudflare account tokens (no published cap for an account this size); GitHub environments are free on a public repository | This PR, then one PR to switch tokens on and one to retire the shared token |
| 5x | 65 | $0 | Same; a quarterly mint makes 65 tokens, well within Cloudflare's 1,200 calls per 5 minutes | One declaration per new project, in its first deploy PR |
| 100x | 1,300 | $0 | Cloudflare may cap tokens per account; by then products are promoted to their own accounts (product lifecycle), which removes them from this list. A private repository needs GitHub Team for environment branch rules (forge decision 0009 weighs that) | As 5x |

## Downsides

- One file, `infra/docs/secrets.toml`, gains a block per project. It is a
  declaration owned by `infra`, so this is not a shared list of projects
  in the sense of decision 0022, but every new deploying project edits it.
- The Worker resource key is not in Cloudflare's API reference. If the
  mint's guess is wrong, the first Infra Mint run fails its check and
  stores nothing; fixing it is a one-line change in
  `infra/src/mint/cloudflare.rs`.
- The first Infra Mint run (2026-12-15,
  [run 49438673330](https://github.com/jimhillr/monorepo/actions/runs/49438673330))
  found that Cloudflare's token API doesn't yet offer a per-Worker scope:
  "Workers Editor" lists only the account scope, and the API reference
  allows account, zone, user and R2 bucket scopes only, although the
  dashboard offers "Individual Workers". The mint now skips a project token
  that names Workers, instead of widening it to every Worker, and makes the
  rest. Those projects keep the shared token until Cloudflare adds the
  scope.
- Pages stays account-wide until Pages sites move to Workers.
