# Cost drift: forge

- Actor: cost
- Audit: cost-drift
- Target: forge
- Date: 2026-11-29
- Charter: keep every service on its free tier and every cent attributed, with the financial ledger true to actual spend.

## Since last look

First run of the cost actor on any target, so there is nothing to compare
with. forge was picked because GitLab became the primary forge on
2026-11-29 and is the first place this repo has already spent money
outside Claude Code.

## Scope

- `forge/docs/cost.toml`, `forge/merger/wrangler.toml` and
  `forge/merger/src/{lib,decide}.rs` (the merger Worker's call and write
  budgets).
- `forge/ci/gitlab/bootstrap.yml` and `forge/ci/gitlab/checks.yml` (what
  each MR pipeline runs, so what it costs in compute minutes).
- Forge decisions 0001 to 0005 (their cost sections), `forge/docs/roadmap.md`
  and every issue in `forge/docs/issues/`, including the human tasks.
- Against `standards/radar/radar.json`, `standards/radar/limits.toml`,
  `standards/radar/detectors.toml`, `standards/money/actuals.toml`,
  `standards/docs/cost.md`, `free-tiers.md`, `money.md` and the vendor and
  free-tier rules in `AGENTS.md`.
- `bash standards/scripts/cost-check.sh --projects forge` on main
  (6f0590f): 4 warnings, all confirmed below.
- GitHub Actions job timings for one PR CI run (run 46271933493, a
  one-project PR on pane) as the best available measure of minutes per
  pipeline. The GitLab pipelines API answered 404 without a token (the
  project isn't public), so real GitLab minutes weren't read.

## Findings

1. **GitLab isn't a vendor in the radar (COST-003).** forge's
   `cost.toml` lists `blip = "GitLab"`, but `radar.json` has no GitLab
   entry and `limits.toml` has no limit for its 400 free compute minutes.
   So nothing holds the primary forge to a budget, RAD-007 has no billing
   check for it, and the account-wide COST-005 can't sum minutes.
   Issue: [standards/issues/gitlab-radar-vendor-blip.md](../../../standards/issues/gitlab-radar-vendor-blip.md).
2. **The $10 minutes pack is actual spend that nothing books.**
   `cost.toml` itself says Jim bought 1,000 minutes for about $10 on
   2026-11-29, but it keeps `plan = "free"` and "$0 a month", has no
   `[[cost]]`, there is no decision record for minute packs (the cost
   approval rule), and `standards/money/actuals.toml` has no `[[spend]]`,
   so the ledger shows nothing owed back to Jim for it.
   Issue: [forge/docs/issues/gitlab-minutes-pack-not-booked.md](../issues/gitlab-minutes-pack-not-booked.md).
3. **The free 400 minutes last about a day at today's MR rate.** On
   GitHub's warm runners a one-project PR took about 12 job-minutes
   (plan 1.1, pane/web ci 5.3, pane/cloudflare ci 2.7, pane/snapshot 1.0,
   the small jobs about 2). GitLab's checks install apt, mise and rustup in
   every job and add Semgrep, so 15 or more per pipeline is likely. At the
   30 MRs a day budget that is about 450 minutes a day and 13,500 a month,
   about $130 a month in packs: five times Claude Code's whole $25 budget.
   Decision 0001's phase 2 gate ("a week of projected CI fits the minutes,
   or the open source grant is approved") isn't met, and the grant isn't
   open (LICENSE.md grants no licence; the GitLab project isn't public).
   Decision 0004's "5x: inside GitLab Free's 400 minutes, a hard cap"
   no longer holds once packs are bought.
   Issue: [forge/docs/issues/gitlab-ci-minutes-projection.md](../issues/gitlab-ci-minutes-projection.md).
4. **Each pipeline spends minutes on setup.** Every `.mise` job and every
   generated per-project job runs apt-get with build-essential and
   installs mise from scratch, with full clones (GIT_DEPTH 0) and caches
   keyed per job name, so no job reuses another's tools.
   Issue: [forge/docs/issues/gitlab-checks-minutes-per-mr.md](../issues/gitlab-checks-minutes-per-mr.md).
5. **Three unknown hosts (COST-009).** `mise.run` and `sh.rustup.rs`
   (free installers) and `gitlab.com` (the GitLab vendor, in the merger)
   have no detector or allow entry, so GitLab use elsewhere would never
   raise COST-007.
   Issue: [standards/issues/gitlab-ci-hosts-detectors.md](../../../standards/issues/gitlab-ci-hosts-detectors.md).
6. **R2 is approved in forge's issues but on hold in the cost files.**
   Two forge issues record Jim's yes to R2 (2026-11-28), while the radar
   keeps R2 in Hold with budget 0, `limits.toml` says not to enable it
   without a decision record, accepted decision 0002 says "no R2 because
   R2 bills", and the human task asks Jim to add a payment method, which
   AGENTS.md's free-tiers rule forbids without an exception.
   Issue: [standards/issues/r2-approved-but-on-hold.md](../../../standards/issues/r2-approved-but-on-hold.md).
7. **FluxCloud is "approved" but not in the radar.** Decision 0002, the
   roadmap and the human task call it an approved vendor, but it has no
   radar blip and isn't among AGENTS.md's approved exceptions, so any
   cost.toml that lists it fails COST-003 and it has no billing check.
   Issue: [standards/issues/fluxcloud-not-in-radar.md](../../../standards/issues/fluxcloud-not-in-radar.md).

## Smaller notes

- The merger Worker fits Workers Free as `cost.toml` says: 288 cron runs a
  day, `MAX_CALLS = 40` under the 50-subrequest limit and `MAX_WRITES = 2`
  a run (lib.rs:55-59), so at most about 11,500 GitLab reads and 24 writes
  an hour, within the forge write budget of 150 an hour. Its one cron
  fits the budget of 3 (COST-005 passes account-wide).
- `[observability] enabled = true` on the merger: Workers Logs has a free
  daily event allowance that `limits.toml` doesn't track. At 288 runs a day
  it is far below it, but a limit row would let COST-005 see it.
- `forge/docs/cost.toml` has no `[service.usage]` for GitLab and no cost at
  scale table, and its `reviewed` date (2026-11-29) is today even though
  the minutes figure is out of date.
- Not cost, for other actors: `forge/docs/project.toml` has no `plane` or
  `kind` (planes rule), and forge still has Python (`ci/gate.py`,
  `ci/audit_scope.py` and inline Python in both CI files) under the
  Rust-only rule.

## Already tracked

- Jim sending receipts for actual spend:
  [issues/human/record-actual-spend.md](../../../issues/human/record-actual-spend.md)
  (finding 2 needs one more line from it).
- Creating the FluxCloud account and turning on R2:
  [forge/docs/issues/human/fluxcloud-account.md](../issues/human/fluxcloud-account.md)
  and [forge/docs/issues/human/r2-enable-and-billing-alert.md](../issues/human/r2-enable-and-billing-alert.md)
  (findings 6 and 7 should land before these are worked).

## Not checked

- Real GitLab minutes used so far: the pipelines API needs a token this
  read-only run doesn't hold. The first step of finding 3 is to read them.
- GitLab's current minute pack price and whether a cost factor applies to
  this project; $10 per 1,000 is the figure in `cost.toml`.
- The merger Worker's actual CPU time and request counts in Workers
  analytics (no Cloudflare read token in this run).
- Decision drift across forge's decisions beyond their cost sections (the
  cost actor's `decision-drift` audit, next time).
