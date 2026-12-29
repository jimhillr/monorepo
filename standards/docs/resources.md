# Resources

Every live resource we run (a Cloudflare Pages project, Worker, database,
DNS record, Auth0 sign-in URL, Git branch, GitHub release) must be one we
still need, and nothing may be left behind when a resource is renamed or
removed (Jim, 2026-11-26). This page has the rules. The reasoning and the
phases that build the checks are in the
[resource cleanup plan](plans/2026-11-resource-cleanup.md).

Words used here:

- **Claimed:** a file on `main` names the resource, so we want it.
- **Kept:** live but not claimed by any project file, and listed in
  [`standards/resources.toml`](../resources.toml) under `[[keep]]` with a
  reason and a review date.
- **Retired:** given up on purpose, and listed under `[[retired]]` in the
  same file, so it can be deleted safely and its old name never comes back.
- **Orphan:** live, but not claimed, kept or retired. The weekly sweep
  reports every orphan.
- **Temporary:** rebuilt from git on demand (preview deployments, PR caches,
  branches of closed PRs), so automation deletes it without asking.

## Rules

1. **Every live resource is claimed.** Claims come from the files projects
   already have, so there is no inventory to keep in sync:

   | Kind | Claimed by |
   | --- | --- |
   | Pages project, Worker | `name` in a `wrangler.toml` |
   | D1, KV, Queue, R2 bucket, Cron Trigger | A binding or `[triggers]` entry in a `wrangler.toml` |
   | Public URL, Auth0 callback, origin, logout URL | `threat.toml` `[[surface]] url` and `[auth] callbacks` |
   | DNS record, custom domain | `threat.toml` `[[surface]] url` |
   | GitHub release | The game matrix in `.github/workflows/nightly-downloads.yml` |
   | Git branch | `main`, or the head of an open PR |
   | Anything else that must exist | A `[[keep]]` entry in `standards/resources.toml` |

   A D1 database or KV namespace also needs its own row, with a recovery
   tier, in the [backup inventory](../../reliability/docs/backups/inventory.md);
   the audit fails without one (EVL-010).

2. **Renaming or removing a resource retires the old one in the same PR.**
   Add a `[[retired]]` entry to `standards/resources.toml` for every
   resource the PR stops claiming, or a `[[keep]]` entry if it stays on
   purpose. CI fails a PR that drops a claim without one (RES-001).
3. **Retiring or keeping is Jim's call.** PR CI labels any PR that adds a
   `[[retired]]` or `[[keep]]` entry `needs-human`. Jim approving that PR is
   the approval to delete the retired resource; nothing else is.
4. **Old names stay out of the code.** No tracked file outside
   `standards/resources.toml` and dated history (plans, decisions, reviews,
   changelogs) may mention a retired `name` or `url` (RES-002).
5. **Nothing is deleted just because it is unclaimed.** An orphan gets a
   retirement PR for Jim, never a deletion. Infrastructure as code may
   delete a resource it manages, never one that holds data and, without
   Jim's approval, never one whose loss causes downtime ([infra 0003](../../infra/docs/decisions/0003-when-iac-may-delete.md)); its
   `[[retired]]` entry comes in the same PR. Anything else is deleted only
   by the cleanup workflow, only for `[[retired]]` entries past their
   `delete_after` date, in the safe order below.
6. **A kept resource is looked at again.** Every `[[keep]]` entry has a
   `review` date, and the sweep fails once it has passed, so "keep" never
   means "forever without a look".
7. **Retired entries stay after deletion,** with `deleted` set to the date
   the sweep confirmed it was gone, so the repo remembers every name we
   gave up.
8. **Every wanted resource is defined in infrastructure as code,** a
   `wrangler.toml` or an `infra` stack ([decision 0007](decisions/0007-infrastructure-as-code.md)),
   or its kind is exempt with a reason. The sweep reports the gap (below,
   "Infrastructure as code").

## `standards/resources.toml`

```toml
[[keep]]
kind = "pages"
name = "example-landing"
why = "Jim's hand-made landing page, not in the repo."
review = "2027-05-26"              # the sweep fails after this date

[[retired]]
kind = "pages"                     # pages | worker | d1 | kv | queue | cron | dns | container | auth0-url | branch | release
name = "cahokia-web"
url = "https://cahokia-web.pages.dev"   # every address it answered on
replaced_by = "jimhillr-cahokia"   # empty when nothing replaces it
match_name = true                  # false: RES-002 looks only for the url
why = "Renamed to the jimhillr-{project} scheme."
retired = "2026-11-27"             # the date of the PR that adds the entry
delete_after = "2026-12-04"        # at least 7 days later; remove the entry before then to undo
deleted = ""                       # set once the sweep confirms it is gone
```

