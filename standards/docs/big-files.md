# Big files

Jim, 2026-12-22: "We should always use git lfs for bit changes since we
don't want to chase our git clones to get to big."

Every big file is a Git LFS file, never an ordinary git blob
([forge decision 0021](../../forge/docs/decisions/0021-big-files-in-lfs-on-our-own-store.md)).
An ordinary blob stays in main's history for good: both forges refuse
force pushes to main, so every full clone carries it, and the relay and
the gate have to carry its bytes to land it. An LFS file is a pointer of
about 130 bytes in git, and its bytes live in the LFS store.

## Rules

`chores big-files` checks them in `mise run //:audit`, so in the pre-commit
and pre-push hooks and in PR CI on GitHub and GitLab.

| Rule | Fails | When |
| --- | --- | --- |
| BIG-001 | A tracked ordinary blob of 1 MiB or more that isn't listed in [`forge/big-files.toml`](../../forge/big-files.toml) | Always (the whole index) |
| BIG-002 | A tracked file that a `.gitattributes` sends to LFS (`filter=lfs`) but whose blob is not a valid [LFS pointer](https://github.com/git-lfs/git-lfs/blob/main/docs/spec.md) | Always |
| BIG-003 | A change that adds more than 10 MiB of ordinary blobs in total (added or changed files, listed ones too) | With the PR base: `--base`, which the audit fills from `RESOURCES_BASE` (pre-push), `AFFECTED_BASE` (GitHub) or `BASE_REF` (GitLab) |
| BIG-004 | An entry in `forge/big-files.toml` with no reason, listed twice, or for a file that is gone, under 1 MiB or now in LFS | Always |

Which types go to LFS whatever their size is the root
[`.gitattributes`](../../.gitattributes): PDFs, archives and packages,
audio, video, `*.psd`, `*.blend` and `*.glb`. A project adds its own types
(say, its book or print images) in its own `.gitattributes`. Smaller
images, icons, fonts and test fixtures stay ordinary files so diffs and
reviews keep working, until they reach 1 MiB.

## Fixing a failure

- **BIG-001.** Make it an LFS file: add its pattern to the nearest
  `.gitattributes` (`git lfs track '*.png'` writes the root one; a
  project's own folder is often better), then
  `git rm --cached -- <path> && git add -- <path>` and commit. Check with
  `git lfs ls-files`.
- **BIG-002.** Git LFS wasn't installed when the file was added. Install it
  and run `git lfs install` once ([toolchain.md](./toolchain.md)), then
  `git add --renormalize .` and commit.
- **BIG-003.** Move the big files to LFS, or split the change into PRs
  under 10 MiB of ordinary blobs each.
- **BIG-004.** Delete the entry the message names, or give it a reason.

A file that truly must stay an ordinary blob (a test fixture a build reads
without LFS, say) gets an entry in `forge/big-files.toml` with a reason;
the reviewer accepts the reason like code.

```toml
[[file]]
path = "bear_down/core/fixtures/live-snapshots.csv"
reason = "Test fixture read by bear_down core tests; ..."
```

**Agents** push with `chores creds push`, which sends the branch's new LFS
objects to the LFS store through the relay, then the branch. To fetch one
in a session:

```bash
git -c lfs.url=https://jimhillr-secrets.jim-hill-r.workers.dev/lfs \
  lfs pull --include "path/to/file.pdf" --exclude ""
```
