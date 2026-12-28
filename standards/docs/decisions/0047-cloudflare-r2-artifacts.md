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
4. **Mandatory retention limits on every bucket (Jim, 2026-12-19).** No object may be stored in R2 without an explicit lifecycle expiration rule unless a decision record documents an exception:
   - **Incomplete multipart uploads (all buckets):** abort after **1 day** (`86400` s).
   - **Nightly/weekly game builds and prebuilt tool binaries (`jimhillr-artifacts` default):** expire after **30 days** (`2592000` s) so stale or renamed artifacts never accumulate past the free tier.
   - **Ephemeral CI/test artifacts or scratch uploads:** expire after **7 days** (or 30 days for CI run-once logs).
   - `standards/scripts/free-tiers.sh r2-bucket NAME [RETENTION_DAYS]` enforces a positive retention limit (default `30` days) via Cloudflare's R2 lifecycle API whenever a bucket is created or ensured.
   - **Exception: kept forever (amendment, 2026-12-23).** [forge decision 0021](../../../forge/docs/decisions/0021-big-files-in-lfs-on-our-own-store.md) point 6 makes the LFS store's bucket (`jhr-os-p1-n61862e8`) the only copy of every big file, so it has no expiry. Instead `free-tiers.sh r2-bucket NAME keep` puts an indefinite bucket lock on it (no object can be deleted or overwritten), and a Worker's deploy passes `keep` for each bucket named in its `R2_KEEP` env (`standards/tasks/cloudflare-worker.toml`). Its growth is capped by the store's own 8 GB quota (`forge/lfs/lfs.toml`), not by expiry; past 5 GB in total the `r2_storage_bytes` budget above turns yellow, and raising that budget is Jim's call.
   - **Exception: database backups (amendment, 2026-12-24).** [reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md) keeps each nightly copy in `jhr-os-p1-3c432btt` locked and then deletes it: dailies locked 30 days and deleted at 35, Sundays' locked 350 days and deleted at 358. `free-tiers.sh` knows the bucket by name and sets these rules whatever a caller asks for.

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

## Amendment (2026-12-23): the public custom domain

Forge phase 1 ([downloads to R2](../../../forge/docs/issues/forge-phase-1-downloads-to-r2.md)) gives `jimhillr-artifacts` its custom domain `artifacts.jimhillr.com` through `infra` (`Target::Bucket` in `infra/src/stacks/zones.rs`, TLS 1.2 or newer; the `r2.dev` address stays off). The game downloads, the CHAOS-008 evals and pane's Deliverables now read it, and the GitHub Release is a best-effort mirror.

- **Everything in the bucket is public.** Only files anyone may download go in `jimhillr-artifacts`; reports, backups and anything private use their own buckets (the job engine's reports already do).
- **Caching.** `downloads.sh` sets `Cache-Control` (5 minutes on builds, 1 on the manifest), so a new build shows within minutes though its name never changes, and cached reads cost no Class B operations.
- **Credentials.** The cloudflare stack's read and apply credentials gain `Workers R2 Storage Read` and `Write` (`infra/docs/secrets.toml`). Cloudflare offers no per-bucket scope, so the apply credential can write objects too.
- **Cost.** $0 now, at 5x and at 100x: the custom domain is free, egress is free, and storage and operations stay inside the envelope above.

## Amendment (2026-12-23): the artifacts bucket lives in infra

The first apply of the custom domain failed because `jimhillr-artifacts` did not exist yet: the nightly that should have made it through `free-tiers.sh r2-bucket` could not list buckets. So `infra` now owns the bucket itself (`cloudflare_r2_bucket`, never destroyed) and its retention (`cloudflare_r2_bucket_lifecycle`: objects expire after `BUCKET_RETENTION_DAYS` = 30 days, multipart uploads abort after 1 day), and the custom domain waits for the bucket. One ordinary Infra Apply makes all three.

- **Guards.** The plan guard counts `cloudflare_r2_bucket` against the `r2_buckets` budget (5); any other `cloudflare_r2_*` type still fails as billable.
- **Deploy token.** `downloads.sh` no longer calls `free-tiers.sh r2-bucket`, so the deploy token only writes objects and needs no bucket list right.
- **Cost.** Unchanged: a bucket and a lifecycle rule are free.

## Amendment (2026-12-27): one platform missing

On 2026-12-27 GitHub cancelled the macOS job before it ran a step, most likely for want of a runner, and the Android build waiting on it was never published. Now a run publishes the platforms it built, and stays red for a missing one. The manifest gains `builds`, each file's own `commit` and `updated_at`, so a file from an earlier run keeps its true date until the 30-day expiry removes it. The top `commit` and `updated_at` are the oldest build's, so the freshness eval turns red when any one platform stops. `files` still lists every name. Cost: one more read per publish, $0.
