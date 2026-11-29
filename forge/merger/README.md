# forge/merger

The merge step of the forge gate on GitLab (phase 2 of
[gate merges on approval](../docs/plans/2026-11-gate-merges-on-approval.md)).
Jim only taps **Approve**. This Worker, `jimhillr-forge-merger`, does the rest
every 5 minutes:

1. Rebases the next approved MR that is behind main (GitLab is fast-forward only): MRs labelled `merge-next` first, then oldest first. An MR GitLab cannot rebase (conflicts, or "Rebase failed") is skipped, flagged once with a note, and the queue moves on. Each run reads only approved, non-draft MRs, asks GitLab to recheck "unchecked" statuses, and keeps part of its call budget for the rebase.
2. Plays (or retries) the MR's `jimhillr-gate` job once a human has approved
   since the gate last ran, the checks are green and the gate's rules
   already pass (below), so the job runs only when it will pass.
3. Merges with `sha=<head>` and `squash=true` once GitLab says the MR is
   mergeable and the gate passed on that exact commit. The squash commit's
   body carries the audit record as trailers (forge decision 0001 point 7):
   the MR link, each standing human approval with its time, the gate's
   verdict with the roles it counted, the gate job, and the branch commits'
   `Co-authored-by:` lines. With no human approval to record, it doesn't merge.

Who may approve is the gate's rules, [`forge/ci/gate`](../ci/gate/README.md)
(a path dependency, built without its CLI) with `standards/reviewers.toml`
read from main once per run. The Worker checks them itself for every
approved MR with green checks, at 3 reads an MR: the MR's versions, the
head version's diff and the project's members. Machine accounts, every
`NAME[bot]` included, never count. The `Gate:` trailer is that verdict.

While the frozen bootstrap still has the `jimhillr-gate` CI job, the job
must pass too. Once a bootstrap paste removes it
([issue](../docs/issues/forge-merger-runs-rust-gate.md)), the rules are the
gate and the trailer reads `Gate-run: forge merger on <sha>`; the code
already handles a pipeline with no gate job.

A change to `forge/ci/gate` changes the merger, so it ships only when the
merger deploys again.

## GitHub Actions as GitLab's CI (interim)

While GitLab CI minutes are short (Jim, 2026-11-29), agents push each branch
to both forges at the same commit, with `-o ci.skip` on GitLab, and open a
draft GitHub PR (`chores creds push`, `chores creds pr`). The merger then
counts green GitHub check runs on the MR's head, or on an earlier head with
the same patch id, as the MR's checks. An MR with no GitLab pipeline has no
CI gate job, so the gate's rules in this Worker are the gate, and its
rebases use `skip_ci`. It signs in with the App in `GITHUB_CI_APP_ID` (the
gate App, read only here); empty turns it off. Remove this once GitHub lands
its own PRs.

## GitHub

The same Worker lands GitHub pull requests too
([plan](../docs/plans/2026-11-github-parallel-forge.md), phase 2), on its own
cron two minutes after GitLab's, so each run has its own 50 subrequests. It
is off while `GITHUB_GATE_APP_ID` is empty, and only logs while `GITHUB_DRY_RUN` is not `"0"`. Each run
([`src/github_glue.rs`](src/github_glue.rs), decisions in
[`src/hub.rs`](src/hub.rs)):

1. Signs in as the `jimhillr-gate` App with the secret `GITHUB_GATE_APP_KEY`
   (an RS256 JWT signed with WebCrypto, then a one-hour installation token
   limited to this repo and the permissions below, kept only in memory).
2. Stops unless GitHub's and GitLab's main are the same commit.
3. Finds the next open, non-draft pull request into main whose head has a
   human approval (each reviewer's latest decision, on that exact commit),
   that GitHub can merge, whose check runs all passed, and that passes the
   gate's rules (`ci_gate::github::decide`, reviewers.toml from main).
4. Posts the `jimhillr/gate` success status the `Gate` ruleset requires, then
   squash-merges with `sha=<head>` and the same audit trailers as GitLab
   (`Approved-by: ... <github:login>`). One landing per run.

A GitLab merge also waits until both mains match, so the hosts never
diverge. The App needs Contents write, Pull requests write, Commit statuses
write, Checks read and Metadata read, and no webhook.

## Safety

- Commits it lands name the MR's author (an agent account for agent work) as
  author, and the `forge-gate-merge` token's bot as committer. Jim appears
  only in `Approved-by:` trailers (AGENTS.md, conformance case 13).

- Holds the only Maintainer token, `MERGE_TOKEN`, as a Worker secret that Jim
  sets in the dashboard. It's never in git, CI variables or an agent session.
- Fails closed: with no token, every run logs an error and does nothing.
- `DRY_RUN = "1"` (the default) logs what it would do and writes nothing.
  Switching it to `"0"` is a one-line MR.
- At most 40 API calls and 2 writes per run, under the free plan's 50
  subrequests. It stops on any rate-limit answer.
- The fetch handler only answers `GET /health` and `GET /version.json` (the deployed commit, deploy/AGENTS.md). Nothing a request sends can
  make it write.

## Code

[`src/decide.rs`](src/decide.rs) is the pure decision (`cargo test`).
[`src/lib.rs`](src/lib.rs) is the workers-rs glue, built only for wasm.

Live at <https://jimhillr-forge-merger.jim-hill-r.workers.dev/health>.
Token setup: [forge-merger-token.md](../docs/runbooks/forge-merger-token.md).
