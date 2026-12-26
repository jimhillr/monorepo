# Secrets: long-term vision and the Flux path

- Status: Accepted (decision [0001](../decisions/0001-secrets-domain.md))
- Date: 2026-11-28
- Asked by: Jim, 2026-11-28: "So using flux would require a refactor of our secret management design. Can we create a new secrets domain and just document our current stance there and consider what a long term product vision might look like?" Then: "we should redefine our secrets design with the concepts of domain, planes, and kind."
- Current stance: [stance.md](../stance.md)
- Terms: [glossary](../../../standards/docs/glossary.md) (domain, plane, kind, credential level)

## 1. Summary

Today every secret is a long-lived value copied into GitHub, and a job proves it may use one only by running in the right GitHub environment. That design can't survive several forges, and it can't run anything on Flux, where third parties hold the disks.

The vision is a **secret management**: one small Cloudflare Worker, `jimhillr-secrets`, holds the root secrets in Cloudflare Secrets Store. A dev-plane job asks it for what it needs, proving who it is with its forge's OIDC token. Secret management checks `secrets.toml` and mints a credential that lasts minutes and does one job. Roots never leave secret management.

Every secret is described by four things: the **domain** that owns it, the **plane** it serves, the **kind** of project that holds or uses it, and its **credential level**. Those four decide where it may live, who may get it, where the job may run and whether Jim must approve. They replace the ad hoc "tiers" and "classes" of the first draft.

## 2. The model

### 2.1 Domain: who owns it and who approves

- **Every secret has exactly one owning domain.** It's listed in that domain's own `secrets.toml` (no central directory, Jim 2026-11-28). The owner sets its scope and rotation. For example, infra owns the Cloudflare roots, forge owns git-host tokens, and each product owns its own runtime secrets.
- **Review domains decide approvals.** What a change or a run does puts it in one or more review domains: `change`, `cost`, `credential`, `minting`, `deletion` (new) and `risk` (end users' protection, which includes threat models). Section 4.7 maps them to who approves.

### 2.2 Plane: what it serves

Planes come from the glossary: the **dev plane** (how we build, check, deploy and guard), the **shared plane** (what many products reuse) and the **product plane** (each product, run as its own company). Jim's rules for planes shape secrets directly:

| Rule (Jim, 2026-11-28) | What it means for secrets |
| --- | --- |
| "Dev-plane services should never ever be called by shared-plane services or product-plane services." | Secret management is a dev-plane service, so **no product or shared service ever calls it at runtime.** It serves only dev-plane callers: CI jobs, deploy, Infra Mint and agent sessions. Deploy may mint a credential to change a product's resources, because the dev plane acts on the product plane, never the reverse. |
| "Ensure that product-plane is as independent as possible." | **Each product's runtime secrets are its own.** No secret is shared between two products. Deploy credentials are minted per product and scoped to that product's resources only. Later, each product can have its own free Cloudflare account, so a leak in one can't reach another (section 7). |
| "Only ever have a shared-plane service if there are good engineering reasons such as cost, risk, or performance. We should have a bias for libraries in the shared-plane." | **Fewer shared services means fewer shared secrets.** A shared-plane service holds only its own runtime secrets, and each product calls it with its own product-scoped credential, so one product can't act as another (decision 0021's tenant scoping). |

### 2.3 Kind: what it is

| Kind | Holds secrets? | How |
| --- | --- | --- |
| **service** (runs somewhere) | Only its own runtime secrets | As its own Worker secrets, or a Secrets Store binding scoped to it. Listed in its owning domain's `secrets.toml`, with rotation. Never another service's secret. |
| **library** (code others import) | **Never** | It takes credentials from its caller. No default keys, no keys in tests beyond fakes, no secret in its published package. SEC-001 scans it like everything else. |
| **tooling** (run by hand or by CI) | **Never stored** | It gets credentials when it runs: from secret management through `chores creds` in CI and agent sessions, or from Jim's own shell when he runs it by hand. |

