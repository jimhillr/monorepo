# Decision drift: secrets

- Actor: secrets
- Audit: decision-drift
- Target: secrets
- Date: 2026-12-23
- Charter: keep secrets out of git and state, every credential minted and rotated on schedule.

Checked against `main` at `7381987d`. No secret value was printed,
copied or written down.

## Since last look

Better in the code, worse in the paperwork. Since
[2026-11-29](2026-11-29-secrets-decision-drift.md):

- **Better:** agent sessions get a read-only GitHub token (PR 1977). Infra
  Mint makes only what `infra/docs/secrets.toml` declares, and every run
  waits for Jim. The job engine has one token per job, written straight to
  its Worker. Settings checks now exist for secret management's agent key
  and App key.
- **Same:** a change to `secrets/service` still deploys without the
  credential second approval, and tokens still reach command lines.
- **Worse:** the rotation page describes automation that is gone, and the
  weekly digest that reminded Jim of hand rotations was retired before its
  replacement was built.

## Scope

- Secrets decisions 0001 to 0006, and the parts of iam 0001 and 0002, forge
  0005, 0014 and 0015, reliability 0004 and standards 0010, 0011 and 0045
  that govern secrets.
- `secrets/`: AGENTS.md, README, stance, roadmap, user guide, `threat.toml`,
  issue files (the longest only in part), and the service's configuration,
  README and token code.
- `infra/docs/secrets.toml`, `.github/workflows/infra-mint.yml`,
  `standards/docs/secret-rotation.md`, `standards/settings.toml`,
  `standards/reviewers.toml`, the job engine's credentials, and pane's
  GitHub App code and runbook.

## Findings

### 1. The written fallback for a missed quarterly rotation rotates nothing

`standards/docs/secret-rotation.md` says the quarterly run starts with
`rotate` = `auto`, and that if it times out "Jim can start Infra Mint by
hand with `rotate` = `auto`". The workflow's `workflow_dispatch` has no
inputs, and its header says a run started by hand "makes only what is
missing and fixes scopes". The next quarterly run is 2027-01-01 14:17 UTC.
Tokens last 180 days, so one missed quarter breaks nothing by itself.

The same page, the user guide and the header of `standards/settings.toml`
say the weekly human issues digest raises hand rotations. It was retired
2026-12-15 (standards decision 0045 point 7).

Issue: [quarterly-rotation-fallback-gone](../../issues/quarterly-rotation-fallback-gone.md)

### 2. The GitLab agent token's documented expiry is wrong

The rotation page and the runbook say `GITLAB_AGT_TOKEN` expires after 30
days. The live token expires 2027-02-28, read on 2026-12-23 from the
`expires_at` that secret management's `POST /mint` returns for gitlab.com
(only the date was shown, never the token). The code that hands it out
landed 2026-11-29, so it lives longer than the 30 days
documented. No file records the date, and nothing reminds Jim to rotate it.

Issue: [gitlab-agt-token-expiry-recorded](../../issues/gitlab-agt-token-expiry-recorded.md)

### 3. Two live credentials have no rotation row

`secrets/AGENTS.md` and the rotation page's own rule want a row for every
long-lived secret. Two that arrived since the last audit have none:

- `PANE_APP_KEY`, the private key of `jimhillr-pane-app` (Contents and Pull
  requests write). Its runbook relies on the `pane-github-app` check for the
  yearly rotation, and that check says nothing about the key's age.
- `auth0-email-smtp`, the `jimhillr-auth0-email` Cloudflare token (Email
  Sending Write). Infra Mint does remake it quarterly.

The `jimhillr-deploy` row also gives the wrong place: "repository", where
the declaration says `production` and `infra`.

Issue: [rotation-rows-pane-app-and-smtp](../../issues/rotation-rows-pane-app-and-smtp.md)

### 4. Three settings checks disagree with the declared scopes

| Check | It says | Declared or in code |
| --- | --- | --- |
| `auth0-infra-apps` | `infra-read` has only 9 scopes | 14 |
| `cloudflare-infra-token-scopes` | no R2 scope | Workers R2 Storage Read (read token) and Write (apply token) |
| `rotate-github-agt-app-key` | writes only Contents, Pull requests, Issues | the relay also asks for `workflows: write` |

Decision 0004 makes the declarations the source. Whoever answers these
checks as written would report a fault that isn't one, or learn to ignore
them.

Issue: [settings-checks-match-declared-scopes](../../issues/settings-checks-match-declared-scopes.md)

### 5. The service README understates what the relay's token can do

The Safety section of `secrets/service/README.md` says the token has no
Workflows permission, "so it can't change settings or CI".
`relay_token_request` in `secrets/service/src/github.rs` asks for
`workflows: write`. That token never leaves the Worker, and the session
token is read only, as the README's own route table says.

Issue: [service-readme-token-permissions](../../issues/service-readme-token-permissions.md)

