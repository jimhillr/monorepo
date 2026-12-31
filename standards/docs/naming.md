- All projects MUST be snake_case.
- A project's directory name MUST either exactly match its Cargo package name, OR the package name MUST equal the parent directory name joined with the directory name using an underscore (e.g., a project at `cookbook/core` may use package name `cookbook_core`).
- All deployments MUST be kebab-case.
- All Proof of Concept projects must begin with poc (ie: poc_project_name)

`mise run //:audit` fails with NAM-001 on a project directory that isn't
snake_case, NAM-002 on a Cargo or npm package name that matches neither
rule above, and NAM-004 on a project whose package name or path says `poc`
or `proof` without the `poc_` prefix (`standards/scripts/project-check.sh`).

A name people see (a product, a feature, a slogan, a domain, a published
package) also needs a trademark and language check before it ships:
[name-check.md](name-check.md) (NAM-101 to NAM-106).

Every name must be changeable (Jim, 2026-12-19): a resource whose vendor
won't rename it, such as a D1 database, is named by a random resource ID
with a record of what it is for, and a project renames in one PR:
[name-mutability.md](name-mutability.md) (NAM-201 to NAM-212).

## Cloudflare Pages projects

A Pages project's name is fixed once it exists, so a new one is named by
a resource ID (`jhr-sv-p1-<id>`, NAM-202 in
[name-mutability.md](name-mutability.md)) from `chores resource-id new
--type sv --lifecycle p1`, with its resource record. The existing projects
keep the `jimhillr-<project>` rule below until they move (NAM-207); they
are listed in [standards/fixed-names.toml](../fixed-names.toml), and
`chores name-mutability` fails any other Pages project, Worker, D1
database, R2 bucket or queue whose name isn't a resource ID.

Every Cloudflare Pages project made before that rule is named
`jimhillr-<project>` (Jim, 2026-11-26), where `<project>` is the top-level project directory in
kebab-case: `cahokia/cloudflare` deploys `jimhillr-cahokia` and
`controlled_chaos` deploys `jimhillr-controlled-chaos`. The name is the
`name` in the project's `wrangler.toml`, and the site is served at
`https://jimhillr-<project>.pages.dev`, which is the project's `DEPLOY_URL`.
When one top-level project deploys a second site, the second Pages project
is named after that site's own app, in kebab-case. Blue Eel had one beside
`sparkhill/cloudflare`'s `jimhillr-sparkhill` until its Worker
(`sparkhill/blue_eel_manage_worker`) took over serving it.

A `*.pages.dev` subdomain is global across all Cloudflare accounts. When
another account already has `<name>.pages.dev`, Cloudflare quietly gives a
new project a random suffix instead (our first `pane` project got
`pane-dbc.pages.dev`), so the deploy URL no longer follows from the name. The
prefix keeps our names out of everyone else's way.

A deployed site may also be served at `<name>.jimhillr.com`, where `<name>`
is its Pages project name without `jimhillr-`: [subdomains.md](subdomains.md)
(SUB-002).

`free-tiers.sh check` (part of `mise run //:audit`) fails with FT-006 on a
Pages project named neither by a resource ID nor with the prefix, and
`free-tiers.sh pages-project` refuses to create one.

## Requirement prefixes

Each project's product requirements use IDs made of a short prefix and a
number, such as `COOK-001` (see [evals.md](./evals.md)). A prefix is two to
five uppercase letters, belongs to one top-level project (its sub-projects
share it), and is never reused, even after the project is removed. Add a
row here before a project's first requirement. Each requirement's file is named
by its ID, `docs/requirements/COOK-001.md`, once its project is split
([evals.md](./evals.md#format)).

| Project | Prefix |
| --- | --- |
| access | `ACCS` |
| athenaeum | `ATHN` |
| auth_sdk | `AUTH` |
| av4 | `AVF` |
| bear_down | `BEAR` |
| bogan | `BOGN` |
| cahokia | `CAHO` |
| controlled_chaos | `CHAOS` |
| cookbook | `COOK` |
| cued | `CUED` |
| design_system | `DSGN` |
| evals | `EVAL` |
| feedback | `FDBK` |
| forge | `FORG` |
| homer | `HOME` |
| infra | `INFR` |
| jimhillr | `JIMH` |
| luggage | `LUGG` |
| my_lang | `LANG` |
| operate | `OPER` |
| pane | `PANE` |
| pay | `PAY` |
| me | `ME` |
| product_db | `PRDB` |
| profiles (removed 2026-12-07; never reuse) | `PROF` |
| psy_ents | `PSYE` |
| reliability | `RELY` |
| royalty | `ROYL` |
| secrets | `SECR` |
| sparkhill | `SPRK` |
| sponsor | `SPON` |
| standards | `STND` |
| starcraft | `STAR` |
| telemetry | `TELE` |
| tofu_state | `TOFU` |

`EVL` is taken by the `evals check` finding codes (`EVL-001` and up), so
it is not a project prefix. `JIMH`, the `jimhillr` project's prefix, covers
repo-wide process requirements such as change failure rate and lead time.
It replaced `MONO` when the `monorepo` folder was renamed, before any
`MONO` requirement existed.
