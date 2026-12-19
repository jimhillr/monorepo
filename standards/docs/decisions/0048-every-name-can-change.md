# 0048: Every name can change; fixed-name resources get IDs

- **Status:** Proposed
- **Date:** 2026-12-19

## Context

Jim, 2026-12-19: "All names should be changeable so if anything is being
spun up like a database with an immutable name, we should use some unique
identifier that is not related to the name and use tagging or metadata to
say what the resource is for. Renaming any project should be easy from top
to bottom."

Today every live resource is named after its project: the D1 databases
`jimhillr-bear-down`, `jimhillr-blue-eel`, `jimhillr-gate` and
`jimhillr-tofu-state`, and every Worker and Pages project
(`jimhillr-<project>`, FT-006 in [naming.md](../naming.md)). Some of those
names can't be changed in place: a D1 database or an R2 bucket keeps its
name for life, and a Pages project's name is also its `*.pages.dev` host.
So renaming a project means copying databases, moving hosts and retiring
the old resources, and a project could keep a name we no longer want
because renaming costs too much. The [name check](../name-check.md) can
also force a rename (NAM-105), and promotion moves a product to its own
domain ([decision 0029](0029-product-promotion-path.md)).

## Decision

The rules are NAM-201 to NAM-212 in
[name-mutability.md](../name-mutability.md). In short:

1. Before creating anything, check whether the vendor can rename it; if
   not, or if we don't know, its name is fixed.
2. A fixed-name resource is named `jhr-<type>-<lifecycle>-<8 random base32
   characters>`, never after a project or purpose. `jhr` is short for
   `jimhillr`, and `<type>` is a two-letter resource type that says what
   it is, not which technology (`db` database, `os` object store, `sv`
   service; Jim, 2026-12-19).
3. What it is for lives in a resource record,
   `<project>/docs/resources/<id>.toml`, and in vendor tags where the
   vendor has them, written by IaC.
4. Code reaches resources through bindings and config we control.
5. Names people use (hosts, domains) move by adding the new one,
   redirecting the old one and retiring it.
6. A project's name lives in its folder, packages and `docs/project.toml`;
   a `chores rename-project` command renames it in one PR.
7. Resources made before this rule shrink to zero through a baseline,
   moved one at a time without losing data.
8. Every resource has a lifecycle code (Jim, 2026-12-19): `p` production
   (`p1` primary, `p2` a canary or A/B arm), `s` staging (testing only,
   never customers), `d` dev (rarely needed) and `l` local; the lower the
   rank, the more critical. It is in the resource ID, so a resource keeps
   its lifecycle for life. Today everything is `p1`.

### Options considered

- **Keep descriptive names and accept migrations on rename.** Cheapest
  today, but every rename becomes a data move, so names we'd like to
  change stay. Rejected: it is what Jim asked us to stop.
- **Descriptive names plus a version suffix (`jimhillr-bear-down-2`).**
  Still names the project, so a rename still leaves a wrong name behind.
  Rejected.
- **Random IDs with the purpose in the repo and vendor tags (chosen).**
  The ID never needs to change; the record and tags carry the meaning and
  change freely.
- **UUIDs.** Unique, but 36 characters push against name limits (Pages
  projects allow 58, R2 buckets 63) and are hard to read in a dashboard.
  Eight base32 characters (40 bits) are short, and the audit checks a new
  ID against the repo's records, so a clash is caught.
- **A technology kind (`d1`, `r2`, `worker`) in the ID.** Readable, but
  wrong once we change vendor, and `d1` reads like a lifecycle. Jim
  chose two-letter resource types instead.
- **The full `jimhillr-` prefix.** Clearer, but longer than needed
  beside a random ID; Jim shortened it to `jhr-`. The random part, not
  the prefix, keeps a `*.pages.dev` name from colliding with another
  account's.

## Cost at scale

The rule costs nothing to run: IDs, records and tags are free, and the
audit check runs in the existing audit.

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 40 projects, 4 D1 databases, about 25 Workers and Pages projects) | $0 | None used | This PR, then about 4 issue-sized PRs (audit, rename command, vendor check, baseline) and one small PR per existing resource moved, each D1 move with a short copy |
| 5x | $0 | None used | No more per project: new resources start with IDs; each rename is one command and one PR |
| 100x | $0 | None used | Same; without this rule, each rename would cost a data move, so the saving grows with projects |

## Downsides

- **Dashboards are harder to read.** `jhr-db-p1-k7m2x9qa` says nothing
  in the Cloudflare dashboard. Vendor tags help where they exist; where
  they don't, the reader looks up the record in the repo.
- **`*.workers.dev` and `*.pages.dev` hosts become meaningless.** They
  aren't for people anyway: people use `<name>.jimhillr.com`
  ([decision 0043](0043-project-subdomains.md)), whose label now comes
  from the project's name rather than the deploy's name.
- **Existing resources stay as they are for a while.** Moving a D1
  database is a copy with a short write pause, so each one waits for its
  own issue and, when it causes downtime, Jim's approval
  ([infra decision 0003](../../../infra/docs/decisions/0003-when-iac-may-delete.md)).
- **We may treat a renameable kind as fixed.** Workers and Queues are
  treated as fixed until tested. That only costs readability, and the
  vendor check issue settles it.
- **A lifecycle can't change in place.** The code is in the fixed name, so
  a `p2` canary that should become primary means moving traffic, not
  renaming it. Cloudflare's gradual deployments split traffic between
  versions of one Worker, so most canaries won't need a second resource.
