# Enable Cloudflare Access browser approval on `jimhillr-secrets`

- **Kind:** one-time (keep for a rebuild)
- **Status:** done 2026-12-01
- **Time:** about 5 minutes, desktop browser
- **Cost:** $0 (Cloudflare Zero Trust Free plan, 50 seats; 1 seat used). **Note:** enabling Cloudflare Zero Trust for the first time requires putting a payment method on file with Cloudflare even on the $0 Free plan — check [cost/AGENTS.md](../../../cost/AGENTS.md) before signing up.
- **Design:** [secrets decision 0002](../decisions/0002-broker-hardening.md) option E

## What it's for

Lets agent sessions in environments without a custom secrets store (such as Antigravity) authenticate to `jimhillr-secrets` with `chores creds login`. Jim approves each session in his browser via Cloudflare Access at `/admin/approve`, issuing a 24-hour session token and a single-use rotating refresh token capped at 5 days total. Until `ACCESS_TEAM` and `ACCESS_AUD` are set, `/admin/*` fails closed (`503`).

## Why a person

Creating the first Cloudflare Zero Trust Access application and selecting Jim's identity provider / allowed email requires the Cloudflare account owner, and enabling a new authentication path on secret management is a credential change under decision 0010.

## Before you start

- Signed in to the Cloudflare dashboard (Zero Trust > Access > Applications).
- `jimhillr-secrets` deployed with the `/admin/*` and `/device/*` routes.

## Steps

1. The Access application is code: the `secrets_admin` AccessApp in [infra/src/stacks/mod.rs](../../../infra/src/stacks/mod.rs) (security rule 8; adopted on 2026-12-12 from the one first made here by hand). It protects the path `/admin` on `secrets.jimhillr.com` (and `jimhillr-secrets.jim-hill-r.workers.dev` during the transition; Access prefix-matches `/admin/*`, leaving `/device/*`, `/mint`, `/stop`, `/health` and `/version.json` untouched) and allows members of the Cloudflare account. Don't make or edit it in the dashboard; change it by PR and approve the infra apply.
2. After the apply, copy:
   - **Application Audience (AUD) Tag** from the application's **Overview / Basic Information** panel (**Access > Applications > `<app>` > Configure**).
   - Your Zero Trust **team name** (`<team>` from `<team>.cloudflareaccess.com`, shown under Zero Trust > **Settings > Custom Pages** or **Settings > General**).
3. In Cloudflare dashboard > **Workers & Pages > jimhillr-secrets > Settings > Variables and Secrets**, add these plain-text **Variables** (non-secret; `keep_vars = true` in `wrangler.toml` preserves them across deploys):
   - `ACCESS_TEAM`: your Zero Trust team name (without `.cloudflareaccess.com`).
   - `ACCESS_AUD`: the Application Audience (AUD) tag from step 2.
   - `ACCESS_EMAIL` (optional defense-in-depth): Jim's exact email address.

## Where secrets go

None. `ACCESS_TEAM`, `ACCESS_AUD`, and `ACCESS_EMAIL` are non-secret configuration variables. Session tokens and refresh tokens live only in each session's `~/.cache/jimhillr/creds/session.json` (`0600`) and are stored as SHA-256 hashes in secret management's Durable Object.

## Verify

1. Open `https://secrets.jimhillr.com/admin/sessions` in a browser: Cloudflare Access prompts for Jim's login, then secret management renders the sessions table.
2. In an Antigravity session (with `secrets.jimhillr.com` allow-listed), run `chores creds login --label antigravity`, open the printed `https://secrets.jimhillr.com/admin/approve?code=...` URL, tap **Approve session**, and verify `chores creds token github.com` mints a `jimhillr-agt` token without printing it (`chores creds token github.com >/dev/null && echo ok`).

## Undo or rotate

- To revoke one session immediately: open `https://secrets.jimhillr.com/admin/sessions` and tap **Revoke**.
- To disable browser-approved sessions entirely: remove `ACCESS_TEAM` and `ACCESS_AUD` from `jimhillr-secrets` (fails closed with `503`) and delete the Access application.
