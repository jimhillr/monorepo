# forge/commit

The gate's deterministic commit (forge decision 0007). Given every field of a
commit (tree, parents, author, committer, their dates and the message), it
writes the exact bytes git would and their SHA. `chores land` and the merger
Worker both build the squash commit through it, so the same lease gives the
same SHA on every runner and both forges.

- `commit_bytes(&Commit)`: the object body, as `git cat-file commit` shows it.
- `object_sha(kind, body)` and `hex`: git's object ID for any object.
- `commit(&Commit)`: both at once.
- `parse_date`: a lease date (RFC 3339, whole seconds) as git's seconds and
  zone offset.

It is `no_std` with `alloc`, makes no process, git or network calls, and
builds for `wasm32-unknown-unknown`. The tests check its SHAs against
`git commit-tree` and `git hash-object`.

## Who uses it

- [`chores land`](../../chores/README.md): the gate job on a runner (fallback).
- [`forge/merger`](../merger/README.md): the Worker that pushes over smart-HTTP.
