# Runbook: the gate's read token and forge-ci

> Retired by forge decision 0012: nothing uses this token or forge-ci now. To remove them, follow [retire-forge-ci.md](../../../standards/docs/runbooks/retire-forge-ci.md). Kept as the record of how it was set up.

Who: Jim. Time: about 5 minutes. Cost: $0 (GitLab Free).

The `jimhillr-gate` CI job uses `GATE_READ_TOKEN` to read MRs, versions and notes and check your approval. It needs only `read_api` with the Reporter role, so it can't write anything, and a leak shows no more than any project member already sees.

1. **forge-ci** (done 2026-11-28): open `jim.hill.r/forge-ci` and replace `gitlab-ci.yml` with `forge/conformance/gitlab-ci.yml`.
2. **Make the token.** Open `jim.hill.r/forge-sandbox`, then Settings > Access tokens > Add new token.
   - Name: `forge-gate-read`.
   - Expiration: one year from today.
   - Role: **Reporter**.
   - Scopes: tick only **read_api**.
   - Tap Create, then copy the token. GitLab shows it only once.
3. **Store it.** In the same project, open Settings > CI/CD > Variables > Add variable.
   - Key: `GATE_READ_TOKEN`. Value: paste the token.
   - Visibility: **Masked**. Leave "Protect variable" **off**, because MR branches aren't protected and the job runs on them. Leave "Expand variable reference" **off**.
   - Don't put it in the cloud environment: agents never need it.
4. **Approve the test MR.** Open MR !28, "[gate] case 5 standing MR", and tap **Approve**. Then open its pipeline and tap Retry on `jimhillr-gate`. Don't merge it.
5. **Verify.** `jimhillr-gate` turns green, and its log says "approved by jim.hill.r after its head commit". If it says "GATE_READ_TOKEN is not set", recheck step 3. If it says "could not read", the token's role or scope is wrong.
6. **Renew yearly.** Make the new token, swap the variable, then revoke the old one.

When the real GitLab monorepo gets the gate (level 2), repeat steps 2 and 3 in that project.
