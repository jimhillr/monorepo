# Runbook: cloud environment tokens for forge

**Superseded (2026-12-05)** by [jimhillr-environment.md](jimhillr-environment.md): sessions hold no forge token at all; the only secret is the agent key, a network secret, and secret management hands out each forge's token. Kept for a rebuild by hand. The sandbox token it names is revoked and the `jim.hill.r/forge-sandbox` project is retired ([delete-forge-sandbox.md](../../../issues/human/delete-forge-sandbox.md)).

Who: Jim. Time: about 15 minutes.

1. Open the project's settings, then Cloud environment. Create an environment named `jimhillr`, or use one if it already exists, and select it for this project.
2. Check the environment's network access allows `gitlab.com`. Add the third host's domain and `*.r2.cloudflarestorage.com` when those come in.
3. Look for a secret store section in the environment settings (named "Network secrets" or "API credentials" in some app versions; use the desktop or web app if the mobile app doesn't show it).
   - If there is one, add each token there with the same name (for example `GITLAB_FORGE_SANDBOX_TOKEN`).
   - If there isn't, add each token as an environment variable in the dedicated environment only.
4. Delete the token from the default environment.
5. Ask any thread to run the forge token check. It lists variable names only and never prints values, then runs one read-only API call per host.
6. Renew tokens before they expire. The sandbox token `forge-sandbox-agent` expires on 2026-12-28. Create the new token first, swap it in, then revoke the old one in GitLab, under Project, then Settings, then Access tokens.

Rules: agents never paste, print or commit token values. Tokens are scoped to one project or bucket, with the lowest role that works. Branch protection and project settings stay Jim-only.
