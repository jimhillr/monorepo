# iam user guide

## Who it's for

Jim and any human collaborator who approves or reviews what our tokens
and accounts may do. Agents read [AGENTS.md](../../AGENTS.md) instead.

## Getting started

IAM owns the permissions of every token and account we hold (scopes,
roles, Access policies, App permissions), the approval gate in pane for
every change to them, and the regular reviews. Start with the
[README](../../README.md) and
[decision 0001](../decisions/0001-iam-domain.md). Until the pane cards
ship, permission changes are approved in the `infra-credentials`
environment (decision 0010) and reviews arrive as settings checks in the
weekly human issues digest.

## How to

### Approve a permission change

Open the card on pane's Approvals page. Read the plain-words line and
the permission diff: green is added, red is removed, and a level shown
rising to `credential`, `minting` or `root` deserves a closer look.
Approve with your passkey, or decline with a reason.

### Review a token or account

When a review is due, its card shows what the repo declares beside what
the vendor reports, when it was last used, and any legacy permission
group. Tap **Still safe**, **Reduce** to have an agent narrow it,
**Revoke now**, or **Ask**.

### Change a permission

Ask an agent for a PR that changes the declaration. Avoid editing it in
a vendor dashboard: a hand edit shows up the next day as drift, and you
then adopt it (a PR records it) or revert it.

## Getting help

Ask Claude in the project chat, or open an issue file in
[iam/issues/](../../issues/).
