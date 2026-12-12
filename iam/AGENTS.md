# iam: agent rules

Rules the `iam` domain owns. They apply to every project, not only to
work in this folder. The root `AGENTS.md` keeps a one-line pointer to
them.

## Rules

- **Every permission change is approved by a person in pane, and every
  permission is reviewed on a schedule (Jim, 2026-12-12).** "We should
  add a IAM domain and ensure that all permission changes have an
  approval gate in pane", and "for each token or account we have regular
  reviews of the permissions and get approval from a human that the
  permissions are safe." A permission is any scope, role, permission
  group, Access policy, App permission, ruleset bypass or
  machine-to-machine grant that a token or account holds on a system we
  run. So:
  - **Declared in the repo.** Every permission is declared where its IaC
    lives (the `infra` stacks), in a credential's `scopes` in its
    project's `docs/secrets.toml` (secrets decision 0003), or, until a
    provider covers it, in its `standards/settings.toml` entry. A
    permission that exists only in a dashboard is drift.
  - **Approved in pane.** A change to a permission applies only after a
    passkey approval on a pane card that shows what it grants in plain
    words. Agents never approve one: they hold no passkey. Until the
    gate ships, the second approval in decision 0010 (the
    `infra-credentials` environment) stands in for it.
  - **No hand edits.** Change a permission in a PR, never in a vendor
    dashboard. A hand edit is found within a day as drift, and Jim
    either adopts it (a PR changes the declaration) or reverts it.
  - **Reviewed on a schedule.** Each token and account is re-approved on
    a cadence set by its credential level, and at once when drift, a
    legacy permission group or long disuse is found. Reviews and missed
    reviews are logged.
  - **Least privilege.** Ask for the narrowest permission that works,
    scoped to named resources where the vendor allows (for example
    Cloudflare's Workers roles scoped to named Workers), and never a
    group the vendor marks legacy or deprecated when a replacement
    exists.

  Details: [decision 0001](docs/decisions/0001-iam-domain.md) and the
  [plan](docs/plans/2026-12-permission-approvals-and-reviews.md).
