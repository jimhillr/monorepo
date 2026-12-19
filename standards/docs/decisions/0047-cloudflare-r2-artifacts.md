# 0047: Use Cloudflare R2 for artifacts and downloads

- **Status:** Accepted (Jim, 2026-12-17)
- **Date:** 2026-12-18

## Context

`jimhillr/monorepo` currently publishes downloadable game builds (`controlled_chaos` macOS `.zip` and Android `.apk`) and prebuilt tool binaries (`chores`) to GitHub Releases. Under [forge decision 0009](../../../forge/docs/decisions/0009-private-github.md), `jimhillr/monorepo` is moving to a private repository, which makes public GitHub Release download URLs unreachable for players and unauthenticated evals.

Cloudflare R2 has been on Hold in the tech radar (`standards/radar/radar.json`) because it requires a payment method on file and bills past its free allowance. The Cloudflare account is now on the \$5/month Workers Paid plan, so a payment method is already on file and billing alerts are active.

## Decision

Adopt **Cloudflare R2** as the monorepo's object store for build artifacts, prebuilt tool binaries, and game downloads (rather than GitHub Releases or a hosted Cargo registry):

1. **Single shared artifacts bucket (`jimhillr-artifacts`).** Store downloadable builds under `<tag>/<filename>` alongside a `<tag>/manifest.json` (`project`, `tag`, `commit`, `updated_at`, `files`) so `controlled_chaos` evals and download links do not depend on `github.com` or `api.github.com`.
2. **Free-tier budgets and guards.**
   - Move `Cloudflare R2` from `Hold` to `Trial` in `standards/radar/radar.json`.
   - Set `r2_storage_bytes` budget to **5 GB** (50% of the 10 GB/month free allowance) and `r2_buckets` budget to **5 buckets** in `standards/radar/limits.toml`.
   - Enforce bucket naming (`jimhillr-<name>`) and the bucket budget through `standards/scripts/free-tiers.sh r2-bucket`.
3. **Token scope.** Add `Workers R2 Storage Write` to `cloudflare-deploy` in `infra/docs/secrets.toml` so CI publish jobs and `free-tiers.sh usage` can manage R2 objects and inspect bucket counts.

## Cost envelope

R2 free tier: **10 GB/month** storage, **1,000,000** Class A operations (writes/lists), **10,000,000** Class B operations (reads), **\$0 egress**.

| Scale | Storage | Class A / mo | Class B / mo | Estimated monthly cost |
| --- | --- | --- | --- | --- |
| Now (weekly game builds + `chores` binaries) | ~200 MB | < 1,000 | < 5,000 | \$0.00 |
| 5x (several games + prebuilt tool releases) | ~1 GB | < 5,000 | < 50,000 | \$0.00 |
| 100x (heavy downloads, 20 GB stored) | 20 GB | ~50,000 | ~1,000,000 | ~\$0.15 (\$0.015/GB-mo over 10 GB) |

## Consequences

- `standards/scripts/free-tiers.sh usage` tracks R2 buckets against the `r2_buckets` budget (5) rather than treating any bucket as an overrun switch.
- `standards/issues/r2-approved-but-on-hold.md` is resolved and closed.
- Once `jimhillr-artifacts` has a public custom domain (`artifacts.jimhillr.com`), `controlled_chaos/evals.toml` and `tools-chores.yml` can switch their download URLs off GitHub Releases completely.
