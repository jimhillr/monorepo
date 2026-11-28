# Phase 0: conformance suite

- Epic: forge
- Phase: 0
- Priority: high
- Status: green on forge-sandbox 2026-11-28 17:31 UTC after Jim's settings: cases 1, 2, 3, 4, 6, 7 and 11 pass. Case 5 waits on [the gate](forge-phase-0-gate-local.md). Report: `git-provider-agnostic/conformance-gitlab-sandbox.json` in project files.

Build the conformance command with the 11 cases in decision 0001. It writes `conformance-<host>.json`. Cases 1 to 7 and 11 must go green on the sandbox. Cases 8 to 10 need a second host.

It is `forge conformance --host <name> --report`, forge's own admin CLI (standards/docs/rust.md, "Admin CLIs"), not `chores forge conformance`: chores never touches the network, and this has to push to and query a host. Host adapters sit behind one trait (`src/host.rs`); GitLab is the first, GitHub and Forgejo follow in phases 2 and 3. How to run it, and what each case checks, is under "Conformance" in [the user guide](../user/README.md#conformance).

Done when cases 1 to 7 and 11 pass on forge-sandbox, which needs the gate for case 5.

Follow-ups the process inventory found with no case yet (see "Gaps in the conformance suite" in [inventory.md](../plans/inventory.md)): the PR-001 body check, Renovate bump MRs, scheduled pipelines, cleanup after close, game downloads surviving a primary outage, per-host settings (squash only, auto-delete branches, vulnerability reporting) and job summaries.
