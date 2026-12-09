# forge decision 0012: GitLab CI lives in the repo, and forge-ci retires

- Status: Accepted (Jim, 2026-12-01: "GitLab CI off is temporary", keep
  forge-ci until its config moves into this repository's `.gitlab-ci.yml`
  on Jim-only paths, then retire it; Jim, 2026-12-08: "Can we also delete
  forge-ci?")
- Amends: [forge decision 0004](0004-ci-changes-through-domain-review.md),
  point 1 (the frozen bootstrap in forge-ci) and the `jimhillr-gate` job
- Builds on: [forge decision 0007](0007-gate-pushes-to-both-forges.md)
  (the gate is the only writer of main)

## Context

Decision 0004 kept GitLab's top-level CI file in `jim.hill.r/forge-ci`, a
project agents can't write, because then GitLab's merge button was how a
change landed, and "Pipelines must succeed" plus the `jimhillr-gate` CI
job were the only things between an MR and main. An MR that could edit its
own CI could have deleted that job.

Since decision 0007 the gate ([forge/merger](../../merger/README.md)), a
Cloudflare Worker, is the only writer of main on both forges. For a GitLab
MR it applies the approval rules itself, with `standards/reviewers.toml`
read from main, and counts the change as green only when a pipeline bridge
named `checks` passed on the head commit. It never reads the
`jimhillr-gate` job's result. So forge-ci now protects nothing the gate
doesn't, and it costs a hand paste for every change to the bootstrap.

## Decision

1. **The root `.gitlab-ci.yml` is the monorepo's GitLab CI.** It keeps the
   bootstrap's `workflow` rules and its `checks` bridge, which runs
   `forge/ci/gitlab/checks.yml` from main as a child pipeline. Jim clears
   the "CI/CD configuration file" setting so GitLab reads it.
2. **It is a Jim-only path.** `.gitlab-ci.yml` is in the `minting` domain
   of `standards/reviewers.toml`, so the gate lands a change to it only
   with the minting-reviewer's approval (Jim), and never on an
   auto-reviewer's approval.
3. **The `jimhillr-gate` CI job and the bootstrap's "first run" parts are
   dropped.** The gate already applies the same rules, the job ran inline
   Python (QUAL-408), and nothing reads its result. `forge/ci/gate.py`
   no longer runs anywhere; its removal is
   [forge-port-ci-python-to-rust](../issues/forge-port-ci-python-to-rust.md).
4. **forge-ci is deleted**, and the `GATE_READ_TOKEN` variable and its
   `forge-gate-read` token with it, by Jim
   ([runbook](../../../standards/docs/runbooks/retire-forge-ci.md)).

## Options

| Option | Cost | Why not |
| --- | --- | --- |
| Root `.gitlab-ci.yml` on a Jim-only path (chosen) | $0 | |
| Keep forge-ci | $0 | A hand paste for every bootstrap change, and a second project to keep safe, for a check the gate already makes |
| Turn GitLab CI off for good | $0 | GitLab could no longer run checks during a GitHub outage, which decision 0007 needs |

## Cost at scale

No new service. GitLab CI minutes are unchanged: the same `checks` child
pipeline runs, minus the manual `jimhillr-gate` job (under a minute each,
on GitLab Free's 400 a month).

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 31 | $0 | GitLab Free, 400 CI minutes a month (GitLab CI is off today) | This PR; no more bootstrap pastes |
| 5x | 155 | $0 | Same; one fewer job per MR | None more |
| 100x | 3,100 | $0 | GitLab CI minutes, as before; the file itself doesn't change that | None more |

## Downsides

- An MR that edits `.gitlab-ci.yml` runs its own copy, so its `checks`
  bridge can show green without running the real checks. The gate still
  needs Jim's minting approval to land it, so Jim must read that diff
  closely: a change to this file is a change to what "green" means.
- The MR's own pipeline also sees the project's CI variables, as every MR
  pipeline already did through `checks.yml`, which runs project code.
  Keep no write token in GitLab CI variables.
- Conformance case 4 (an MR can't edit its own required jobs) no longer
  holds on GitLab by host settings; the gate's minting rule holds it
  instead. The case stays for hosts without a gate in front of them.
