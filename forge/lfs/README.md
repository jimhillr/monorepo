# forge/lfs

Our own Git LFS store ([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md)):
one Rust library that answers the
[Git LFS batch API](https://github.com/git-lfs/git-lfs/blob/main/docs/api/batch.md)
(`basic` transfer) over a small storage trait, so clones of both forges
read and write the same objects through one `lfs.url`.

This crate is the library only. Hosts that serve it are separate:
the Worker at `forge-lfs.jimhillr.com` with an R2 binding
([forge/lfs_worker](../lfs_worker/README.md)), the relay's
route for agents (`/lfs` on [secret management](../../secrets/service/README.md#relay), through
`worker_host`)
and the self-hosted binary ([lfs-self-hosted-seat](../issues/lfs-self-hosted-seat.md)).

## What it does

- **Routes** (`route`), below the LFS base URL:
  `POST /objects/batch`, `PUT` and `GET /objects/<oid>`,
  `POST /objects/verify`, and anything under `/locks` answers 404 so
  clients skip locking.
- **Batch answers** (`Lfs::batch`): upload actions (with a verify action)
  only for objects the store lacks, download actions only for objects it
  has at the pointer's size, per-object errors for bad IDs (422), missing
  objects (404) and objects over the size limit (422), and 409 for any hash
  algorithm but `sha256`.
- **Checked uploads** (`Lfs::upload`, `Store::put`): the store itself checks
  the body's SHA-256 against the object ID before keeping it (R2's
  `sha256` put option, S3's signed `x-amz-content-sha256`; Garage answers
  `InvalidDigest`), so a bad upload never becomes visible.
- **Limits** from [`lfs.toml`](lfs.toml): 95 MB per object (a Worker
  request body is capped at 100 MB) and an 8 GB quota that refuses uploads
  past it with a message naming the one-line PR that raises it.
- **Keys** `ab/cd/<sha256>`, the layout Git LFS and Forgejo use.

## Backends

| Backend | Where | Feature |
| --- | --- | --- |
| `r2::R2Store` | R2 bucket bound to a Worker; no storage key | `r2` (wasm32 only) |
| `s3::S3Store` | Any S3 store by SigV4: Backblaze B2 (second seat), Garage (self-hosted seat) | always; `ureq` adds a native client |
| `MemoryStore` | Tests | always |

Authentication is the host's job (decision 0021 point 4); this library
assumes the caller may do what it asks.

## Tests

- `cargo test`: the batch answers, a bad hash, a wrong size, the quota and
  the 95 MB refusal, AWS's own SigV4 examples, and a real `git lfs push`
  and `git lfs fetch` against the memory store.
- `mise run test:garage`: the same push and fetch through the S3 backend
  against Garage in Docker (see [CONTRIBUTING.md](CONTRIBUTING.md)).