### 6. The relay's move out doesn't name the routes added since

Jim wants secret management only to issue tokens, and forge decision 0015
moves the relay to `forge/relay`. The build issue, dated 2026-12-19,
doesn't name `/lfs` (with its own R2 bucket), `/gate`, `/runs` or
`/git/copy`, all added to the service since (2026-12-21 to 12-23).

Issue: [relay-move-covers-new-routes](../../issues/relay-move-covers-new-routes.md)

### 7. Decision statuses and pointers are behind

Decision 0005 reads "Proposed (Jim decides by approving the PR that adds
this record)", and PR 1924 landed 2026-12-22. `AGENTS.md` repeats
"proposed". The roadmap calls 0004 proposed; it was accepted 2026-12-12.
The README names 0003 as the latest of what are now six.

Issue: [decision-statuses-and-pointers](../../issues/decision-statuses-and-pointers.md)

### 8. Finished and stale issue files

`agent-github-token-read-only` is done in code and lacks only its live
check. `admin-access-app-in-infra` has its `AccessApp` and import, but the
session is the 24-hour default, not the short one asked for. Three older
issues are partly stale.

Issue: [close-finished-secrets-issues](../../issues/close-finished-secrets-issues.md)

## Smaller notes

- iam decisions 0001 and 0002, forge 0015 and reliability 0004 also still
  read "Proposed". They belong to their own projects.
- Decision 0005 item 4 wants rebuild steps for our own keys in their
  runbooks. `authz-keys.md` has them. I found none for the state passphrase
  in `infra/README.md` or the state password runbook.
- `AUTHZ_RELATIONSHIPS` is a Worker secret derived from sealed grants at
  deploy. It has no rotation row and its name is outside decision 0003's
  suffixes. It isn't a credential, so a line under "These aren't secrets, or
  aren't ours to rotate" would do.
- `AUTH0_ACCOUNT_DOMAIN` and `AUTH0_ACCOUNT_CLIENT_ID` are stored as secrets
  though neither is secret. Add them to the list in
  [declared-secrets-1](../../issues/declared-secrets-1-manifest-and-names.md).
- The settings check id `rotate-broker-agent-key` keeps a word Jim retired
  2026-12-19.

## Already tracked

- Secrets changes skip the second approval: [service-changes-are-minting-changes](../issues/service-changes-are-minting-changes.md)
- Due settings checks shown in pane: [settings-checks-due](../../../pane/issues/settings-checks-due.md)
- Tokens on command lines, now in more places (`all-retire-resources.yml`, `free-tiers.sh`, `feedback.sh`): [tokens-off-the-command-line](../issues/tokens-off-the-command-line.md)
- Other missing rotation rows: [rotation-table-missing-live-secrets](../issues/rotation-table-missing-live-secrets.md)
- App keys not in the Secrets Store: [service-roots-not-in-secrets-store](../issues/service-roots-not-in-secrets-store.md)
- Infra Mint can replace a sealing key: [sealing-keys-1](../../issues/sealing-keys-1-mint-never-replaces.md), [sealing-keys-2](../../issues/sealing-keys-2-sealed-hand-off.md)
- Retired secrets not deleted: [mint-deletes-retired-secrets](../../../infra/issues/mint-deletes-retired-secrets.md)
- Shared keys: [key-per-workload](../../issues/key-per-workload.md)
- Per-project deploy tokens declared but not active: [deploy-token-activate](../../../iam/issues/deploy-token-activate.md)
- Only infra declares its secrets: [declared-secrets-1](../../issues/declared-secrets-1-manifest-and-names.md)
- Stance page out of date: [stance-refresh-after-identities](../issues/stance-refresh-after-identities.md)
- Roadmap and project status: [roadmap-records-service-slice](../issues/roadmap-records-service-slice.md)
- Token cache against stance rule 8: [creds-cache-vs-stance-rule-8](../issues/creds-cache-vs-stance-rule-8.md)
- No durable mint log: [mint-in-pane-1](../../issues/mint-in-pane-1-change-log.md)
- Any session can stop minting: [stop-open-to-any-session](../../issues/stop-open-to-any-session.md)
- Sessions still get a GitLab write token: [relay-only-github-writes](../../issues/relay-only-github-writes.md)
- Static agent key: [zero-trust-2d](../issues/zero-trust-2d-remove-agent-key.md)
- No evals or cost file for the service: [service-evals-threat-cost](../issues/service-evals-threat-cost.md)

## Not checked

- Live settings at Cloudflare, GitHub, Auth0 and GitLab, including which
  secrets each Worker really holds. Declarations and docs only.
- When the GitLab token was made, and whether it is the account's only one.
- The deployed service's behavior, including whether a session token is
  refused a push.
- Git history for leaked values: gitleaks wasn't run.
- The service's code beyond its token requests and routes.
