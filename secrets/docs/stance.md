# Our current stance on secrets

As of 2026-12-02. This page gathers rules that already exist. It adds none; the long-term vision is in [2026-11-secrets-vision.md](plans/2026-11-secrets-vision.md) and the Zero-Trust dev-plane & Claude migration plan is in [2026-12-zero-trust-dev-plane.md](plans/2026-12-zero-trust-dev-plane.md). Where this page and a source differ, the source wins until this page is fixed.

## The rules

| # | Rule | Source |
| --- | --- | --- |
| 1 | **No secret value in git or OpenTofu state, ever, even encrypted.** gitleaks (SEC-001) runs in hooks, PR CI and weekly over history. The plan guard IAC-002 fails any plan that would put a sensitive value in state. | Jim, 2026-11-26. AGENTS.md "No secrets in git or state", [security.md](../../standards/docs/security.md) |
| 2 | **OpenTofu never makes or copies a secret.** A workflow, Infra Mint, mints vendor tokens and passwords and pipes each value straight into a GitHub secret. No person sees it. | [Decision 0011](../../standards/docs/decisions/0011-mint-secrets-by-workflow.md) |
| 3 | **A person makes only the bootstrap credentials**: an Auth0 M2M app, a Cloudflare token with only Account API Tokens: Edit, and the infra GitHub App (an App, not a PAT). They live only in `infra-credentials`. | Decision 0011, [infra-credentials-environment.md](../../standards/docs/runbooks/infra-credentials-environment.md) |
| 4 | **Credential changes need a second approval agents can't bypass**: Jim's PR approval plus his approval of the run in the `infra-credentials` environment. Agents never approve a `credential-change` PR, never put a credential-capable token anywhere but that environment, and never ask for one. Credential changes and infra mint are Jim-only. | [Decision 0010](../../standards/docs/decisions/0010-credential-second-approval.md), IAC-005, decision 0019 |
| 5 | **Narrowest scope that works.** Read credentials are repository secrets because PR plans use them. Anything that can change a vendor lives only in `infra`. Tokens are split per credential level (read, apply, credentials), so a misclassified plan fails at the vendor. | Decision 0011, security.md rule 4 |
| 6 | **Secrets reach only jobs that never run PR code.** Workflow permissions are read-only by default. On GitLab, every secret is a protected variable, hidden from MR pipelines (forge conformance case 10). | security.md rule 5, SEC-005, forge inventory section 3 |
| 7 | **Every long-lived secret has a rotation cadence and owner.** Minted ones rotate quarterly through Infra Mint and expire after 180 days, so a missed rotation fails closed. A new secret adds its row in the PR that introduces it. | [secret-rotation.md](../../standards/docs/secret-rotation.md) |
| 8 | **Tokens are env vars, never printed.** Agents read a token from the environment by name, never echo it, never pass it on a command line, never write it to a file or memory. | AGENTS.md, standing agent practice |
| 9 | **No production secrets on Flux.** FluxNodes are run by third parties on their own disks. Flux runs only our own code with no deploy or infra secrets: merge checks, and Forgejo holding just the gate's agent token and webhook secrets. | [forge decision 0002](../../forge/docs/decisions/0002-hosting-direction-flux-oxide.md) |
| 10 | **Fewer copies, not more.** Deploy and infra tokens move off every forge into the deploy domain's own Worker secrets. GitLab doesn't get Cloudflare tokens as a stopgap. | deploy decision 0001 (GitLab MR !17), deploy plan section 7 |
| 11 | **Credential jobs stay on GitHub for now.** `infra-mint` and the credential level of `infra-apply` stay GitHub-only behind `infra-credentials` until forge phase 4's OIDC token exchange, because GitLab Free has no protected environments with required approvers. | Jim, 2026-11-28, forge inventory question 2 |
| 12 | **Hand-made settings are listed by name only** in `standards/settings.toml`, never with a value. | AGENTS.md "Settings made by hand" |
| 13 | **Agents' own tokens** (git-host tokens in the Claude cloud environment) move to a dedicated environment's secret store when one is offered. Agents never put a token in a git remote URL, because git can print it; they use a credential helper that reads the variable. | done by the jimhillr environment and secret management ([jimhillr-environment.md](../../forge/docs/runbooks/jimhillr-environment.md)); forge human task `rotate-gitlab-monorepo-token.md` (MR !21) |
| 14 | **Zero-Trust first for the dev plane; minimum managed secrets.** Every deployed dev-plane endpoint sits behind Cloudflare Access by default (with Workers verifying `Cf-Access-Jwt-Assertion` and failing closed `503` when unconfigured, and only explicit minimal bypasses for status/version, device-flow, verified webhook HMAC, or verified CI OIDC routes). Prefer Service Bindings, Access human sign-in, CI OIDC, and browser-approved short-lived sessions (`chores creds login`) over static API keys or Basic Auth passwords. | Jim, 2026-12-02, [2026-12-zero-trust-dev-plane.md](plans/2026-12-zero-trust-dev-plane.md), [browser-approval.md](runbooks/browser-approval.md) |
| 15 | **A key lives only in its target secret.** A person creates a key and pastes it straight into the one secret its job reads, in one sitting, and keeps no other copy (no password manager, note or chat). Lost means rotate, so every key must be easy to rotate. Keys that seal data are the exception: only where a vendor's encryption isn't enough, rebuildable or archived first, never replaced by Infra Mint ([decision 0005](decisions/0005-own-keys-only-where-needed.md)). | Jim, 2026-12-07, [secrets/AGENTS.md](../AGENTS.md) |
| 16 | **One key per workload, named after it at the vendor.** Every vendor key or token has exactly one user, a workload, and is named at the vendor with that workload's resource ID (or its current name until it has one). A replaced workload gets a new key and the old one is revoked. The inventory gives each key's vendor name and its one user. | Jim, 2026-12-22, [decision 0006](decisions/0006-one-key-per-workload-named-after-it.md) |

