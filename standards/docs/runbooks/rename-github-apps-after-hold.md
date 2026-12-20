# Rename the agent and reviewer GitHub Apps after GitHub's name hold

- **Kind:** one-time
- **Status:** open ([issues/human/rename-github-apps-after-hold.md](../../../issues/human/rename-github-apps-after-hold.md), HUM-VW5V)
- **Time:** about 10 minutes, plus one agent PR before it
- **Cost:** $0 (renaming an App is free; nothing else changes)

## What it's for

[Forge decision 0005](../../../forge/docs/decisions/0005-machine-identities.md)
gives each machine role one name on every forge: `jimhillr-agt` writes code
and `jimhillr-reviewer` approves by its written rules. On GitHub they are
Apps, but the Apps had to be named `jimhillr-agt-app` and
`jimhillr-reviewer-app` because GitHub user accounts held the plain names.
Jim deleted both users on 2026-12-19. GitHub keeps a deleted account's name
for 90 days ([Deleting your personal account](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-personal-account-on-github/managing-your-personal-account/deleting-your-personal-account)),
and an App's name must not match any other account's
([Registering a GitHub App](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/registering-a-github-app)),
so the renames wait until about 2027-03-20. Nothing breaks if they never
happen; the Apps just keep their `-app` names.

## Why a person

GitHub has no API to rename an App. Only its owner, `jimhillr`, can change
the name on its settings page.

## Before you start

- On or after 2027-03-20.
- Signed in to GitHub as `jimhillr`, the owner of both Apps.
- An agent has landed the PR under "Repo changes" below. Ask any thread:
  "Do the repo PR for HUM-VW5V." Rename only after it lands, or the gate
  stops recognizing agent PRs and the reviewer's approvals.

## Repo changes (one PR, before the rename)

The PR adds the new logins next to the old ones, so the order of the two
renames doesn't matter:

- **Agent author lists:** add `jimhillr-agt[bot]` wherever
  `jimhillr-agt-app[bot]` marks an agent PR: `AGENT_AUTHORS` in
  `forge/ci/gate/src/github.rs`, the author match in
  `forge/reviewer/src/rules.rs`, and the lists in
  `forge/merger/src/decide.rs`, `forge/merger/src/front.rs` and
  `forge/merger/src/human_review.rs`.
- **Auto-reviewer:** add `jimhillr-reviewer[bot]` to the `github`
  auto-reviewer list in `standards/reviewers.toml` and to
  `GITHUB_AUTO_REVIEWER_CANDIDATE` in `forge/merger/src/hub.rs`, or the
  gate stops counting the reviewer's approvals. `SELF_REVIEWERS` in
  `forge/reviewer/src/rules.rs` already has it.
- **Never-human lists:** check that `standards/reviewers.toml` (`never`),
  `forge/reviewers.toml`, `forge/ci/gate/src/policy.rs` and
  `chores/src/gate.rs` treat both new `[bot]` logins as machines.
- **Approval text:** the reviewer's approval bodies in
  `forge/reviewer/src/rules.rs` name `jimhillr-reviewer`.
- **Docs and settings:** forge decision 0005 (note that the Apps now have
  the planned names), `forge/docs/runbooks/github-apps.md`, the App rows in
  `standards/settings.toml` (`rotate-github-agt-app-key`,
  `rotate-github-reviewer-app-key`), `standards/docs/secret-rotation.md`,
  the comments in `secrets/broker/wrangler.toml`, `forge/reviewer/`
  (`README.md`, `Cargo.toml`, `wrangler.toml`, `src/app.rs`,
  `src/github_glue.rs`), the glossary and "The reviewer account" in
  `standards/docs/pull-requests.md` (drop the HUM-VW5V note).
- **No change:** the secrets broker and the reviewer Worker sign in by App
  ID (`GITHUB_APP_ID = "5979234"` and App ID `6036432`), and the private
  keys and webhook secret stay the same.

## Steps

1. Open https://github.com/settings/apps (avatar > Settings > Developer
   settings > GitHub Apps).
2. Next to **jimhillr-agt-app**, tap **Edit**. Under **General**, change
   **GitHub App name** to `jimhillr-agt` and tap **Save changes**. If
   GitHub says the name is taken, the hold hasn't ended yet: try again a
   few days later and change nothing else.
3. Go back to the list. Next to **jimhillr-reviewer-app**, tap **Edit**,
   change the name to `jimhillr-reviewer` and tap **Save changes**.

## Where secrets go

None. Renaming an App keeps its App ID, private keys, webhook secret and
installation.

## Verify

1. https://github.com/apps/jimhillr-agt and
   https://github.com/apps/jimhillr-reviewer show the two Apps.
2. Ask a thread to open its next PR and check that it shows as
   `jimhillr-agt[bot]`, that the reviewer approves an eligible PR as
   `jimhillr-reviewer[bot]`, and that the gate lands it.
3. Tell any agent "done": it deletes
   [the human task](../../../issues/human/rename-github-apps-after-hold.md)
   and can drop the old `-app` names from the lists in a later PR.

## Undo or rotate

Rename an App back to its `-app` name on the same page. The repo PR keeps
both names, so either name works with no other change.
