# Deploys that never had a turn

- Date: 2026-12-23

## What happened

Bear Down's live Worker (`bear_down/live`) stayed on commit `047673f`,
deployed 2026-12-22 23:34 UTC, until 2026-12-23 07:36 UTC, eight hours.
Four landings that changed it were on main in that time (#1962, #1944,
#1920 and #1964). Each one's
[Push Main CI/CD](../../../.github/workflows/push-main.yml) run finished
its `bear_down/live` job green and deployed nothing. The version that went
live was `4e870c5` (#1957), from
[run 51265940259](https://github.com/jimhillr/monorepo/actions/runs/51265940259).

## Why

`deploy-check.sh` skipped a deploy whenever any newer commit on main
changed the project, trusting that commit's own run to deploy it. On a busy
night runs waited about an hour for a runner, so by the time one reached
its deploy step a newer commit had always landed. #1964's run stepped
aside for #1957, which only changed a script that every project's checks
use. With landings that steady the rule has no end: every run steps aside
for the next one.

The rule was there so an older commit never overwrites a newer deploy, but
it compared with what had *landed*, not with what was *live*.

## What changed

- **Compare with what is live.** A run never deploys over a newer live
  commit, read from the app's `/version.json` (or, for a Worker behind
  sign-in, from the `DEPLOY_COMMIT` var its deploy set).
- **Step aside for 30 minutes at most.** A run gives way to a newer commit
  only while the live version was deployed less than 30 minutes ago, so a
  burst of landings still shares deploys. After that the next run deploys.
- **One deploy job at a time for each project** (a `concurrency` group with
  `queue: max`, so no waiting job is cancelled), so the check and the
  deploy can't interleave with another run's.
- **Ask first, build after.** The check moved from after the build to right
  after the checkout, so a run that steps aside takes about a minute and
  frees its runner. It skips `mise run ci` as well: its pull request
  passed, and the newer commit, which includes it, is checked before it
  deploys.

`deploy_check_tests.rs` replays the night: a run every 10 minutes, each
with a newer landing behind it, must still deploy every 30 minutes and
never go backwards.

## What is left

- GitHub Free runs 20 jobs at once, so a deploy can still wait about an
  hour for a runner on a busy night. That wait is now the only one.
- If the newer commit's own run leaves the project out, a run that stepped
  aside for it in those 30 minutes still leaves the project undeployed
  until its next change or Weekly CD
  ([issue](../../issues/deploy-skip-gap-on-batched-pushes.md)).
- The deploy service's lease
  ([decision 0001](../decisions/0001-deploy-domain.md)) replaces this check
  and works across forges.
