---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "forge / Phase 0"
order: 0
---

# Phase 0: conformance suite

Status: done 2026-11-28 18:27 UTC. Run r1795890299 on forge-sandbox passed cases 1 to 7, 11 and 12, so the sandbox is eligible as primary. Cases 8 to 10 need a second host. Report: `git-provider-agnostic/conformance-gitlab-sandbox.json` in project files.

Build the conformance command with the cases in decision 0001 (12 since the squash rule). It writes `conformance-<host>.json`. Cases 1 to 7 and 11 must go green on the sandbox. Cases 8 to 10 need a second host.

It is `forge conformance --host <name> --report`, forge's own admin CLI (standards/docs/rust.md, "Admin CLIs"), not `chores forge conformance`: chores never touches the network, and this has to push to and query a host. Host adapters sit behind one trait (`src/host.rs`); GitLab is the first, GitHub and Forgejo follow in phases 2 and 3. How to run it, and what each case checks, is under "Conformance" in [the user guide](../user/README.md#conformance).

Done when cases 1 to 7, 11 and 12 pass on forge-sandbox.

Follow-ups the process inventory found with no case yet (see "Gaps in the conformance suite" in [inventory.md](../plans/inventory.md)): the PR-001 body check, Renovate bump MRs, scheduled pipelines, cleanup after close, game downloads surviving a primary outage, per-host settings (squash only, auto-delete branches, vulnerability reporting) and job summaries.
