# 0001. A secrets domain, with a broker on Cloudflare

- Status: Accepted (Jim, decision card, 2026-11-28 19:55 UTC: "Accept the broker plan")
- Date: 2026-11-28
- Deciders: Jim
- Asked by: Jim, 2026-11-28: "Can we create a new secrets domain and just document our current stance there and consider what a long term product vision might look like?"
- Number: project-local, like forge/docs/decisions.
- Related: repo decisions 0009 (state backend), 0010 (credential second approval), 0011 (mint by workflow); forge 0001 (provider-agnostic processes, the phase 4 OIDC broker) and 0002 (no production secrets on Flux); deploy 0001 (deploy tokens off forges).

## Context

Secrets rules live in AGENTS.md, three repo decisions, the rotation table and forge's inventory, and they all assume GitHub environments hold the values ([stance.md](../stance.md)). On 2026-11-28 three things broke that: GitHub suspended our machine account, so no secret can be read or rotated; forge chose Flux for shared compute, where third parties hold the disks; and the deploy domain wants its own compute, including tofu with infra tokens. Using Flux for anything that needs a secret means redesigning how jobs get secrets.

## Decision

1. **A new dev-plane project, `secrets/`, owns the rules** for every secret our automation uses. [stance.md](../stance.md) is the single list of current rules. Other domains link to it rather than restate it. AGENTS.md keeps its short rules and points here.
2. **The end state is a broker** (option B in the [plan](../plans/2026-11-secrets-vision.md#options-considered)): `jimhillr-secrets`, a dev-plane service: a Cloudflare Worker on the Free plan. Roots live in Cloudflare Secrets Store. Jobs prove who they are with their forge's OIDC token and get credentials that last minutes. This is forge phase 4's OIDC broker, built here.
3. **Every secret is described by domain, plane, kind and credential level** (plan section 2, Jim 2026-11-28). Its owning domain lists it in that domain's `secrets.toml` with its plane, credential level (`none`, `read`, `write`, `credential`, `minting`), callers, lifetime, rotation and whether it may run on shared compute. Never a value. Libraries hold no secrets, tooling stores none, and a service holds only its own runtime secrets. No product-plane or shared-plane service ever calls the broker, and no secret is shared between products.
4. **Credential level decides where a job may run** (plan section 5). Flux may run `none` jobs now and 15-minute `read` jobs once the broker is live (Jim chose this on 2026-11-28; scoped `write` stays off Flux). Production `write`, `credential` and `minting` never run on disks we don't control.
5. **Jim's credential approval moves to a passkey record the broker checks** (plan 4.4), so credential jobs can leave GitHub without losing the second approval. Jim approves by what a run does (Jim, 2026-11-28): granting or widening access, deleting or replacing anything, changes touching end users' protection, rollback barriers and broker changes need his passkey. New deploys, new pages and other added resources don't. The cells come from decision 0019's matrix, with planes as columns and review domains as rows, plus a run value per cell (plan 4.7). The broker checks each saved plan itself before minting.
6. **Every rule in stance.md stays.** This decision adds no new place a secret may be stored except Secrets Store, and only once phase 2 is approved as a credential change.

## Consequences

- Forge phase 4's broker issue moves here. Forge keeps the OIDC claims conformance cases for each host.
- The deploy domain gets its tokens from the broker in phase 3 instead of holding them in its own Worker secrets. Until then, its plan (deploy tokens in `jimhillr-deploy` Worker secrets) stands.
- tofu with infra tokens can't run on Flux under this decision. A tofu plan could, after a separate decision moves state encryption into `tofu_state` (plan section 5).
- Every move of a real secret (phase 2 onward) is a credential change Jim approves under decision 0010.

## Cost at scale

$0 a month now, at 5x and at 100x, on Workers Free, D1 Free and Secrets Store. The tightest limit is Secrets Store's 100 secrets an account, and we'd use about 15 now and 30 at 100x. The table is in [plan section 10](../plans/2026-11-secrets-vision.md#10-cost-at-scale).

## Downsides

See [plan section 11](../plans/2026-11-secrets-vision.md#11-downsides). The main ones: the broker is a single point of failure for every job that needs a secret, and Secrets Store is still in beta.
