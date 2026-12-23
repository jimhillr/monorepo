# Move agent sessions to the jimhillr cloud environment

- **Kind:** one-time, then the agent key rotates on its schedule ([secret-rotation.md](../../../standards/docs/secret-rotation.md))
- **Status:** open ([task](../issues/human/jimhillr-environment.md))
- **Time:** about 5 minutes, desktop browser
- **Cost:** $0
- **Design:** [forge decision 0005](../decisions/0005-machine-identities.md) point 4, [plan section 3](../plans/2026-11-machine-identities.md)

## What it's for

Sessions stop holding secrets in environment variables. The only secret the environment keeps is the agent key, as a network secret: the proxy adds it to requests to secret management, so no command in a session can read it. Secret management then hands out the `jimhillr-agt` token for each forge (a one-hour GitHub App token, and the GitLab service account token). The project moves from the Default environment to its own `jimhillr` environment, so other repositories never see the key.

## Why a person

Only you can enter a secret value and pick the project's environment, and agents never see or make token values (decision 0010). Network hosts are added by a thread through an approval card, so you only tap Approve.

## Before you start

- `GITLAB_AGT_TOKEN` is set on secret management ([gitlab-service-accounts.md](gitlab-service-accounts.md), steps 1 to 5).
- The agent key is in your password manager, named "jimhillr agent key" (secret management's `AGENT_KEY`).

## Steps

1. Claude project settings > cloud environment: select **jimhillr**, then tap the gear beside it.
2. Under **Network secrets**, add one: host `jimhillr-secrets.jim-hill-r.workers.dev`, header `X-Jimhillr-Agent-Key`, value the agent key. Save.
3. Tell the thread "done". A new thread in the jimhillr environment asks you, with an approval card, to allow the hosts the project needs (`jimhillr-secrets.jim-hill-r.workers.dev`, `mise-versions.jdx.dev`, `blue.eel.education`). Tap Approve.
4. That thread checks that it gets a `jimhillr-agt` token for both forges and revokes the old `monorepo-agent` token itself. A thread still on the Default environment then removes `AGENT_KEY` and `GITLAB_MONOREPO_TOKEN` from it, with a card you approve.

## Where secrets go

- The agent key: only secret management's Worker secret `AGENT_KEY` and the jimhillr environment's network secret.
- No forge token in any environment variable.

## Verify

- A new thread runs `chores creds token github.com` and `chores creds token gitlab.com` (names only printed) and pushes a test branch with `chores creds push` (through the relay; the minted GitHub token only reads).
- Its next MR on GitLab shows `jimhillr-agt` as author.

## Undo

Select the Default environment again in project settings and put `GITLAB_MONOREPO_TOKEN` back with the `jimhillr-agt` token. `chores creds` uses that variable first when it is set.
