# IAM domain decisions

Decisions owned by the IAM domain (the permissions of every token and
account, their approval gate and their reviews), kept here so the domain
owns them. Repo-wide standards link to them.

| # | Decision | Status |
| --- | --- | --- |
| [0001](0001-iam-domain.md) | An IAM domain owns every permission; each change is approved in pane, each permission is declared in the repo and reviewed on a schedule | Proposed |
| [0002](0002-deploy-token-per-project.md) | One Cloudflare deploy token per project, in its own main-only environment, scoped to the Workers it deploys | Proposed |
