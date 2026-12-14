# Delete the forge-ci GitLab project

- **Kind:** one-time
- **Status:** done 2026-12-09
- **Time:** about 5 minutes
- **Cost:** $0 (GitLab Free; GitLab CI is off today, so it uses no CI minutes)

## What it's for

`gitlab.com/jim.hill.r/forge-ci` held the frozen CI bootstrap that
`jim.hill.r/monorepo` ran as its GitLab CI (forge decision 0004), so that
an MR couldn't edit its own checks. Forge decision 0012 moved that file
into the repo as the root `.gitlab-ci.yml`, on a Jim-only path, and
dropped the `jimhillr-gate` CI job, because the gate Worker applies the
approval rules itself. forge-ci and the job's read token now protect
nothing, so they go.

Do it only after the PR that adds the root `.gitlab-ci.yml` has landed.
Until step 1 is done, GitLab still looks for its CI file in forge-ci, so
deleting forge-ci first would leave GitLab MRs with no pipeline once
GitLab CI is turned back on.

## Why a person

Changing a project's CI settings, revoking its access tokens and deleting
a project need the Owner role on `jim.hill.r`. Agent and service account
tokens are Developer or Maintainer on purpose, and deleting the project
loses its history, which IaC never does
([infra 0003](../../../infra/docs/decisions/0003-when-iac-may-delete.md)).

## Before you start

- Signed in to gitlab.com as the Owner of `jim.hill.r`.
- Main has `.gitlab-ci.yml` at its root
  (<https://gitlab.com/jim.hill.r/monorepo/-/blob/main/.gitlab-ci.yml>).

## Steps

1. **Point GitLab at the repo's file.** Open
   <https://gitlab.com/jim.hill.r/monorepo/-/settings/ci_cd>, expand
   **General pipelines**, empty **CI/CD configuration file** (it says
   `monorepo-gitlab-ci.yml@jim.hill.r/forge-ci`), and tap **Save changes**.
   Empty means `.gitlab-ci.yml` in the repo.
2. **Remove the gate job's variable.** On the same page, expand
   **Variables** and delete `GATE_READ_TOKEN`, if it is there.
3. **Revoke its token.** Open
   <https://gitlab.com/jim.hill.r/monorepo/-/settings/access_tokens> and
   revoke `forge-gate-read`, if it is listed. Leave `forge-gate-merge`
   (the gate's merge token) alone.
4. **Delete forge-ci.** Open
   <https://gitlab.com/jim.hill.r/forge-ci/edit>, expand **Advanced**,
   tap **Delete project**, type `jim.hill.r/forge-ci` and confirm. If it
   shows "pending deletion", choose **Delete immediately** or let the delay
   run out.

## Where secrets go

None. The task makes no secret; it revokes `forge-gate-read`. If a copy of
that token is anywhere else (a note, the Claude environment), delete it.

## Verify

- <https://gitlab.com/jim.hill.r/forge-ci> returns 404 or shows "pending
  deletion".
- The monorepo's CI/CD configuration file field is empty, and no
  `GATE_READ_TOKEN` variable or `forge-gate-read` token is listed.
- When GitLab CI is next turned on, an MR's pipeline has a `checks` job.

Then tell any thread "done" so it deletes `issues/human/retire-forge-ci.md`.

## Undo or rotate

Step 1 is undone by typing the old value back. During GitLab's
delayed-deletion window, restore forge-ci from Settings > General >
Advanced > Restore project. After that it is gone; a revoked token can't
be restored, only made again (forge/docs/runbooks/forge-gate-read-token.md),
and nothing needs one now.
