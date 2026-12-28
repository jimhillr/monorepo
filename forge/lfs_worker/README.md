# forge/lfs_worker

forge's Git LFS store as a Cloudflare Worker
([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md),
points 2 to 6): the [`forge/lfs`](../lfs/README.md) batch API on
`https://forge-lfs.jimhillr.com`, with an R2 bucket bound as `LFS`, so the
Worker holds no storage key. Clones of both forges read and write the same
objects.

## Who may do what

The API is served under two bases, each its own door
([src/doors.rs](src/doors.rs)):

| Base (`lfs.url`) | Who | Proof | May |
| --- | --- | --- | --- |
| `https://forge-lfs.jimhillr.com/jim` | Jim | Cloudflare Access (infra's `forge_lfs` application), checked again by the Worker | Read and write |
| `https://forge-lfs.jimhillr.com/ci` | A CI job of this repository on GitHub Actions or of this project on GitLab CI | The job's OIDC token, audience `jimhillr-lfs` ([src/oidc.rs](src/oidc.rs)) | Read only: download batches and downloads; an upload or verify answers 403 |
| The `has_object(oid, size)` RPC method | The gate, over a service binding | Being bound (it is not a route) | Ask whether an object exists at that size |

A request to either base without its proof answers 401. Agents have their
own door, the relay's `/lfs`
([secrets/service](../../secrets/service/README.md#relay)), which binds the
same bucket.

The status paths `/livez`, `/readyz`, `/startupz`, `/healthz`,
`/infoz` and `/version.json` need no proof and name no object. They say
`live` or `degraded`; only the Worker's logs say why
([deploy decision 0002](../../deploy/docs/decisions/0002-status-endpoints.md)).

## The bucket

`jhr-os-p1-n61862e8` ([record](../docs/resources/jhr-os-p1-n61862e8.toml)), made by this Worker's
deploy (`free-tiers.sh r2-bucket`, inside the R2 bucket budget) because
`infra` never makes a resource that can bill (IAC-003). It is listed in
`R2_KEEP` in [mise.toml](mise.toml), so the deploy puts an indefinite
bucket lock on it instead of an expiry: no object can be deleted or
overwritten (point 6;
[standards decision 0047](../../standards/docs/decisions/0047-cloudflare-r2-artifacts.md)
amendment). Uploads stop at the 8 GB quota in
[`lfs.toml`](../lfs/lfs.toml) (point 5).

## Using it

Jim, from his own machine (read and write), signs in to Access with
`cloudflared` and hands git-lfs the token. The root
[.lfsconfig](../../.lfsconfig) already names this door:

```bash
cloudflared access login https://forge-lfs.jimhillr.com/jim
git config http.https://forge-lfs.jimhillr.com/jim.extraHeader \
  "cf-access-token: $(cloudflared access token -app=https://forge-lfs.jimhillr.com/jim)"
git lfs pull --include "path/to/file" --exclude ""
```

A CI job (read only) asks its CI for an OIDC token with audience
`jimhillr-lfs` (GitHub: `permissions: id-token: write`; GitLab:
`id_tokens: LFS_TOKEN: aud: jimhillr-lfs`), opts into the `lfs` egress set
([egress.toml](../ci/egress.toml)), and runs:

```bash
git config lfs.url https://forge-lfs.jimhillr.com/ci
git config http.https://forge-lfs.jimhillr.com/ci.extraHeader "Authorization: Bearer $LFS_TOKEN"
git lfs pull --include "path/to/file" --exclude ""
```

## Deploy

Push Main CI/CD deploys it like every Worker
([cloudflare-worker.toml](../../standards/tasks/cloudflare-worker.toml)):
the deploy makes or locks the bucket and looks up the `/jim` Access
application's AUD by `ACCESS_DOMAIN`. On the very first deploy, before
Infra Apply has made the Access application and the host, `/jim`
answers 503 and the version check waits for the host; the deploy after
the apply fixes both. What is left to check live is
[lfs-worker-live-check](../issues/lfs-worker-live-check.md).

Its Worker is `jhr-sv-p1-9f4h12dt` ([record](../docs/resources/jhr-sv-p1-9f4h12dt.toml)).
