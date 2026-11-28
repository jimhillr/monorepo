# infra: agent rules

Rules the `infra` project owns. They apply to every project that uses a vendor dashboard setting. The root `AGENTS.md` keeps a one-line pointer. Moved here from the root `AGENTS.md` on 2026-11-28 ("Docs live in their domains").

## Rules

- **Dashboard settings go into `infra` (decision 0007).** A setting made
  in a vendor dashboard goes into the `infra` project when an OpenTofu
  provider covers it, instead of a human task or a settings check; only
  what no provider can express, or what would put a secret in state,
  stays by hand. How to add one, the plan guards, state and drift are in
  [standards/docs/infra.md](../standards/docs/infra.md).
