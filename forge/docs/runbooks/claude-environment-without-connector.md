# Run agent sessions without the built-in GitHub connection

- **Kind:** one-time
- **Status:** open, after the GitHub Apps ([task](../issues/human/claude-environment-without-connector.md))
- **Time:** about 10 minutes, desktop browser
- **Cost:** $0
- **Design:** [forge decision 0005](../decisions/0005-machine-identities.md) point 4, [plan section 6](../plans/2026-11-machine-identities.md#6-what-we-lose-by-not-using-the-built-in-github-connection)

## What it's for

Sessions clone and write through secret management's short-lived `jimhillr-agt` tokens on every host, so no GitHub user is connected to Claude at all, and Claude's own GitHub App no longer has write access to the repo.

## Why a person

Only you can change the Claude project's settings, the cloud environment and the GitHub Apps installed on your account.

## Before you start

- The three GitHub Apps exist ([github-apps.md](github-apps.md)) and a thread has confirmed a session can clone and push with `chores creds`.
- A thread has posted the setup script and the agent key page link.

## Steps

1. Open secret management's agent key page (the thread posts the link) and tap **New agent key**. Copy it.
2. Claude project settings > cloud environment: add `JIMHILLR_AGENT_KEY` with that value, paste the setup script the thread posted into **Setup script**, and delete `GITLAB_MONOREPO_TOKEN`.
3. Start one new thread and ask it to run the forge token check. It should clone, then show a `jimhillr-agt` token for each host. Don't go on until it does.
4. Claude project settings > Repositories: remove `jimhillr/monorepo`.
5. github.com/settings/installations > **Claude > Configure**: remove `jimhillr/monorepo`, or uninstall it if nothing else uses it.

## Where secrets go

`JIMHILLR_AGENT_KEY` only in the cloud environment. It mints only the agent scope, within budget, and every mint is logged.

## Verify

A new thread's checklist shows the repo cloned, and its first MR shows `jimhillr-agt` as author on the host it used.

## Undo

Add the repository back in project settings and reinstall the Claude App on it. Sessions fall back to the built-in clone. Revoke the agent key on secret management's page if it may have leaked.
