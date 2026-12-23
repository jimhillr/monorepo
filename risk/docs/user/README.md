# risk user guide

## Who it's for

Jim, any human collaborator, and anyone outside who wants to report a security hole in jimhillr.

## Getting started

The risk domain protects end users: their privacy and data, their accounts and identity, security holes, CVEs and the bug bounty. Start with the [README](../../README.md), which links the decisions and plans.

## How to

### Report a vulnerability

Follow [SECURITY.md](../../../SECURITY.md). Reports that put end users at risk are eligible for the bug bounty ([decision 0001](../decisions/0001-bug-bounty-program.md)).

### Check a change for end-user risk

Every MR runs the risk check (`risk check`, this project's `cli`). It reads each project's risk model (`docs/threat.toml` and the files in `docs/risks/`) and flags changes that touch end-user data, sign-in or secrets. Those changes need `risk-reviewer` (today Jim).

### Find the security rules

The repo-wide rules are in [standards/docs/security.md](../../../standards/docs/security.md).

## Getting help

Open an issue in this project, or ask Claude in the project chat. Never post an unfixed vulnerability in an issue: use [SECURITY.md](../../../SECURITY.md) instead.
