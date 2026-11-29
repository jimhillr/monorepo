# forge/merger

The merge step of the forge gate on GitLab (phase 2 of
[gate merges on approval](../docs/plans/2026-11-gate-merges-on-approval.md)).
Jim only taps **Approve**. This Worker, `jimhillr-forge-merger`, does the rest
every 5 minutes:

1. Rebases the next approved MR that is behind main (GitLab is fast-forward only): MRs labelled `merge-next` first, then oldest first. An MR GitLab cannot rebase (conflicts, or "Rebase failed") is skipped, flagged once with a note, and the queue moves on. Each run reads only approved, non-draft MRs, asks GitLab to recheck "unchecked" statuses, and keeps part of its call budget for the rebase.
2. Plays (or retries) the MR's `jimhillr-gate` job once a human has approved
   since the gate last ran, and the checks are green.
3. Merges with `sha=<head>` and `squash=true` once GitLab says the MR is
   mergeable and the gate passed on that exact commit. The squash commit's
   body carries the audit record as trailers (forge decision 0001 point 7):
   the MR link, each standing human approval with its time, the gate's
   verdict with the roles it counted, the gate job, and the branch commits'
   `Co-authored-by:` lines. With no human approval to record, it doesn't merge.

It never decides who may approve: [`forge/ci/gate.py`](../ci/gate.py) and
`standards/reviewers.toml` do that in CI. Machine accounts never count.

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
