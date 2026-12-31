# Runbooks for human tasks

Every task in this repo's architecture that only a person can do has a
runbook here, including ones done once long ago (creating an account, the
first token), so the whole setup could be rebuilt from these pages alone.
Jim asked for this on 2026-11-27: "whenever asking for human help, document
the requirement, why it can't be automated and create a run book. Link the
run book in the task."

## The rule

- **A human task ships with its runbook.** A PR that adds a file to
  `issues/human/` adds or reuses a runbook here in the same PR. The issue
  file has `runbook: standards/docs/runbooks/<name>.md` in its front matter
  and three sections, `## Requirement`, `## Why it can't be automated` and
  `## Runbook` (a link to this folder). `mise run //:audit` fails
  (ISS-004) if any is missing or the runbook file doesn't exist. The
  format is under "Human issues" in
  [issue-management.md](../issue-management.md#human-issues).
- **Runbooks outlive their issues.** When a one-time task is done, delete
  the issue file but keep the runbook, set its status to "done <date>",
  and fix anything the person found to be different on the day.
- **Automate first.** A task only goes to a person when automation can't
  do it (no API, a signed-in account, a first credential, a sign-off, a
  delete). Credentials that a bootstrap credential could make go to the
  minting workflow instead (Jim, 2026-11-27).
- **No secret values anywhere here**, only a secret's name and where it is
  stored.
- Copy [TEMPLATE.md](TEMPLATE.md) for a new runbook.

## Every human task

### Open now

| Runbook | Kind | Issue |
| --- | --- | --- |
| [Let both forges verify the gate's commits](gate-commit-signing.md) | one-time, then on demand (done 2026-12-25, HUM-ZZFW) | none |
| [Create the read-only infra GitHub App](github-app-infra-read.md) | one-time | `github-app-infra-read.md` |
| [Delete old Pages projects](delete-old-pages-projects.md) | on demand | `delete-jimhillr-pane-pages-project-after-worker.md` |
| [Get a free EIN and open a separate free account for project money](open-project-bank-account-and-ein.md) | one-time | `open-project-bank-account-and-ein.md` |
| [Turn off GitHub email notifications on the jimhillr account](github-email-notifications-off.md) | one-time, checked every 180 days | `github-email-notifications-off.md` |
| [Assign the cookbook-manager Auth0 role to Jim and his wife](assign-cookbook-manager-role.md) | closed 2026-12-19 without steps 5 and 6 (HUM-624Z) | none |
| [Save the account recovery codes offline](account-recovery-codes.md) | one-time, checked every 365 days | `save-account-recovery-codes.md` |
| [Turn on R2 for backups](turn-on-r2.md) | one-time | `turn-on-r2.md` |
| [Change who becomes every app's first admin](bootstrap-first-admin.md) | on demand (a backup; Infra Mint does the first one) | none |
| [Open the Apple Developer account for Blue Eel](open-apple-developer-account.md) | one-time | `open-apple-developer-account.md` |
| [Open the Google Play developer account for Blue Eel](open-google-play-account.md) | one-time | `open-google-play-account.md` |
| [Open the Microsoft Store developer account for Blue Eel](open-microsoft-store-account.md) | one-time | `open-microsoft-store-account.md` |

The Infra Mint workflow (`.github/workflows/infra-mint.yml`, decision 0011)
makes every other infra secret from the bootstrap credentials and the GitHub App below: the state
passwords and passphrase, `TOFU_STATE_ORIGIN`, the Cloudflare deploy, read
and apply tokens, the Auth0 read and apply apps and the Android release key.

### Recurring and on demand

| Runbook | When |
| --- | --- |
| [Answer a settings check](settings-check.md) | A `settings-check-<id>.md` task appears (weekly digest) |
| [Approve a credential change run](approve-credential-run.md) | GitHub asks you to review an `infra-credentials` deployment |
| [Check how Google sees our sites](google-search-audit.md) | Pane's Google search audit light is yellow (60 days) or red (90 days) |
| [Review a PR that needs a person](review-a-pr.md) | A PR is labelled `needs-human`, or waits for your approval |
| [Set or raise a budget](set-a-budget.md) | An agent asks for a budget number |
| [Recover from a disaster](../../../reliability/docs/runbooks/disaster-recovery.md) | Something in `reliability/docs/backups/inventory.md` is lost, and the yearly tabletop drill |
| [Help a parent whose child is in another adult's Blue Eel account](blue-eel-parent-outside-the-account.md) | A parent writes to `privacy@jimhillr.com` or **Ask for help** and can't ask the account's guardian |
| [Approve a new vendor](approve-a-vendor.md) | A decision record or PR proposes a vendor outside the approved list |
| [Rotate or revoke a secret](rotate-a-secret.md) | A token is about to expire, a check says one is wrong, or one may have leaked |
| [Check there is no payment method](payment-method-check.md) | Fallback manual check for vendors without a billing read API (automated tracking TODO: [`cost/issues/vendor-billing-automation-in-pane.md`](../../../cost/issues/vendor-billing-automation-in-pane.md)) |

### Done once (keep for a rebuild)

| Runbook | What it covers |
| --- | --- |
| [Set up the GitHub repository](github-repo-setup.md) | The repo, the agent account and its role, merge settings, the Default ruleset, the $0 Actions budget, Dependabot, Jim's passkey |
| [Set up Claude](claude-setup.md) | The Claude account and its budget, the Monorepo project, the Claude GitHub App, connectors and scheduled tasks |
| [Set up Gemini (Antigravity)](gemini-setup.md) | Antigravity network allow-list, `/home/antigravity/env-setup.sh`, `chores creds login` browser-approved sessions, and daily workflow as `jimhillr-agt` (done 2026-12-01) |
| [Set up Cloudflare](cloudflare-account.md) | The account, the deploy token and the `CLOUDFLARE_*` secrets |
| [Set up Auth0](auth0-tenant.md) | The tenant and the Cahokia and Cookbook applications |
| [Get the RapidAPI Zillow key](rapidapi-zillow.md) | The free RapidAPI plan homer uses |
| [Set up the infra environments and bootstrap credentials](infra-credentials-environment.md) | `infra` and `infra-credentials`, the Auth0 and Cloudflare bootstrap credentials, and the first Infra Mint run (done 2026-11-27) |
| [Create the infra GitHub App](github-app-infra.md) | The private app Infra Mint writes secrets with (done 2026-11-27) |
| [Sign up for PostHog](posthog-sign-up.md) | The PostHog Cloud project (US, free plan), session replay settings, and the `POSTHOG_PERSONAL_API_KEY` and `POSTHOG_BILLING_READ_KEY` secrets (done 2026-11-27) |
| [Turn on GitHub code security](github-code-security.md) | Private vulnerability reporting by hand; the `github` stack does the rest (done 2026-11-28) |

### Replaced by the Infra Mint workflow (keep for reference)

| Runbook | Now made by |
| --- | --- |
| [Create the Auth0 IaC applications](auth0-iac-credentials.md) | Infra Mint, `auth0` |
| [Let the account service block, delete and look up Auth0 users](auth0-account-service.md) | Infra Mint, `auth0-account`: **Delete my account** |
| [Create the Cloudflare IaC tokens](cloudflare-iac-credentials.md) | Infra Mint, `cloudflare` |
| [Make the OpenTofu state passwords](tofu-state-passwords.md) | Infra Mint, `state` |

### Replaced by the `github` stack in `infra` (keep for a rebuild by hand)

| Runbook | Now made by |
| --- | --- |
| [Require CI on the main ruleset](github-ruleset-required-check.md) | The `CI` ruleset in `infra/src/stacks/github.rs`, applied after Jim approves the `infra-credentials` run |
| [Change the Cloudflare deploy token's permissions](cloudflare-deploy-token.md) | Infra Mint, `cloudflare` (`jimhillr-deploy`) |
| [Make the Android release key](android-release-key.md) | Infra Mint, `android` |

### Superseded (keep for reference)

| Runbook | Superseded by |
| --- | --- |

Squarespace is an approved vendor but Jim's own account: nothing in the
repo uses it, so it has no runbook until something does.
