# Delete the forge-sandbox GitLab project

- **Kind:** one-time
- **Status:** done 2026-12-08 (HUM-Z61T): Jim deleted the project
- **Time:** about 2 minutes
- **Cost:** $0 (GitLab free tier; deleting frees storage and uses no CI minutes)

## What it's for

`gitlab.com/jim.hill.r/forge-sandbox` was the throwaway host the forge
conformance suite (forge decision 0001) ran against. The suite passed
there, the sandbox's token is revoked and the host is retired from
`forge/hosts.toml`, so the project is now an unused resource. Nothing
breaks while it stays; deleting it just removes the leftover.

## Why a person

Deleting a GitLab project needs the Owner role. Agent and service account
tokens are Developer or Maintainer, and the sandbox's own token is
revoked. It also deletes something, which IaC never does (decision 0007).

## Before you start

- Signed in to gitlab.com as the Owner of `jim.hill.r`.
- Keep `jim.hill.r/forge-ci`: it holds the shared CI config the suite's
  case 11 compares against. Only `forge-sandbox` goes.

## Steps

1. Open <https://gitlab.com/jim.hill.r/forge-sandbox/edit>
   (Settings > General).
2. Expand **Advanced** at the bottom of the page.
3. Click **Delete project**, type `jim.hill.r/forge-sandbox` to confirm,
   and click **Yes, delete project**.
4. If GitLab shows it as "pending deletion" (delayed deletion), open the
   same page again and choose **Delete immediately**, or leave it to be
   removed after the delay.

## Where secrets go

None. The task makes no secret. If a `GITLAB_FORGE_SANDBOX_TOKEN` secret
is still listed in the Claude environment or GitHub, delete it too; the
token behind it is already revoked.

## Verify

<https://gitlab.com/jim.hill.r/forge-sandbox> returns 404 (or shows
"pending deletion"). Then tell any thread "done" so it deletes
`issues/human/delete-forge-sandbox.md`.

## Undo or rotate

During GitLab's delayed-deletion window, restore it from Settings >
General > Advanced > Restore project. After that it is gone; recreate an
empty project if the suite ever needs a sandbox again.
