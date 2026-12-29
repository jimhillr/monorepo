# chores/license_rules

The license audit's rules ([licenses.md](../../standards/docs/licenses.md),
LIC-001 to LIC-007), with no I/O. `chores licenses` uses them on pull
requests, in the hooks and by hand, and the job runner's Container
([operate/job_runner](../../operate/job_runner/README.md)) uses the same ones
for the daily audit, so the two can't disagree. It is apart from `chores` so
that the Container's image doesn't build all of `chores`.

- `policy`, `spdx`, `assets`: what `standards/licenses.toml` allows, how a
  license expression is read, and which vendored files need claiming.
- `audit`: the whole audit, over any [`Repo`](src/lib.rs) that can list and
  read files, with each `Cargo.lock`'s licenses handed in by the caller.
- `built`: whether anything we build can hold a package, for LIC-007.
- `lockfile`: the packages a `Cargo.lock` holds, and whether it still matches
  the manifests it was made from. The Container and the audit on every pull
  request use it, with no `cargo` and no network. Where dependencies change,
  `chores` also asks `cargo`, which knows a little more, about each lockfile
  that `folders` says the change reaches.
- `report`: the audit as text, a Markdown summary and third-party notices.