So secret management itself is a dev-plane service. `chores creds` is dev-plane tooling. `auth_sdk` is a shared-plane library and holds nothing. `feedback` ships shared-plane crates that run inside each product's own Worker and database (decision 0020). A product's Worker is a product-plane service with its own secrets.

### 2.4 Credential level: how much a credential can do

These used to be called "tiers". They're now **credential levels**, so they don't clash with planes:

| Level | Can | Example |
| --- | --- | --- |
| `none` | Nothing secret | Merge checks, builds, tests |
| `read` | Read config, state or billing | Infra plan and drift reads, billing reads, scans with an API token |
| `write` | Change resources without changing access | App deploys, infra apply of added resources, agents pushing `claude/*` branches |
| `credential` | Grant, widen or remove access | Tokens, roles, Access policies, Auth0 grants, rulesets |
| `minting` | Make other credentials | Secret management's roots, Infra Mint, bootstrap credentials |

### 2.5 How the four combine

Each `secrets.toml` entry names all four. Secret management refuses anything the combination doesn't allow:

```toml
[[secret]]
name = "cloudflare-infra-read"
domain = "infra"                 # owning domain
plane = "dev"                    # the plane of the callers that may ask
level = "read"                   # none | read | write | credential | minting
root = "CLOUDFLARE_ROUTINE_ROOT" # what secret management mints from (4.6)
callers = ["main", "mr"]         # refs that may ask
ttl = "15m"
shared-compute = true            # may it run on Flux? (section 5)
rotation = "auto"                # matches secret-rotation.md
```

`chores secrets check` fails if:

- a workflow reads a name that isn't listed, or a listed name has no rotation row
- a `library` project lists any secret, or a `tooling` project lists a stored one
- a product-plane or shared-plane service lists secret management as a caller or a dependency
- one product's secret names another product's resource
- `shared-compute = true` on anything above `read` (Jim, 2026-11-28)
- a `credential` or `minting` secret has callers other than secret management's passkey flow

## 3. What we need

1. **No long-lived secret on any runner**, forge or Flux. Runners get minted credentials only.
2. **Same process on every forge** (forge decision 0001). GitHub, GitLab and Forgejo jobs ask secret management the same way.
3. **Jim's second approval survives leaving GitHub** (decision 0010). It can't depend on a setting in repo code or a forge an agent can change.
4. **Rules 1 to 13 of [stance.md](../stance.md) still hold.** Nothing in git or state. Fewer copies.
5. **Planes stay apart.** The dev plane is never called by the other two, and products share no secrets.
6. **Cloudflare first, never Azure or AWS** (Jim, 2026-11-28). Free plans only unless Jim approves a cost.
7. **A path to Flux now and to our own hardware later** (forge decision 0002).

### Options considered