A retired infra definition uses the OpenTofu resource type as its `kind`
(such as `github_repository_ruleset`) unless the type defines one of the
kinds above, and its address name as `name`.

The file holds no secrets: names, addresses and dates only.

## Infrastructure as code

Claiming a resource says we want it; defining it in IaC says how it is set
up, so it can be rebuilt without the dashboard ("Part 6" of the
[resource cleanup plan](plans/2026-11-resource-cleanup.md)). The `[iac]`
table in `standards/resources.toml` says which kinds must be defined:

```toml
[iac]
managed = []                       # kinds whose unmanaged resources fail the sweep

[[iac.exempt]]
kind = "branch"                    # a kind the sweep lists
why = "Git branches are made by pushes; there is nothing to define."
review = "2027-05-28"              # the sweep warns after this date
```

A resource counts as defined when a `wrangler.toml` declares it or an
infra stack's synthesized `infra/out/<stack>/main.tf.json` defines it
(both are claims from `resources.sh claims`; a release tag is a claim but
not a definition). The sweep adds these findings beside the statuses:

| Finding | Meaning | Red |
| --- | --- | --- |
| `unmanaged` | A `claimed` or `kept` resource of a kind that isn't exempt, and no IaC defines it (a `[[keep]]`, a DNS record claimed only by a `threat.toml` url) | only for a kind in `managed` |
| `drift` | The newest [infra drift report](../../operate/docs/runbooks/infra-drift.md) names resources in a stack whose live settings differ from IaC | only when the stack holds a kind in `managed` |
| `drift-unchecked` | That report says the stack couldn't be checked | no |
| `exempt-overdue` | An `[[iac.exempt]]` entry past its `review` date | no |

The drift check runs after the sweep, so the sweep reports the previous
week's result. Orphans and retired resources get no IaC
finding: they are already findings of their own. Onboarding a kind moves
it into IaC and adds it to `managed` in the same PR, so unmanaged becomes
an error for it.

## Safe deletion order

A retired resource is deleted from the outside in, so nothing ever points
at a name someone else could claim. A freed `*.pages.dev` name that an
Auth0 callback still trusts would let a stranger receive our users'
sign-in codes.

1. **Stop new deploys.** The rename PR has merged and the new resource is
   serving.
2. **Remove inbound references.** Auth0 callback, origin and logout URLs;
   DNS records and custom domains; PostHog allowed hosts; links in the repo
   (RES-002 blocks those). While no workflow can read Auth0, the retirement
   PR adds a human issue in `issues/human/` for Jim to remove the Auth0 URLs,
   and deletion waits until that file is gone.
3. **Delete the resource.** For Pages, delete the project, which removes
   every deployment and preview alias with it. For a Containers
   application, delete it by id once no instance runs; its Durable Object
   class goes after, in a PR with a `deleted_classes` migration (deleting
   the class while an application is bound to its namespace can fail the
   deploy). For a data store (D1, KV), first export a dump to a workflow
   artifact kept 90 days.
4. **Remove what protected it.** Cloudflare Access applications for the old
   hostname go last, so private content is never public in between.
5. **Verify.** The next sweep confirms it is gone, and `deleted` is set.

The weekly
[All Retire Resources](../../.github/workflows/all-retire-resources.yml)
run does steps 3 and 5 for Pages projects, Containers applications
and Workers, the kinds the deploy token may delete (Pages Write,
Containers Write, Workers Scripts Write; `chores retire-approved` plans
it, the workflow deletes). For a Worker it also does step 2 for its
custom domains, and goes in this order: the Containers applications
bound to its Durable Object namespaces, then its custom domains, then the
Worker with `force=true`, which deletes its Durable Object namespaces
with it (so retire a Worker only when its Durable Objects hold nothing
to keep). It deletes only `[[retired]]` entries past `delete_after`,
only from the default branch (a manual run is a dry run unless `dry_run`
is false), and holds an entry, as a hard stop, while:

- its `name` is still claimed on `main` for the same kind (a Worker of the
  same name is no claim on the Pages project; a `[[containers]]` `name` in
  a wrangler.toml claims a Containers application);
