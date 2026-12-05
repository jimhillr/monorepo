---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "forge / Phase 1"
order: 10
---

# Phase 1: land the provider-agnostic security rules in the risk domain

- Needs: GitHub back, or GitLab at unblock level 1 (docs-only changes). Code parts need level 2.

The security rules belong to the risk (threat) domain: `standards/docs/security.md`, `standards/docs/threat.toml`, each project's `docs/threat.toml`, and the `threat` CLI (THR rules), with `threat-reviewer` as the owner. Source-control only says why. Move these into that domain:

1. **Vulnerability reporting (decision 0003, accepted).**
   - Add a "Reporting a vulnerability" rule to `security.md`.
   - Rewrite `SECURITY.md`.
   - Add a SEC check for `/.well-known/security.txt` on every site, which fails when the file is missing or expires within 30 days.
   - Turn the "GitHub security settings" section into "Host security settings", with one row per host.
2. **Secrets on more than one host.**
   - Rule 4 says "GitHub repository secrets". Change it to "the host's protected CI variables", listed in `secrets.toml`.
   - `[[secret]] where = "github"` in the threat files becomes a list of hosts. Credential-tier secrets stay `["github"]` (Jim, 2026-11-28).
3. **Workflow rule 5** (least privilege, pinned actions) gets a GitLab and Forgejo form: pinned image digests, protected variables never exposed to MR pipelines, and rendered files only. It's checked by conformance cases 10 and 11.
4. **A threat model for forge.** Add `forge/docs/threat.toml`. The surfaces are the `jimhillr/gate` Worker (it holds a write token for every host), the mirrors, the R2 backups and the agent tokens. The main threats are a gate takeover, a mirror force-push, a token leak from the sandbox, and a host ban (the 2026-11-28 suspension).
5. **The 2026-11-28 suspension as a recorded risk.** Add one threat entry to `standards/docs/threat.toml` for a single host or account being a single point of failure. Its mitigations are decisions 0001 and 0002, the write budgets and the conformance suite.

See the [inventory](../plans/inventory.md), sections 3 and 4.
