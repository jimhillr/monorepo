# Every name can change

Jim, 2026-12-19: "On the topic of naming, we should add a standard around
naming mutability. All names should be changeable so if anything is being
spun up like a database with an immutable name, we should use some unique
identifier that is not related to the name and use tagging or metadata to
say what the resource is for. Renaming any project should be easy from top
to bottom."

Names change: a project gets a better name, a product is promoted to its
own domain, a name check finds a conflict ([name-check.md](name-check.md)
NAM-105). A rename should be one PR, not a migration. So nothing we create
may tie a name we might change to something we can't change. The reasoning
and the options weighed are in
[decision 0048](decisions/0048-every-name-can-change.md).

Words used here:

- **Fixed name:** a name the vendor won't let us change in place once the
  thing exists (a D1 database, an R2 bucket, a Pages project). Changing it
  means making a new resource and moving everything to it.
- **Resource ID:** the name we give a fixed-name resource instead of what
  it is for: `jimhillr-<kind>-<id>`, such as `jimhillr-d1-k7m2x9qa`. It
  says nothing about the project, product or purpose, so it never needs to
  change.
- **Resource record:** the repo file that says what a resource ID is for.

## Rules

| ID | Rule | Enforced by |
| --- | --- | --- |
| NAM-201 | **Check before you create.** Before a PR creates a resource, account, identity or published package, it finds out whether the vendor can rename it in place, from the table below or the vendor's docs. If the docs don't say, treat the name as fixed. | PR review |
| NAM-202 | **A fixed name is a resource ID.** A fixed-name resource is named `jimhillr-<kind>-<id>`: `<kind>` is the kind from the table below, and `<id>` is 8 random characters from the lowercase Crockford base32 alphabet (`0-9`, `a-z` without `i`, `l`, `o`, `u`). It never contains a project, product, feature or purpose. | PR review; audit later ([issue](../../issues/name-mutability-audit.md)) |
| NAM-203 | **The record says what it is for.** Every resource ID has a resource record at `<project>/docs/resources/<id>.toml` in the project that owns it (below). Where the vendor has tags, labels or a description, IaC writes the project and purpose there too, from the record. The record is the truth; vendor tags are a convenience. | PR review; audit later |
| NAM-204 | **Code uses bindings, not names.** Code and config reach a resource through a name we control and can change (a `wrangler.toml` binding such as `DB`, an environment variable, a config key), never by writing out its resource ID or vendor name in source. The ID appears only in the record and the one config line that binds it. | PR review |
| NAM-205 | **Names people use move with a redirect.** A name people type or follow (a domain, a `<name>.jimhillr.com` host, a public URL) can't be an ID. Renaming one adds the new name, redirects the old one to it (HTTP 301) and retires the old one through [resources.md](resources.md), never by breaking it. | PR review; [resources.md](resources.md) RES-001 |
| NAM-206 | **A project renames in one PR.** A project's name lives only in its folder, its package names and `name` in its `docs/project.toml`. Anything else that shows it (titles, hosts, docs) reads it from there or is changed by the rename command (below). A rename never touches a resource ID, requirement prefix, rule ID, decision number or `HUM-` ID: those are IDs and stay. | Rename command later ([issue](../../issues/name-mutability-rename-project-command.md)) |
| NAM-207 | **Existing fixed names shrink to zero.** Resources made before this rule that have a project or purpose in a fixed name are listed in a baseline that only shrinks, and move to a resource ID when their project is renamed or their own issue comes up, under the no-data-loss rule in [infra decision 0003](../../infra/docs/decisions/0003-when-iac-may-delete.md). | Audit later ([issue](../../issues/name-mutability-existing-resources.md)) |
| NAM-208 | **`jimhillr` is the one fixed word.** Shared accounts and the `jimhillr-` prefix use `jimhillr` ("Name things `jimhillr`" in [AGENTS.md](../../AGENTS.md)). It names the umbrella, not a project, so it is the only name allowed in a fixed name. | This page |

## Which names are fixed

What we know today. A PR that finds out more (a vendor adds renaming, or
we test it) updates this table.

| Kind (`<kind>`) | Rename in place? | So |
| --- | --- | --- |
| Cloudflare D1 database (`d1`) | No: a new database and a data copy ([report](https://robingenz.dev/blog/cloudflare-d1-reset-do-error/)) | Resource ID |
| Cloudflare R2 bucket (`r2`) | No | Resource ID |
| Cloudflare Pages project (`pages`) | No; the name is also its `*.pages.dev` host | Resource ID; people use its `<name>.jimhillr.com` host |
| Cloudflare Worker (`worker`) | Not confirmed; the name is also its `*.workers.dev` host and the scope of its deploy token | Resource ID until a test shows it renames ([issue](../../issues/name-mutability-vendor-check.md)) |
| Cloudflare Queue (`queue`) | Not confirmed | Resource ID until shown otherwise |
| Cloudflare KV namespace | Yes, its title is editable; code uses the namespace ID | A plain name is fine |
| Durable Object class | Yes, with a `renamed_classes` migration | A plain name is fine |
| DNS host, domain | It is the name people use | NAM-205: new host, redirect, retire |
| Auth0 application | Yes; its client ID is already opaque | A plain name is fine |
| Auth0 tenant, Cloudflare account | No | `jimhillr` only (NAM-208) |
| GitHub or GitLab repository | Yes, with redirects | A plain name is fine |
| Published crate or npm package | No once published | Avoid publishing; a name check first ([name-check.md](name-check.md)) and a new package plus a deprecation to rename |
| Secret, environment variable, binding | Yes, they are ours | A plain name is fine; renaming a secret follows [secrets/AGENTS.md](../../secrets/AGENTS.md) |

## The resource record

One file per resource, in the project that owns it:
`<project>/docs/resources/<id>.toml`.

```toml
# What jimhillr-d1-k7m2x9qa is for (standards/docs/name-mutability.md).
id = "jimhillr-d1-k7m2x9qa"
kind = "d1"
purpose = "Bear Down's picks, odds and published record"
created = "2026-12-19"
# Where it is bound, so a reader can find the code that uses it.
bound_in = ["bear_down/live/wrangler.toml"]
```

Moving a resource to another project moves its record file. Renaming the
project moves nothing, because the record lives in the project's folder
and doesn't name it.

## Renaming a project

Until the `chores rename-project` command exists
([issue](../../issues/name-mutability-rename-project-command.md)), a rename
PR does these by hand, in one PR:

1. Run the [name check](name-check.md) on the new name (NAM-105).
2. Move the folder and rename its packages (NAM-001, NAM-002).
3. Change `name` in its `docs/project.toml` and every path that names the
   folder (workflow path filters, mise config, links).
4. For each host people use, add the new `<name>.jimhillr.com` host, keep
   the old one as a redirect and retire it ([resources.md](resources.md),
   [subdomains.md](subdomains.md)).
5. Leave every resource ID, requirement prefix, rule ID, decision number
   and `HUM-` ID as it is.
6. Search the repo for the old name; what's left is history (plans,
   decisions, reviews), which is never rewritten.
