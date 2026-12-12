# iam

The IAM (identity and access management) domain: **who and what may do
what** on the systems we run. It owns the permissions of every token and
account (scopes, roles, permission groups, Access policies, App
permissions and machine-to-machine grants), the approval gate in pane
that every change to them goes through, and the regular reviews where a
person re-approves that they are still safe. Its owner is Jim.

The [secrets](../secrets/README.md) domain owns the **values** (minting,
storing, rotating and writing them); IAM owns the **permissions** those
values and accounts carry ([decision 0001](docs/decisions/0001-iam-domain.md)).

| Where | What |
| --- | --- |
| [AGENTS.md](AGENTS.md) | The domain's rules for every project |
| [docs/decisions/](docs/decisions/README.md) | The domain's decisions, starting with [0001](docs/decisions/0001-iam-domain.md) |
| [docs/plans/](docs/plans/) | Plans, starting with [permission approvals and reviews](docs/plans/2026-12-permission-approvals-and-reviews.md) |
| [issues/](issues/) | The work, one file each |
| [docs/user/README.md](docs/user/README.md) | How Jim approves and reviews permissions |
