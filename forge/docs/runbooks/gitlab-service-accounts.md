# Make the three GitLab service accounts

- **Kind:** one-time, then each token renews on its expiry (agt every 30 days until secret management mints it, gate every 365 days)
- **Status:** open ([task](../issues/human/gitlab-service-accounts.md))
- **Time:** about 10 minutes, desktop browser
- **Cost:** $0 (GitLab Free: service accounts use no seat, 3 of the 100 allowed; the Worker secret is on Workers Free)
- **Design:** [forge decision 0005](../decisions/0005-machine-identities.md), [plan section 2.2](../plans/2026-11-machine-identities.md#22-gitlabcom-three-project-service-accounts)

## What it's for

Agents and the gate stop writing as the `monorepo-agent` token bot and get the same names they'll have on every forge: `jimhillr-agt` writes code, `jimhillr-gate` merges. The reviewer account comes later, when the reviewer is built.

## Why a person

Only the project's Owner can make service accounts and their tokens, and agents never see or make token values (decision 0010, secrets stance rule 8).

## Before you start

- Signed in to GitLab as `jim.hill.r`, on a desktop browser.
- MR !50 (the merger) is merged, so the Worker `jimhillr-forge-merger` exists.

## Steps

1. Open `jim.hill.r/monorepo`, then **Settings > Service accounts**.
   - If there's no **Service accounts** item, stop here and tell any thread "no service accounts". It switches the plan to project access tokens with the same names, and this runbook changes to match.
2. **Add service account** named `jimhillr-agt`, username `jimhillr-agt` (GitLab may change the username; keep what it gives).
3. On its row, **Manage access tokens > Add new token**: name `agent-session`, expiry 30 days from today, scopes `api` and `write_repository`. Copy the value.
4. Cloudflare dashboard > **Workers & Pages > jimhillr-secrets > Settings > Variables and Secrets**: add `GITLAB_AGT_TOKEN`, type **Secret**, paste the value, **Deploy**. Secret management hands it to agent sessions, so it goes in no cloud environment ([jimhillr-environment.md](jimhillr-environment.md)).
5. Back in GitLab, **Manage > Members > Invite members**: invite `jimhillr-agt` with role **Developer**.
6. **Add service account** named `jimhillr-gate`, username `jimhillr-gate`. Then **Manage > Members > Invite members**: invite `jimhillr-gate` with role **Maintainer**. Don't skip this. Until the account is a member, GitLab answers its token with 404 and the merger can't see the project (found on the merger's first live runs, 2026-11-29).
7. On its row, **Manage access tokens > Add new token**: name `merge`, expiry 365 days, scope `api`. Copy the value.
8. Cloudflare dashboard > **Workers & Pages > jimhillr-forge-merger > Settings > Variables and Secrets**: edit the secret `MERGE_TOKEN`, paste the value, Deploy.
9. Nothing to revoke by hand for the agent: once a session confirms the `jimhillr-agt` token works, it revokes `monorepo-agent` with that token's own self-revoke call. Revoke `forge-gate-merge` in **Settings > Access tokens** if you made it.

## Where secrets go

- The `jimhillr-agt` token: only secret management's Worker secret `GITLAB_AGT_TOKEN`.
- The `jimhillr-gate` token: only the Worker secret `MERGE_TOKEN`.
- Never in git, a GitLab CI variable, OpenTofu state, a chat or a note.

## Verify

- Ask any thread to run the forge token check. It prints names only and should show `jimhillr-agt` as the token's user, with Developer access.
- Within 10 minutes the merger's logs show `run done` lines and no `MERGE_TOKEN` error. A `404` on the project means step 6's invite is missing.
- The next MR an agent opens shows `jimhillr-agt` as its author.

## Undo

Delete the service account in **Settings > Service accounts**, which revokes its tokens. Agents and the merger then fail closed until a token is put back.
