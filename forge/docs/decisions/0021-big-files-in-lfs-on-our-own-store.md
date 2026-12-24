# forge decision 0021: big files go in Git LFS, stored in our own LFS store

- Status: Proposed (needs Jim's approval).
- Date: 2026-12-22
- Deciders: Jim
- Asked by: Jim, 2026-12-22 18:54 UTC: "Big changes should be land-able.
  We should always use git lfs for bit changes since we don't want to
  chase our git clones to get to big. How are we handling git lfs on
  gitlab side? Can we convert our lfs to use R2 or something? Lets do a
  deep dive into the best architecture for big files."
- Related: forge [0007](0007-gate-pushes-to-both-forges.md) (the gate
  pushes one commit to both forges), [0013](0013-pr-screenshots.md) (PR
  screenshots), [0014](0014-app-only-push-through-broker.md) and
  [0015](0015-relay-in-forge.md) (the relay),
  [0019](0019-github-inside-its-documented-limits.md) (GitHub limits),
  [0020](0020-ci-egress-denied-by-default.md) (CI egress),
  [0002](0002-hosting-direction-flux-oxide.md) (Forgejo on Flux later),
  [standards decision 0009](../../../standards/docs/decisions/0009-opentofu-state-http-backend.md)
  (why LFS was not used for OpenTofu state),
  [reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)
  (backups in R2), [cost decision 0002](../../../cost/docs/decisions/0002-vendor-budgets.md)
  (Cloudflare card on file for R2), and the psy_ents picture books in
  [PR 1881](https://github.com/jimhillr/monorepo/pull/1881) (about 276 MB
  of PDF and PNG files) that started this.

## Context

### What we have today

- **Root [.gitattributes](../../../.gitattributes)** sends `*.pdf`, `*.zip`,
  `*.tar.gz`, `*.dmg`, `*.pkg`, `*.deb` and `*.rpm` to LFS.
  **[.lfsconfig](../../../.lfsconfig)** sets `fetchexclude = *`, so a
  clone downloads no LFS object until someone asks for one. Nothing sets
  `lfs.url`, so each clone uses the LFS store of the forge it was cloned
  from.
- **Main holds three LFS objects**, all PDFs: two in `athenaeum/`
  (63.2 MB and 12.4 MB) and one in `luggage/docs/resources/` (0.25 MB).
  The whole checked-out tree of main is 11.6 MB, so those three files are
  most of the repo's bytes. Images (308 PNG, SVG, font and similar files)
  are ordinary git blobs; the largest file in git is a 1.4 MB CSV
  fixture.
- **GitHub and GitLab each keep their own LFS store.** Nothing copies
  objects between them:
  - The GitLab push mirror (deleted 2026-12-05) was an SSH mirror, and
    GitLab push mirrors copy LFS objects only over HTTPS
    ([GitLab troubleshooting](https://docs.gitlab.com/user/project/repository/mirror/troubleshooting),
    [issue 249587](https://gitlab.com/gitlab-org/gitlab/-/issues/249587)).
  - The gate (decision 0007) moves git objects only. When it lands a
    change on the forge that lacks a blob, it copies the blob, and for an
    LFS file that blob is the 130-byte pointer, not the file.
  - So whether GitLab has the three PDFs depends on how they first got
    there; this session could not read either forge's LFS store to check
    (the to-do below checks). Any LFS file added on GitHub since the
    gate went live has a pointer on GitLab main and no object behind it.
- **The relay can't carry LFS.** It serves git smart HTTP but not the LFS
  batch API, so `chores creds push` sets `GIT_LFS_SKIP_PUSH=1`
  ([relay.rs](../../../chores/src/relay.rs),
  `secrets/issues/relay-lfs.md`,
  which the to-dos below replace). Agents, who push
  only through the relay, can't add an LFS file at all. That is why PR
  1881 turned LFS off for `psy_ents/` and commits its books as ordinary
  blobs.
- **Big ordinary blobs hurt the gate and every clone.** The relay takes
  at most 48 MB a push and sends GitHub at most 4 MB a call; the gate
  copies missing blobs between forges inside a Worker (128 MB of memory).
  A change with hundreds of MB of blobs does not fit, which is why PR
  1881 is stuck (thread "Teach the gate to land big changes" is fixing
  that for 1881). And once such a change lands, its bytes are in main's
  history for good: both forges refuse force pushes to main, so every
  full clone carries them forever.

### What the stores cost

| Store | Free | Past free | Who can read | Notes |
| --- | --- | --- | --- | --- |
| GitHub LFS, Free plan | 10 GiB storage, 10 GiB download a month | $0.07 per GiB a month stored, $0.0875 per GiB downloaded; with a $0 budget, LFS is blocked until next month ([GitHub LFS billing](https://docs.github.com/en/billing/concepts/product-billing/git-lfs)) | The repo's readers | One forge only; Jim wants GitHub used only as a forge |
| GitLab.com LFS, Free | 10 GiB per project, shared with the repository itself | The project goes read-only; more needs purchased storage ([GitLab storage quotas](https://docs.gitlab.com/user/storage_usage_quotas)) | The project's members | One forge only; read-only would stop every landing there |
| **Cloudflare R2** | 10 GB-month, 1 M writes, 10 M reads a month | $0.015 per GB-month, $4.50 per M writes, $0.36 per M reads, no egress fee ([R2 pricing](https://developers.cloudflare.com/r2/pricing/)) | Whoever our Worker lets in | Card already on file (cost decision 0002); no hard cap of its own |
| Backblaze B2 | 10 GB | $6.95 per TB a month; downloads free up to 3x storage ([B2 pricing](https://www.backblaze.com/cloud-storage/pricing)) | Whoever our Worker lets in | S3 compatible; a new vendor |
| Garage on Flux (self-hosted) | Our disks | Our disks | Whoever our Worker lets in | Rust, S3 compatible, signs v4 and presigned URLs ([Garage S3 compatibility](https://git.deuxfleurs.fr/Deuxfleurs/garage/src/branch/main/doc/book/reference-manual/s3-compatibility.md)) |

Git LFS lets every clone name one LFS server with `lfs.url` in
`.lfsconfig`, whatever forge it came from. An LFS pointer names its object
by SHA-256 and size only, so the same pointers work against any store:
moving stores never rewrites history.

## Options considered

| Option | Both forges see the same files | Agents can push | Money at 100x | Verdict |
| --- | --- | --- | --- | --- |
| A. Keep each forge's own LFS, and teach the gate (or a job) to copy LFS objects between them | Only if every copy works | Needs an LFS route in the relay to each forge | GitHub $0.07/GiB plus GitLab storage packs, twice the bytes | No: two stores to keep in step, the gate moves big bytes again, and GitLab goes read-only at 10 GiB |
| B. Use GitHub LFS for everyone (`lfs.url` at GitHub) | Yes | Needs a GitHub LFS route in the relay | $0.07/GiB stored plus downloads | No: makes GitHub more than a forge (AGENTS.md), and a GitHub outage blocks GitLab clones |
| **C. Our own LFS store: one Rust LFS server on Cloudflare in front of R2, named by `lfs.url` for every clone** | Yes, by construction | Yes, through the relay | About $18 a month at 100x | **Chosen** |
| D. An off-the-shelf LFS server (Giftless, rudolfs, lfs-s3-proxy) | Yes | Yes | Similar | No: Giftless is Python and lfs-s3-proxy is JavaScript (Rust only); rudolfs is Rust but has no client authentication and needs a host to run on, so it fits only the self-hosted seat |
| E. No LFS: partial clones (`--filter=blob:limit=1m`) and keep big files as blobs | Yes | Only under the relay's 48 MB | Forge storage limits | No: the gate and relay still carry every byte, GitLab's 10 GiB still counts them, and plain clones still get everything |
| F. Big files outside git entirely (a bucket plus a manifest file) | Yes | Yes | Same as C | No: our own format and tools where LFS already does this and every git client knows it |

## Decision

1. **Every big file is an LFS file.** A file of 1 MiB or more, and any
   file of a type in the root `.gitattributes` list, is committed as an
   LFS pointer, never as a blob. The list grows to the binary types we
   make: `*.pdf`, archives and packages as today, plus audio, video,
   `*.psd`, `*.blend`, `*.glb`, and images under a project's print or
   book folders (a project adds its own lines in its own
   `.gitattributes`). Smaller images, icons, fonts and test fixtures stay
   ordinary files, so diffs and reviews keep working.
2. **One LFS store for both forges, run by us.** A Rust library,
   `forge/lfs`, implements the Git LFS batch API (`basic` transfer,
   SHA-256 checked on every upload) over a small storage trait. It runs
   as a Cloudflare Worker at `forge-lfs.jimhillr.com` with an R2 bucket bound
   to it, so the Worker holds no storage key at all, and as a plain
   binary for the self-hosted seat. The root `.lfsconfig` sets
   `lfs.url` to it, so a clone from GitHub, GitLab or later Forgejo
   reads and writes the same objects, and neither forge's LFS store is
   used again. Objects are stored by their SHA-256 under the layout Git
   LFS and Forgejo use (`ab/cd/abcd…`), so Forgejo could later read the
   same bucket.
3. **Bytes go through the Worker, not presigned URLs.** Agent sandboxes
   and CI runners can't reach `*.r2.cloudflarestorage.com` (sandbox
   proxy; [egress.toml](../../ci/egress.toml)) but can reach
   `*.jimhillr.com` and the relay, so uploads and downloads stream
   through the Worker to the R2 binding. A Worker request body is
   capped at 100 MB on our plan
   ([Workers limits](https://developers.cloudflare.com/workers/platform/limits/)),
   so one LFS file is at most 95 MB; bigger files are split (the largest
   file we have is a 63 MB PDF; the largest book PDF is 51 MB).
4. **Who may read and write.** Nothing is public: `athenaeum/` holds
   third-party PDFs we must never expose.
   - Agents: through the relay, which serves the same batch API on its
     own path and checks the agent key it already checks for git; `chores
     creds push` points `lfs.url` at it and stops skipping LFS.
   - CI on either forge: the job's OIDC token (GitHub Actions and GitLab
     CI both issue one; the gate already checks them), read only.
   - Jim: Cloudflare Access on `forge-lfs.jimhillr.com`, read and write, no
     standing token (risk decision 0003).
   - The gate: a read-only service binding, to check objects exist.
5. **A hard cap of our own.** R2 has no spending cap, so the Worker
   refuses uploads once the bucket holds 8 GB (inside R2's free 10 GB)
   and says why. Raising the cap is a one-line PR that names its monthly
   cost, inside the Cloudflare budget in cost decision 0002.
6. **LFS objects are backed up.** The store becomes the only copy of
   those bytes (the forges keep only pointers), so the bucket has object
   versioning and a bucket lock against deletes, and a nightly job copies
   new objects to the second seat. Objects are never deleted while any
   commit on main names them.
7. **The gate lands pointers, never bytes.** For a change with LFS files
   the gate only moves pointer blobs, which are tiny, so "big" changes
   become small changes. Before it moves any main it checks, through
   its service binding, that every LFS pointer the change adds names an
   object the store has with that size; if not, it holds the change with
   a note telling the author to push the missing objects. It does not
   need LFS on either forge.
8. **A check stops big blobs before they reach the gate.** `chores
   big-files` runs in the pre-push hook and in CI: BIG-001 fails an added
   ordinary blob of 1 MiB or more; BIG-002 fails a file that matches an
   LFS pattern but is not a pointer; BIG-003 fails a change that adds more
   than 10 MiB of ordinary blobs in total. Files already on main over the
   limit are listed, with a reason, in `forge/big-files.toml`, and new
   entries need a reason in review.
9. **Vendor standard: two SaaS seats and one self-hosted.** R2 is the
   first seat. Backblaze B2 is the second (same S3 code path, through the
   storage trait), and Garage on Flux is the self-hosted one, served by
   the same library as a native binary. The seat in use is a switch in
   pane; since objects are named by hash and copied nightly, switching
   does not touch git.

```mermaid
flowchart LR
  accTitle: One LFS store for both forges
  accDescr: Clones and runners push pointers to GitHub and GitLab and LFS bytes to the forge/lfs Worker, agents go through the relay, the Worker keeps objects in a versioned R2 bucket copied nightly to a second seat, and the gate lands pointers after checking objects exist.
  subgraph clones[Any clone or runner]
    G[git + git-lfs]
  end
  G -- git: pointers only --> F1[GitHub]
  G -- git: pointers only --> F2[GitLab]
  G -- LFS batch API --> W[forge-lfs.jimhillr.com<br/>forge/lfs Worker]
  A[Agent sandbox] -- git + LFS --> R[Relay] --> W
  W -- R2 binding --> B[(R2 bucket<br/>versioned, locked)]
  B -. nightly copy .-> B2[(Second seat:<br/>B2 or Garage on Flux)]
  Gate[Gate] -- pointers --> F1 & F2
  Gate -- exists? --> W
```

## Migration

1. **The three PDFs on main.** A one-time job copies them from GitHub's
   LFS store (the repo's own `GITHUB_TOKEN` can read it) into the new
   store, checks their hashes, and only then does the PR land that sets
   `lfs.url`. Their pointers don't change, so no history is rewritten
   and old commits keep working. The job also records whether GitLab's
   LFS store had them, for the record.
2. **PR 1881's books, if it has not landed.** One commit on the branch
   turns the PDF and PNG files back into LFS pointers (remove
   `psy_ents/.gitattributes`'s opt-out, `git add --renormalize`), with
   the objects pushed to the new store first. The gate squashes, so only
   the pointers reach main; the blobs stay in the PR's own refs on its
   forge, out of clones. This needs the store and the relay route live,
   so it waits for them, and Jim decides whether 1881 waits too.
3. **PR 1881's books, if it lands first as ordinary blobs.** The bytes
   stay in main's history; we can't remove them without force pushing
   both mains, which this decision does not propose. A follow-up commit
   swaps the files for pointers, so new checkouts and partial clones
   (`git clone --filter=blob:limit=1m`, which both forges support) skip
   them, and the agent clone guidance switches to partial clones. Full
   clones grow by about 276 MB once.
4. **PR screenshots** (decision 0013) stay in each PR's own commits and
   never reach main, so they don't move now. Their own to-do
   ([pr-screenshots-off-forge-hosting](../../issues/pr-screenshots-off-forge-hosting.md))
   can use this store instead of a separate bucket when it comes due.
5. **Forge LFS stores** are left alone and not written again. Once the
   copy is checked, they are just old copies.

## To-dos

One file each in `forge/issues/` (epic "Big files in LFS (forge decision
0021)"), in this order:

| Order | To-do | Point |
| --- | --- | --- |
| 10 | lfs-store-library, done: [forge/lfs](../../lfs/README.md) | 2, 3, 5 |
| 20 | lfs-worker-and-bucket, done: [forge/lfs_worker](../../lfs_worker/README.md); its live check is [lfs-worker-live-check](../../issues/lfs-worker-live-check.md) | 2, 4, 5, 6 |
| 30 | lfs-through-the-relay, done: [`/lfs` on the relay](../../../secrets/service/README.md#relay); checked live 2026-12-23 | 4 |
| 37 | lfs-gitlab-accepts-pointers: done, [GitLab's settings](../../merger/README.md#gitlabs-settings) in the gate | 7 |
| 40 | lfs-move-existing-objects: done 2026-12-23 (see Amendments) | Migration 1 |
| 50 | big-files-check: done, `chores big-files` ([standards/docs/big-files.md](../../../standards/docs/big-files.md)) | 1, 8 |
| 60 | gate-checks-lfs-objects: done, [Git LFS files](../../merger/README.md#git-lfs-files) in the gate | 7 |
| 70 | lfs-psy-ents-books: done (Migration 2), [the books](../../../psy_ents/docs/series-production.md) | Migration 2 or 3 |
| 80 | [lfs-backups-and-second-seat](../../issues/lfs-backups-and-second-seat.md) | 6, 9 |
| 90 | [lfs-self-hosted-seat](../../issues/lfs-self-hosted-seat.md) (backlog) | 9 |

Found while measuring, not part of this decision:
[telemetry-wrangler-state-committed](../../../telemetry/issues/wrangler-state-committed.md)
(25 local miniflare state files are committed under `telemetry/.wrangler/`).

## Cost at scale

Assumptions: about 0.35 GB of LFS objects now (the three PDFs plus PR
1881's books), growing about 1 GB a month (picture book versions are
kept); 5x and 100x scale both. Downloads are free on R2, and CI fetches
no LFS objects by default (`fetchexclude = *`).

| | Now (31 projects) | 5x | 100x |
| --- | --- | --- | --- |
| Stored after a year | About 12 GB | About 60 GB | About 1.2 TB |
| R2 money a month | $0 (inside 10 GB; the 8 GB cap holds it there until Jim raises it) | About $0.75 | About $18 |
| Second seat (B2) a month | $0 (inside 10 GB) | About $0.35 | About $8 |
| Writes and reads | Hundreds a month, inside the free 1 M and 10 M | Same | Tens of thousands, still inside |
| Workers | A few hundred requests a day on Workers Paid, already paid for | Same | Same |
| Same bytes on GitHub LFS instead | $0, then blocked past 10 GiB | About $3.50 | About $84, plus downloads |
| Tightest limit | Our own 8 GB cap | Cloudflare's $10 budget (cost decision 0002) is fine | The $10 budget: raise it by PR, or move cold objects to R2 Infrequent Access |
| Claude Code effort | About 8 PRs, one thread each, for the to-dos above | Same | Same, plus upkeep |

## Risk changes

Lower for end users. Third-party PDFs stay private, every byte is checked
by hash on the way in, and no new standing secret exists (R2 binding,
OIDC, Access and the relay's existing key). The new risk is losing the
only copy of a big file, which point 6 covers.

## Downsides

- **A new service in the landing path.** If the LFS Worker is down,
  clones still work (pointers only) but nobody can add or fetch a big
  file, and the gate holds changes that add one. Cloudflare down already
  stops landings (decision 0007), so this adds no new way to stop the
  gate.
- **The forges' web pages show pointer text** for LFS files instead of
  the file, because neither forge has the object. Acceptable: GitHub and
  GitLab are only forges.
- **95 MB per file** through a Worker. Larger files must be split until
  a multipart upload path exists.
- **We run our own LFS server** (a few hundred lines of Rust), where the
  forges' were free to us. In return both forges see the same files,
  agents can push big files at all, and the gate stops moving big bytes.
- **Not verified in this session:** which forge LFS stores hold the three
  existing PDFs, Garage's current presigned URL support, and Backblaze's
  S3 presigning. Each to-do checks its own.

## Amendments

**2026-12-23, building the Worker and bucket (to-do 20).** What the build
found, without changing what was decided:

- **Host `forge-lfs.jimhillr.com`, not `lfs.jimhillr.com`.** The Worker
  is a resource ID (`jhr-sv-p1-9f4h12dt`, NAM-202), so its host takes the
  project's name ([SUB-002](../../../standards/docs/subdomains.md)),
  like `forge-merger` and `forge-reviewer`; a bare `lfs` label names
  something other than a project (SUB-004).
- **Two doors, one API.** `/jim` sits behind the `forge_lfs` Access
  application (read and write; the Worker checks the Access JWT again)
  and `/ci` takes a CI job's OIDC token, audience `jimhillr-lfs`, from
  any job of this repository on GitHub or this project on GitLab (read
  only: download batches and downloads). The gate's check is the
  `has_object` RPC method, not a route. The relay's route (to-do 30)
  adds the agents' door.
- **A lock, not versioning.** R2 has no object versioning. Objects are
  named by their SHA-256, so a version could only ever hold the same
  bytes; what point 6 needs is that nothing is deleted or replaced. The
  bucket (`jhr-os-p1-n61862e8`) gets an indefinite bucket lock and no expiry
  ([standards decision 0047](../../../standards/docs/decisions/0047-cloudflare-r2-artifacts.md)
  amendment).
- **The deploy makes the bucket, not `infra`.** `infra`'s plan guard
  refuses any `cloudflare_r2_*` resource because R2 can bill (IAC-003),
  so the bucket is made the way every other bucket is: by the Worker's
  deploy through `free-tiers.sh r2-bucket`, inside the R2 bucket
  budget. `infra` makes the Access application and the host.
- **Writing from CI.** CI tokens only read, so the one-time copy of the
  existing objects (to-do 40) writes through the relay's route or as Jim.

**2026-12-23, the relay's door (to-do 30).**

- **The relay binds the bucket itself.** `jimhillr-secrets` serves the
  `forge/lfs` library at `/lfs` over the same R2 bucket, after the agent
  key check it does for git, so agents' bytes pass through one Worker,
  not two. Two Workers' deploys now touch the bucket, so
  `free-tiers.sh` names it in `R2_NEVER_EXPIRE`: whatever a deploy asks
  for, it gets the lock and never an expiry, and a test checks that.
- **`chores creds push` sends the objects itself.** Git LFS's pre-push
  hook compares with a named remote's branches, and the relay's push URL
  is not one, so the hook treats every LFS file in main's history as new
  and refuses the push for each one the clone never downloaded (all of
  them, by `.lfsconfig`). So the command lists the objects the branch
  adds beyond main, sends those with `git lfs push --object-id`, and
  still sets `GIT_LFS_SKIP_PUSH=1` on the git push that follows. If the
  store refuses them, the branch isn't pushed.

**2026-12-23, the existing files moved (to-do 40, Migration 1).**

- **All three PDFs are in the store**, sent through the relay and fetched
  back with the SHA-256 their pointers name. The one-time GitHub Actions
  job wasn't needed: main's history still holds each PDF as an ordinary
  blob from before the repo used LFS, with the same bytes.
- **`.lfsconfig` names the `/jim` door.** Git LFS takes one address, and
  each door has its own proof, so the file names the one a person uses;
  agents and CI jobs set `lfs.url` in their git config, which wins.
- **Main's history names nine more LFS files**, all build output zips
  deleted long ago (0.4 to 0.8 MB each). One, from `cahokia/web/artifacts/`,
  was in history as a blob too and is in the store. The other eight, from
  `standards/artifacts/`, are not: agents can't read GitHub's LFS store.
  An old commit that has one shows its pointer, and
  `git lfs fetch --all` reports it missing. Nothing uses them.
- **Not checked:** which objects GitLab's LFS store has. No session can
  read it, and nothing depends on it now.

**2026-12-23, GitLab takes our pointers (to-do 37).**

- **Git LFS is off on the GitLab project.** Point 7 said the gate doesn't
  need LFS on either forge; GitLab needs it *off*. While it is on, GitLab
  refuses any push with a pointer whose object isn't in GitLab's own store.
  Its check returns early for a project with LFS off
  ([`lfs_integrity.rb`](https://gitlab.com/gitlab-org/gitlab/-/blob/master/lib/gitlab/checks/lfs_integrity.rb)).
  Turning it off also stops LFS downloads from GitLab, which nothing uses.
- **The gate keeps it off, not `infra`.** The to-do asked for the `gitlab`
  stack, which doesn't exist yet. It would need two more hand-made GitLab
  tokens, one a Maintainer's, and OpenTofu's `gitlab_project` keeps the
  project's `runners_token` in state, which IAC-002 refuses. The gate
  already holds GitLab's Maintainer token, so the setting is in its code,
  ships through a normal deploy and needs no new credential. If the
  `gitlab` stack is built, the setting moves there.
- **What would have happened without it.** GitHub takes main first, so a
  refusal by GitLab would have split main and held every later landing. The
  gate now checks the setting before it lands a change with LFS files.