- its `replaced_by` is set but nothing on `main` claims that name;
- the Pages project had a production deployment in the last 7 days, or a
  production deployment's date can't be read;
- the Containers application still has an instance active, starting or
  scheduling, or the listing doesn't say how many;
- the Worker has a custom domain that isn't a `[[retired]]` entry of its
  own (matched by its `url` host) past `delete_after`, or a Containers
  application bound to its namespaces that isn't deleted in the same run,
  or it has Durable Objects and an application's namespace can't be read;
- any open human task (an `issues/human/` file) names its `url` or host,
  or its `name` as a whole word unless `match_name = false`. This is how
  step 2 waits for a person: the retirement PR adds a human task to remove
  the Auth0 URLs, and deletion starts once that file is deleted;
- its kind's resources (Pages projects, Containers applications, Workers
  with their custom domains and Durable Object namespaces) couldn't be
  listed at all.

A retired custom domain (`cloudflare_workers_custom_domain`) is removed
with its Worker, or by the infra apply that stops defining it; the run
lists it as gone once no Worker has its host. Every other kind (D1, KV,
DNS) is listed in the run summary as
"delete by hand" and follows a runbook, such as
[Delete old Pages projects](runbooks/delete-old-pages-projects.md), until
the token gets that permission. Step 4 (Access applications) is by hand
too; today no retired resource has one.

## Temporary resources

These are rebuilt from git, so automation deletes them without asking and
lists what it deleted. Our own [job engine](../../operate/job_engine/README.md)
deletes Pages deployments every day at 06:50 UTC, and pane's **Temporary
resources** light says how many. The weekly `all-retire-resources.yml`
workflow deletes closed PRs' branches (rules in `chores retire-temporary`,
through `all-delete-branches.yml`); run it by hand from the Actions tab for a
dry run:

| Resource | Rule |
| --- | --- |
| Pages preview deployments | Previews go after 14 days (pull requests make none, so none is kept for an open one). Production deployments other than the current one go after 30 days. |
| A trial's own `s1` resources | A trial that makes a throwaway Worker or database (`s1`, made-up data) deletes it at the end of the same run, and touches only names that are `s1` resource IDs and that it made itself. |
| Actions caches of a PR | None: only runs on `main` save caches (`save-if` and `cache_save` in the workflows). |
| Superseded and idle Actions caches | Daily, `all-prune-actions-storage.yml` keeps only the newest `v0-rust-` cache of each family and `release-` cache of each project on each ref, and deletes any cache not restored for 3 days, then those restored longest ago until 80% of the budget is left, so the pool stays under its budget and current caches aren't evicted. |
| Branches of merged or closed PRs | Deleted 7 days after the PR closes (GitHub keeps the commits and a "Restore branch" button). |
| Branches with no PR | Listed after 14 days; the weekly digest asks Jim before deleting, since one could hold unfinished work. |
| Workflow artifacts | Every `upload-artifact` sets `retention-days` of 7 or less, except review decks (90) with a comment saying why (RES-003). Smoke-test reports keep 2 days, and the daily prune deletes any older ones. |

## Renaming a resource

A short checklist for the PR that renames (or removes) a Pages project,
Worker, binding, URL or release:

1. Make the change in the claiming file (`wrangler.toml`, `threat.toml`,
   the release matrix).
2. Add a `[[retired]]` entry for the old name with every `url` it answered
   on, `replaced_by`, `why`, `retired` (today) and `delete_after` (at least
   7 days later).
3. Remove every mention of the old name and address from the code, docs
   and tests (RES-002 lists any left).
4. List in the PR description the inbound references outside the repo that
   must go before deletion: Auth0 URLs, DNS records, PostHog allowed hosts,
   bookmarks or links Jim shared. Add a human issue with a runbook for any
   only a person can remove.
5. Let CI label the PR `needs-human`. Jim's approval of it is the approval
   to delete the old resource once its `delete_after` date has passed.

## Checks

All in [`standards/scripts/resources.sh`](../scripts/resources.sh), tested
in `jimhillr/workflow_tests/tests/resources_tests.rs`.

