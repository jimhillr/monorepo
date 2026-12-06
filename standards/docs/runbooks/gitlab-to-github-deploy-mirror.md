# Mirror GitLab main to GitHub so merges deploy

- **Kind:** one-time, now retired
- **Status:** retired 2026-12-05. Jim deleted the mirror. Removing the
  deploy key and its ruleset bypass is
  [issues/human/remove-gitlab-mirror-deploy-key.md](../../../issues/human/remove-gitlab-mirror-deploy-key.md),
  under "Undo or rotate" below.
- **Time:** about 5 minutes
- **Cost:** $0. GitLab push mirrors are on the Free plan. GitHub Actions runners are free for this public repository. The deploys themselves stay on Cloudflare Free, as today.

> **Retired.** The merge gate (forge decision 0007) now lands every commit
> on both forges, so this mirror must stay off. Left on after the gate's
> cutover, it force-pushed GitLab's older main over GitHub's at 06:26 UTC on
> 2026-12-05 (GitHub credits deploy-key pushes to the repo owner) and stopped
> the gate. Don't redo the steps below; they are kept as the record.

## What it's for

GitLab is the primary forge while `jimhillr-agt` is suspended on GitHub, but
GitLab's CI runs merge checks only: the frozen bootstrap runs nothing on a
push to main, by design (forge decision 0004). Every deploy credential and
workflow (`push-main.yml`, `nightly-cd.yml`, `pane-redeploy.yml`,
`tofu-state-deploy.yml`, `infra-apply.yml`) still lives on GitHub, and
GitHub Actions still runs them: Nightly CD deployed every Pages project on
2026-11-28. What's missing is GitHub main moving.

A GitLab push mirror pushes GitLab `main` to GitHub `main` within minutes of
each merge, and GitHub deploys it the way it always has. That keeps the
deploy design's interim rule, one deploying host
([deploy plan](../../../deploy/docs/plans/2026-11-multi-forge-deploys.md),
option A), with no Cloudflare token on GitLab and no GitLab CI minutes.

Without it, nothing merged on GitLab reaches production.

## Why a person

Only a GitLab Maintainer can add a mirror; the agent token is a Developer.
Only a GitHub admin can add a deploy key or change the Default ruleset's
bypass list, and agents never get admin or ruleset rights (decision 0010).
`jimhillr-agt` is suspended, so no agent can push to GitHub at all.

## Before you start

- Signed in to gitlab.com as the owner of `jim.hill.r/monorepo`.
- Signed in to github.com as `jimhillr` (admin of `jimhillr/monorepo`).
  GitHub's settings pages need a browser; on a phone, use the browser and
  pick "Desktop site" if a page hides its menu.
- Don't merge anything on GitHub while this mirror runs. GitLab is the only
  place main changes; a GitHub merge would make the mirror stop (it refuses
  to overwrite, so nothing is lost).

## Steps

1. **GitLab: add the mirror.** Open
   https://gitlab.com/jim.hill.r/monorepo/-/settings/repository and expand
   **Mirroring repositories**. Tap **Add new** and fill in:
   - Git repository URL: `ssh://git@github.com/jimhillr/monorepo.git`
   - Mirror direction: **Push**
   - Tap **Detect host keys** and wait for the GitHub fingerprints to show.
   - Authentication method: **SSH public key**, username `git`
   - Tick **Mirror only protected branches**. Leave **Keep divergent refs** unticked.
   Tap **Mirror repository**.
2. **GitLab: copy the key.** In the mirror list, tap the copy icon
   (**Copy SSH public key**) on the new row. It's a public key, so it is
   safe to paste anywhere.
3. **GitHub: add it as a deploy key.** Open
   https://github.com/jimhillr/monorepo/settings/keys/new. Title:
   `gitlab-mirror`. Paste the key. Tick **Allow write access**. Tap
   **Add key**.
4. **GitHub: let deploy keys past the Default ruleset.** Open
   https://github.com/jimhillr/monorepo/settings/rules, open **Default**,
   and under **Bypass list** tap **Add bypass**, choose **Deploy keys**, and
   keep it on **Always allow**. Tap **Save changes**. Only this one key
   exists, and it can't open PRs or change settings; it can only push.
5. **GitLab: push now.** Back on the mirror row from step 1, tap the
   **Update now** button (two arrows). Tell the thread "mirror on".

## Where secrets go

None leaves GitLab. GitLab makes the SSH key pair and keeps the private
key; GitHub only gets the public key. No token is created, and nothing is
in git or OpenTofu state.

## Verify

- The GitLab mirror row shows **Last successful update** a few seconds
  after step 5, with no error.
- https://github.com/jimhillr/monorepo/commits/main shows the same newest
  commit as https://gitlab.com/jim.hill.r/monorepo/-/commits/main.
- https://github.com/jimhillr/monorepo/actions/workflows/push-main.yml has
  a run for that commit, and its `ci (<project>)` jobs deploy. An agent can
  check all three without signing in, because the repository is public.

If step 5 fails with "protected branch" or "rule violations", step 4
didn't save. If it fails with "permission denied (publickey)", the deploy
key is missing **Allow write access**.

## Undo or rotate

- **Stop mirroring:** delete the mirror row in GitLab (trash icon). GitHub
  main stays where it is.
- **Remove access:** delete `gitlab-mirror` at
  https://github.com/jimhillr/monorepo/settings/keys, and remove **Deploy
  keys** from the Default ruleset's bypass list.
- **Rotate:** delete the mirror and the deploy key, then redo steps 1 to 5.
  GitLab makes a new key pair for the new mirror.
- **When GitHub becomes the primary again** (appeal accepted and agents
  merge there), or when the deploy service is live, undo all of it, so only
  one host writes main.