## Terms

The plan describes every secret by its owning **domain**, the **plane** it serves (dev, shared, product), the **kind** of project (service, library, tooling) and its **credential level** (`none`, `read`, `write`, `credential`, `minting`). Today's rules above predate those words, and the plan's [section 2](plans/2026-11-secrets-vision.md#2-the-model) maps them. Two already hold today: no library holds a secret, and each product's runtime secrets are its own Worker secrets.

## Where secrets are today

There are 25 secret names and 4 non-secret variables ([forge inventory section 3](../../forge/docs/plans/inventory.md)). All values live in GitHub, which is suspended, so none of them can be read or rotated right now.

| Holder | What it holds | Who can read it |
| --- | --- | --- |
| GitHub repository secrets | Read tokens (Cloudflare, Auth0, GitHub App key), state passphrase and read password, Android keystore | Any workflow run on main or a same-repo branch that doesn't run PR code |
| GitHub `production` environment | `CLOUDFLARE_API_TOKEN` for deploys | Jobs in `production`, on main only |
| GitHub `infra` environment | Apply tokens, billing read tokens, state write password, `CLOUDFLARE_API_TOKEN` for the state Worker's deploy | Jobs in `infra`, on main |
| GitHub `infra-credentials` environment | The three bootstrap credentials | Runs Jim approves, on main |
| Worker secrets | `tofu_state` passwords, each app's own runtime secrets | The Worker at runtime |
| Claude cloud environment | Git-host tokens such as `GITLAB_MONOREPO_TOKEN` | Agent sessions, as env vars |
| Jim's shell | `RAPIDAPI_KEY` (homer) | Jim |

## Who makes what

- Bootstrap credentials: Jim, by the runbooks named in rule 3.
- Everything Infra Mint can make: Infra Mint, approved by Jim.
- Tokens a vendor only lets a person make (GitHub billing read, the reviewer token, PostHog keys, RapidAPI): Jim, each with a runbook and a settings check that reminds him.

## Known gaps

These are already known. The plan says which phase closes each.

- **One vendor holds every value.** The GitHub suspension shows it: no rotation and no deploys until it's back.
- **Read secrets are on every forge runner** that runs plans, which is what case 10 strains to check.
- **The state passphrase never rotates**, because changing it needs state re-encrypted first (`infra/issues/iac-rotate-state-passphrase.md`). Anyone holding it can read all state, which holds config but no secret values.
- **Long-lived tokens are the norm.** Minted Cloudflare tokens live 180 days. A leak is open until the next rotation.
- **The second approval is a GitHub setting.** Any move off GitHub has to bring an equal approval with it, which is why credential jobs can't move yet.
- **Agent tokens are long-lived and pasted by hand** into the Claude cloud environment, and one leaked into a session log on 2026-11-28 (plan 4.8).
- **Flux can't run anything that needs a secret.** That blocks the deploy domain's wish to run tofu with infra tokens on shared compute.