| Option | What it is | Verdict |
| --- | --- | --- |
| A. Keep today's design, copy secrets to each forge | GitHub environments, GitLab protected variables, Forgejo secrets | Rejected as the end state. Three copies of every token, and GitLab Free can't gate credential runs. It's what we do until phase 2. |
| B. Secret management on Cloudflare Workers with Secrets Store | Our dev-plane Worker verifies OIDC and mints short-lived vendor credentials. Roots in Secrets Store. | **Recommended.** $0, works the same on every forge, on our preferred host, and it's forge phase 4's OIDC token exchange. |
| C. Secret management with roots in per-Worker secrets | Same, but roots as secret management Worker's own secrets | Fallback if Secrets Store's beta limits bite. Simpler, but roots are tied to one Worker and audit is thinner. |
| D. A hosted secrets manager (Infisical, Doppler, HashiCorp Vault/HCP, 1Password) | A vendor holds roots and hands out dynamic secrets | Rejected for now. A new vendor holding every root, most need paid plans for dynamic secrets and OIDC, and it moves the single point of failure rather than removing it. Self-hosted OpenBao is the [long-term alternative](#7-later) once we own hardware. |
| E. SOPS or age-encrypted files in git | Values in git, encrypted | Rejected. Breaks rule 1, "even encrypted". |
| F. Confidential computing on Flux | Release secrets only to an attested enclave (AMD SEV-SNP, Intel TDX) on a FluxNode | Not available as far as we found: FluxCloud doesn't advertise attested enclaves. Kept on the watch list for section 5. |

## 4. Secret management

### 4.1 Flow

1. A dev-plane job starts on any forge. It asks its forge for an OIDC ID token with audience `jimhillr-secrets` (GitHub `id-token: write`, GitLab `id_tokens:`). It holds no other secret.
2. It calls `POST /mint` with that token and the secret names it wants.
3. Secret management verifies the token's signature against the forge's published keys, then the issuer, audience, expiry, `ref` (main, or an MR for read-level plans), project path and whether the ref is protected.
4. It looks up each name in the signed `secrets.toml` bundle (4.7): owning domain, plane, level, callers, lifetime, whether it may run on shared compute.
5. It mints and returns a scoped, short-lived credential (4.3). It logs the caller, job, names, level and compute to D1, never the value.
6. The job uses it and exits. The credential expires on its own.

Forgejo Actions: whether it issues OIDC ID tokens is unknown (forge thread, 2026-11-28). The per-host OIDC claims conformance case checks it. Until it passes on a real Forgejo, the gate (forge phase 2) signs a per-job token secret management trusts instead.

### 4.2 Where `secrets.toml` lives

In the owning domain's project, next to its `docs/project.toml`, for example `infra/secrets.toml` and `forge/secrets.toml`. A product lists only its own runtime secrets in its own file. Secret management reads only a bundle of all of them that Jim has signed (4.7).

### 4.3 What secret management can mint

| Vendor | How | Lifetime | Notes |
| --- | --- | --- | --- |
| Cloudflare | Create an API token through the API from a root, with `expires_on` and the exact permission groups and resources | 15 minutes, deleted after | Tokens can be bound to client IP ranges. That helps on Cloudflare compute, not on Flux, where the node owner controls the IP. |
| GitHub | GitHub App installation token, limited to listed repos and permissions | 1 hour (GitHub's maximum) | Already how the infra Apps work |
| GitLab | Project access token with an expiry, through the API | 1 day (GitLab's minimum is a date) | Revoked at job end. Weaker than the others. |
| Auth0 | Client-credentials access token, from a client secret secret management holds | Set per API, 15 minutes for ours | The client secret itself never leaves |
| `tofu_state` | A signed, short-lived token instead of a password. `tofu_state` verifies it through a service binding. | Lease length | Fits deploy's fencing token. Both are dev-plane services, so the call is allowed. |
| Vendors with only static keys (PostHog, RapidAPI, Android keystore) | Can't mint. The job runs only on Cloudflare compute, or secret management proxies the call. | n/a | Listed `shared-compute = false` |

### 4.4 The `credential` and `minting` levels and Jim's approval

A `credential` or `minting` level mint needs a fresh approval record from Jim: a passkey (WebAuthn) tap on pane's approve page, signed and checked by secret management, bound to the run's commit SHA or plan hash and expiring in 30 minutes. Agents can't make one, because they don't hold Jim's passkey, and no repo change can skip it, because the check is in the deployed secret management service and changing secret management is itself a `minting` change. This replaces the `infra-credentials` environment and lets Infra Mint leave GitHub (stance rule 11). Infra Mint then writes roots into Secrets Store instead of GitHub secrets.

### 4.5 Where roots live

Cloudflare Secrets Store (open beta): account-level secrets, values write-only once saved, bound to Workers, with access roles and audit logs. Limits in its docs today: one store per account and 100 secrets per account. Our roots are about 15, so that's plenty. Only secret management binds to the roots. Product-plane and shared-plane services keep their own runtime secrets as their own Worker secrets, so they don't count and never share secret management's store bindings. If the beta changes terms, option C is a same-day fallback.

### 4.6 What changes for Infra Mint

Today Infra Mint makes about 15 long-lived tokens and passwords, stores each in GitHub, and remakes them every quarter. With secret management:

- **Most minted secrets stop existing as stored values.** `read` and `write` level tokens are minted per job and expire in minutes, so a leak is open for 15 minutes instead of up to 180 days. Infra Mint only manages the roots.
- **Quarterly rotation shrinks to the roots.** There's nothing stored to rotate for the per-job tokens.
- **Minting no longer needs GitHub.** The approval is Jim's passkey record, not a GitHub environment, so a suspension doesn't stop rotation or deploys.
- **Every mint is logged** with caller, job, level and expiry.

One thing gets worse unless we design around it. Today the most powerful credential, the Cloudflare token that can make other tokens, is used only on runs Jim approves. A secret management service that mints for routine jobs has to use a token-making root all the time. So secret management holds **two roots**:

1. A **routine root**, used without Jim, that may only make `read` and `write` level tokens with the permission groups `secrets.toml` lists. Check in phase 1 whether Cloudflare lets a token-making token be limited this way. If it can't, routine mints go through a second Cloudflare account that holds only the resources those jobs touch.
2. A **credential root**, used only when a fresh passkey record from Jim is present, for `credential` and `minting` level work.

Auth0 client secrets and the GitHub App keys stay long-lived roots, because those vendors mint short tokens from them rather than letting us mint new secrets.

### 4.7 Keeping Jim in control of routine minting

**What gets worse.** Today the token-making root sits unused in `infra-credentials` until Jim approves a run. To misuse it, someone needs both a way into GitHub and Jim's tap. A secret management service keeps its routine root live in a Worker, and it mints without a person. So anyone who can make secret management say yes gets tokens without Jim. There are four ways that could happen:

1. Someone changes secret management's code so its checks are looser.
2. Someone widens `secrets.toml` so a caller gets more scope, a higher level, a longer life or a new name.
3. A forge job that shouldn't get a token does: a confused OIDC claim, a fork's MR, or a bad push to main on one forge.
4. A secrets bug mints a broader token than the policy says.

**How human approval covers each one.** Jim approves what secret management may do, once, instead of approving every routine run.

| Way in | Protection |
| --- | --- |
| 1. Secret management code | Deploying secret management needs the credential root, so it needs a fresh passkey record from Jim bound to that commit. No agent, forge or CI run can deploy it. |
| 2. Policy | Secret management doesn't read `secrets.toml` from main. It loads only a bundle whose hash Jim signed with his passkey. A merged change does nothing until Jim signs it, and pane shows the diff of what the signature grants. |
| 3. Wrong caller | `write` level tokens aren't given to forge jobs at all. Only deploy's own Workflows get them, through a service binding inside the dev plane. Forge OIDC gets `read` only, and MR jobs get `read` for plans only. Agent sessions get the narrow agent `write` scope in 4.8. |
| 4. Secret management bug | The routine root's own permissions at Cloudflare set a hard ceiling: it can't make a `credential` level token whatever secret management does. Rotating or widening the routine root needs the credential root, so Jim. |

**Passkey approval records.** Jim's device signs (WebAuthn) a record naming the action, the commit SHA or plan or policy hash, a single-use nonce and a 30-minute expiry. Secret management keeps only Jim's public key. Agents can't make a record, and pane only shows the request: the signature comes from Jim's device. Changing the registered key needs the old passkey. If Jim loses it, he recovers in the Cloudflare dashboard (break-glass).

**Watching between approvals.** Secret management pages Jim (observability domain) on a new caller, a mint rate above the usual, a refused `credential` or `minting` request, or a policy hash it doesn't recognize. Jim can stop all routine minting at once by revoking the routine root in the Cloudflare dashboard.

**Which runs need Jim (Jim, 2026-11-28).** "I want to approve any change that involves risk concerns. Any change that would allow privledge escalation or deletion or scary risky things. Regular updates like new deploys or new pages I don't want to approve." And: "Maybe infra approvals can be based on a combination of the tier and domain matrix." <!-- spellchecker:disable-line -->

Decision 0019 already has that matrix for PR reviews, in `standards/reviewers.toml`. With planes, its columns are the three planes. Runs use the same file, with a second value in each cell for the moment of apply:

- **Plane** comes from the resource's project, read from its `docs/project.toml`.
- **Review domain** comes from what the plan does to that resource. Secret management's classifier maps each change: a grant or wider scope is `credential`, anything that can mint is `minting`, a delete or replace (and a rollback barrier) is `deletion`, a change to auth, headers, CSP or retention is `risk`, turning on something paid is `cost`, and anything else is `change`.
- **Each cell says `auto` or a role** for the run. Secret management mints when every touched cell is `auto`, and otherwise waits for a passkey record from someone who holds each role named.

Proposed run column:

| Review domain at apply time | Dev plane | Shared plane | Product plane |
| --- | --- | --- | --- |
| `change` (new versions, added resources, updates that add no access) | auto | auto | auto |
| `cost` (something paid turns on) | Jim | Jim | Jim |
| `credential` (grants, widens or removes access) | Jim, plus the PR approval (decision 0010) | same | same |
| `minting` | Jim, plus the PR approval | not applicable | not applicable |
| `deletion` (delete or replace, rollback barriers) | Jim | Jim | Jim, except temporary resources the system made itself (Pages previews after 14 days, branches of closed MRs) |
| `risk` (end users' protection) | Jim | Jim | Jim |
| A new shared-plane service | n/a | Jim, with the engineering reason (cost, risk or performance) | n/a |

The last row follows Jim's rule that shared-plane services are the exception. The PR column stays as decision 0019 has it. Adding the run column, the `deletion` domain and the plane columns changes decision 0019, so it goes in a follow-up standards MR once this one is accepted. Secret management reads only a copy of `reviewers.toml` that Jim signed, the same way as `secrets.toml`.

**How it's enforced.** A routine apply token can't tell create from delete: Cloudflare's Edit permissions allow both. So the check is on the plan, before any token exists:

1. Deploy's compute runs `tofu plan` and saves the plan.
2. It asks secret management for an apply token, sending the saved plan.
3. Secret management classifies the plan itself, with a built-in list of action types (delete, replace) and resource types that grant access. It also reads `infra guard --report` (IAC-001 and IAC-005). If either one touches a cell that isn't `auto`, secret management mints only with a passkey record for that plan's hash.
4. The token it mints is tied to that plan's hash, scoped to the resources the plan touches (so one product's apply can't reach another product), and lasts 15 minutes. The apply step uses that exact saved plan.

Secret management's own list is the second key. A PR that weakens `guard.rs` still can't get a deletion past secret management, and changing secret management's list is a change to secret management, which needs Jim. pane shows each request in plain words, for example "deletes D1 database `cookbook-prod`" or "gives token `jimhillr-deploy` DNS edit", with the plan diff underneath.

**What's left.** During those 15 minutes, a routine token could in principle delete something if the apply step itself were compromised. Deploy compute runs only main's code, and the token is scoped to the resources the plan touches, which keeps that small.

### 4.8 Agent sessions' credentials

Jim, 2026-11-28: "can that broker also help with these claude environment variables, so we don't have humans rotating tokens into an insecure env variable in claude?"

Agent sessions are dev-plane callers using tooling, so they never store a credential.

**Today.** Jim makes a GitLab token (`GITLAB_MONOREPO_TOKEN`, `GITLAB_FORGE_SANDBOX_TOKEN`) and pastes it into the Claude cloud environment as a variable. Every process in every session can read it. It lives for weeks or months, it can end up in logs (on 2026-11-28 git printed one in a push message, because it was in the remote URL), and only Jim can rotate it.

**With secret management.** Sessions hold one thing, `JIMHILLR_AGENT_KEY`, that opens nothing at any vendor on its own. Everything else is minted when it's needed:

1. **Git and API calls go through a helper.** `chores creds` is git's credential helper and the source for API calls. It swaps the agent key at secret management for a token that lasts 1 hour. Tokens never go in a remote URL or on a command line, so git can't print them.
2. **Agents get a narrow `write` scope.** It can push `claude/*` branches, open and update MRs, and read. It can't merge, change settings, touch protected branches or mint anything. Secret management enforces Jim's write budgets (20 new MRs a day, 30 on GitLab, and 150 writes an hour per account) before minting.
3. **Once the gate is live (forge phase 2), agents never hold a forge token at all.** Secret management mints a 1-hour gate token. The gate makes the GitLab, GitHub or Forgejo call with its own forge credentials. Until then, secret management mints GitLab project tokens directly, which GitLab can't make shorter than a day, so the helper revokes each one when the session's job ends.
4. **A leaked agent key does little and stops fast.** It mints only the agent scope, within budget, and every mint is logged. Secret management pages Jim on use from an unusual network or above the usual rate. Revoking it is one secrets call, with no vendor visit. Jim still puts a new key in the environment by hand, but only after a leak or once a year, not every time a vendor token expires.
5. **Better still, when the platform allows it.** If a claude.ai connector for a host exists, its sign-in is held and renewed by the platform, so no variable is needed. If Claude cloud environments later offer a secret store or a workload identity token, secret management trusts that instead and the agent key goes too.

Secret management's GitLab root, which can create project tokens, needs the Maintainer role. It lives only in Secrets Store as a `minting` level root, so changing it needs Jim's passkey.

## 5. Running jobs that need secrets on Flux

The refactor Jim named. On Flux, the node operator controls the disk, memory and network. Assume anything a job holds there can be copied. So whether a job may run on Flux depends on its credential level and scope:

| Credential level | Example jobs | On Flux? |
| --- | --- | --- |
| `none` | Merge checks, builds, tests, lint, evals without vendor calls | **Yes, today** (forge decision 0002) |
| `read`, 15 minutes | Dependency and CVE scans with an API token, infra drift read, billing reads | **Yes, after secrets phase 2** (Jim, 2026-11-28). A copy reads our config for at most 15 minutes. |
| `write`, one resource, 15 minutes | Preview deploys of one Pages project, uploading artifacts to one R2 prefix | **No** (Jim, 2026-11-28). A copy could replace one preview for 15 minutes. |
| `write`, production | Production deploys, `tofu apply`, DNS | **No.** Cloudflare compute now, our own nodes later. |
| `credential`, `minting`, roots | Infra Mint, secret management itself, the state passphrase | **Never** on disks we don't control |

Planes don't change this table: it applies to a product's jobs exactly as to the dev plane's. Because products are independent, a product's Flux job only ever gets credentials scoped to that product.

**tofu on shared compute (the deploy domain's ask).** `tofu plan` needs the state passphrase today, because OpenTofu encrypts state on the client. The passphrase is long-lived and decrypts all state, so even a read-only plan counts as holding a root while client-side encryption stays. The fix is to move encryption into `tofu_state`: it encrypts at rest with a key in Secrets Store, and a runner gets only a secrets-minted, lease-bound `read` token to fetch plaintext state. State holds no secret values (rule 1), so a plan job becomes plain `read` and could run on Flux. `tofu apply` stays production `write`. This needs its own decision with the infra and deploy owners, because it changes decision 0009's encryption.

**Confidential computing.** If Flux, or any shared host, later offers attested enclaves, secret management can release `write` credentials only to a job that proves it's our image in an enclave. That's the one route that would let production writes run on someone else's hardware. It's on the watch list, not the plan.

## 6. Product vision

Secret management is a dev-plane service, not a product. Jim asked what a long-term vision could look like, so here it is as a product would see it.

- **For us:** "Run any job anywhere." Compute is picked for cost and speed, not for where the tokens are. Leaks are contained in minutes. Jim taps a passkey only for the cells he chose, and never pastes a token.
- **For others, later:** secret management's core could become a shared-plane-style open-source library: OIDC in from any forge, short-lived vendor credentials out, a `secrets.toml` policy file with domain, plane, kind and level, an audit log and passkey approvals. Others would run their own copy. We'd never offer it as a service others call, since that would be a dev-plane service called from outside. We think a Worker-sized secret management service on a free plan fills a gap, but we haven't checked the market. If it earns its keep for us, it could follow the royalty project's open-source path. Not before phase 3 proves it.
- **Ten years:** secret management runs on our own Oxide nodes through Flux as well as on Cloudflare, so no single vendor holds every root.

## 7. Later

- **A Cloudflare account per product.** Products run as separate companies. Giving each its own free account means a product's runtime secrets, deploy tokens and audit logs are separate at the vendor, not just by scope. Secret management holds one routine root per account. It costs $0, but it's more roots to rotate, so it waits until secret management rotates roots by itself.
- **Our own hardware.** Once we run our own FluxNodes on Oxide racks, we control the disks, so production `write` and roots can run there. The root store can be replicated to self-hosted OpenBao on our own nodes, with Cloudflare Secrets Store as the second copy, removing the last single vendor.

## 8. Choices for Jim

1. **Accept the secrets domain** (decision 0001) with secret management on Cloudflare Workers and Secrets Store. Jim accepted it, 2026-11-28 19:55 UTC.
2. **Which credential levels may run on Flux once secret management exists.** Jim chose `none` and 15-minute `read` only (decision card, 2026-11-28 19:55 UTC). Scoped `write` stays off Flux, and would need a new decision.
3. **Move state encryption into `tofu_state`** so tofu plans can run on shared compute. Recommended as a separate decision with infra and deploy, not part of this one.

## 9. Phases

The [roadmap](../roadmap.md) has dates and gates. Issues are in [docs/issues](../issues).

## 10. Cost at scale

Projects now: 27 (2026-11-28). Secret management calls: about 1 per job that needs a secret. Our estimate is about 40 such jobs a day today, from the forge inventory's scheduled and main-branch jobs.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 27 | $0: Workers Free, D1 Free, Secrets Store (beta, no charge listed) | Secrets Store 15 of 100 secrets (15%). Workers requests about 40 of 100,000 a day. | About 6 PRs for phases 0 to 2, then near $0 |
| 5x | 135 | $0 | Secrets Store about 25 of 100. Requests about 200 a day. | Each new project adds lines to its `secrets.toml` |
| 100x | 2,700 | $0 | Requests about 4,000 a day (4%). Roots stay about 30, because projects share roots and mint per job (or one routine root per product account, section 7, which would need one store per account). Audit rows about 120,000 a month, so 90-day D1 retention keeps it under 5 GB. | Same. Product and shared services' runtime secrets stay their own Worker secrets, outside Secrets Store. |

## 11. Downsides

- **Secret management becomes a single point of failure for every dev-plane job that needs a secret.** If it's down, deploys and plans stop. Products keep running, because no product calls it. Mitigation: it's a tiny Worker on Cloudflare's network, and the break-glass runbook keeps one Jim-held Cloudflare token for emergencies.
- **A secrets bug is a credential bug.** Changes to it are `minting` changes under decision 0010, with conformance cases for every refusal.
- **Secrets Store is beta.** Limits or pricing could change. Option C is the fallback.
- **OIDC claim mistakes are easy.** A loose `sub` or `ref` match could let a fork's job mint. The conformance suite tests each forge's claims, and MR jobs get `read` only.
- **GitLab tokens can't be minted shorter than a day.** GitLab jobs get those only from Cloudflare compute.
- **`read` on Flux still hands a node operator 15 minutes of read access to our config.** That's the price of using shared compute for those jobs, and it's why section 8 asks Jim.
