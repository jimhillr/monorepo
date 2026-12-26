---
id: HUM-VW5V
project: forge
blocked: "GitHub holds a deleted username for 90 days; jimhillr-agt and jimhillr-reviewer were deleted on 2026-12-19, so both names are free from about 2027-03-20"
added: 2026-12-19
unblocks: the agent and reviewer Apps showing as jimhillr-agt[bot] and jimhillr-reviewer[bot], as forge decision 0005 planned
runbook: standards/docs/runbooks/rename-github-apps-after-hold.md
---

## Requirement

On or after 2027-03-20, rename the GitHub App `jimhillr-agt-app` to
`jimhillr-agt` and the GitHub App `jimhillr-reviewer-app` to
`jimhillr-reviewer`, on github.com > Settings > Developer settings > GitHub
Apps. First an agent lands the one PR that teaches the gate, the merger and
the reviewer the new `[bot]` logins (listed in the runbook), so nothing
stops counting the Apps' PRs and approvals while the names change. Forge
decision 0005 named the Apps this way from the start; the `-app` names were
only because the user accounts held the names (Jim, 2026-12-19: "Let's
just open a new human task to rename the github apps 90 days from now").

## Why it can't be automated

GitHub has no API to rename a GitHub App: the name is only on the App's
settings page, signed in as its owner `jimhillr`. The rename also can't
happen sooner, because GitHub keeps a deleted account's name for 90 days
and an App can't take another account's name.

## Runbook

[Rename the agent and reviewer GitHub Apps after GitHub's name hold](../../standards/docs/runbooks/rename-github-apps-after-hold.md)