| Check | Where it runs | What it does |
| --- | --- | --- |
| RES-001 a dropped claim needs an entry | `mise run //:audit` when it has a base: PR CI and pushes to `main` (`AFFECTED_BASE`), and the pre-push hook (`RESOURCES_BASE`) | Lists the claims on the commit where the branch left the base (their merge base) and in the working tree (`resources.sh claims [REF]`); each one that disappeared needs a `[[retired]]` or `[[keep]]` entry. So a branch behind `main` answers only for what it drops itself, not for claims that landed since. GitHub PR CI checks out the branch merged with `main`, so there it checks the merged result as of that run |
| NAM-203 one owner per resource | `mise run //:audit` | `chores name-mutability` fails two `wrangler.toml` files that name one Worker, Pages project or Container application, such as two branches that claimed the same new one ([name-mutability.md](name-mutability.md)) |
| RES-002 no references to retired names or addresses | `mise run //:audit` | Searches every tracked file except `standards/resources.toml`, plans, decisions, reviews, retros, issue files and changelogs for each retired `url`, and for the `name` as a whole word unless the entry sets `match_name = false` (for a name that is also an ordinary word, such as a project name) |
| RES-003 artifact retention of 7 days or less | `mise run //:audit` | Every `actions/upload-artifact` step sets `retention-days` of 7 or less, or has a `# RES-003:` comment in the step saying why it keeps longer |
| RES-004 entries are well formed | `mise run //:audit` | Known `kind`, the required fields, dates as `YYYY-MM-DD`, `delete_after` at least 7 days after `retired`; the `[iac]` table names only kinds the sweep lists, each exemption has `why` and `review`, and no kind is both managed and exempt |
| `needs-human` on new entries | PR CI, **Resource entries** job | `resources.sh new-entries BASE` lists the `[[retired]]` and `[[keep]]` entries a PR adds; the job lists them in its summary and labels the PR `needs-human` |
| Weekly sweep for orphans, overdue keeps, failed deletions, unmanaged resources and drift | [All Security Scans](../../.github/workflows/all-security-scans.yml), first step of the `threat-live` job, Mondays | `resources.sh sweep` lists what is live and `chores sweep` sorts it (below); the report is in the run summary and the `threat-live` artifact (`report.json`, kept 7 days) |

What the claims are, per kind: a `wrangler.toml` gives `pages` or `worker`
by its `name`, `d1` by `database_name`, `kv` as `<worker>/<binding>`, `r2`
by `bucket_name`, `queue` by queue name and `cron` as `<worker>/<schedule>`;
a project's `RELEASE_TAG` gives `release`; an infra stack's
`infra/out/<stack>/main.tf.json` gives each resource it defines, so
removing a definition needs an entry too. A retirement entry uses the same
`kind` and `name`.

### The weekly sweep

`resources.sh sweep` reads, with the read-only Cloudflare token and the
workflow's `GITHUB_TOKEN`, every Pages project (with its deployment
count), Worker, Cron Trigger, D1 database, KV namespace, Queue, DNS record
(once a zone exists), branch, release and Actions cache (one row per ref),
and each stack's result in the job runner's newest infra drift report, into
`live.json`. A kind a token can't read is a warning, not a failure,
and retired entries of that kind are left alone. `chores sweep` then gives
each one a status:

| Status | Meaning | Red |
| --- | --- | --- |
| `claimed` | A claim names it, or it is `main`, an open PR's branch or cache, a branch under 14 days old with no PR yet, or a DNS record for a `threat.toml` `[[surface]] url` host | no |
| `kept` | A `[[keep]]` entry before its `review` date | no |
| `keep-overdue` | A `[[keep]]` entry past its `review` date | yes |
| `retired-pending` | A `[[retired]]` entry up to its `delete_after` date | no |
| `retired-still-live` | A `[[retired]]` entry still live after `delete_after`: the deletion failed | yes |
| `gone` | A `[[retired]]` entry with no `deleted` date that is no longer live: set `deleted` | no |
| `temporary` | A branch of a closed PR, or caches of a closed PR or deleted branch (phase 2 deletes them) | no |
| `no-pr` | A branch with no PR, last changed over 14 days ago: the digest asks Jim | no |
| `orphan` | Anything else live: open a retirement (or keep) PR for Jim | yes |

A claim wins over an entry: a retired name that is claimed again is
`claimed`, and the cleanup workflow will refuse to delete it. The sweep
never changes anything.

## Cost

$0. The checks read only files in the repo, and the sweep reads the
Cloudflare and GitHub APIs with the existing read-only token on standard
GitHub-hosted runners. Deleting retired resources frees free-tier room
(Pages project slots) rather than using it.
