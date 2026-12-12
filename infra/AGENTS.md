# infra: agent rules

Rules the `infra` project owns. They apply to every project that uses a
vendor dashboard setting. The root `AGENTS.md` keeps a one-line pointer
("Docs live in their domains").

## Rules

- **Dashboard settings go into `infra` (decision 0007).** A setting made
  in a vendor dashboard goes into the `infra` project when an OpenTofu
  provider covers it, instead of a human task or a settings check; only
  what no provider can express, or what would put a secret in state,
  stays by hand. How to add one, the plan guards, state and drift are in
  [standards/docs/infra.md](../standards/docs/infra.md).
- **IaC may delete, but never data and never downtime without Jim (Jim,
  2026-12-12).** "It's okay to have IaC delete but we need clear
  standards when it is not okay to delete. If it would result in
  downtime (which can be approved/overriden if downtime is short) or if
  data will be lost." A plan may delete or replace a resource that holds
  no data; IAC-001 fails one that would lose data. Make before breaking;
  when a delete still takes something down, the PR's Attention says what
  and for how long, the PR is `needs-human`, and only short downtime (at
  most 15 minutes) can be approved. Every delete is listed in Attention,
  and the PR carries `iac-delete`. Rules in "When IaC may delete" in
  [standards/docs/infra.md](../standards/docs/infra.md#when-iac-may-delete)
  ([decision 0003](docs/decisions/0003-when-iac-may-delete.md)).
