# Docs live in their domains

Jim, 2026-11-28: "I think there are a ton of conflicts because too many
things are being stored in standards. We should have things stored in
their domains and standards should just reference them."

**Status:** phase 1 in review. Docs only, so it can merge on GitLab
before the code gate is ready.

## The problem

Almost every MR edits the same few shared files, so parallel MRs conflict
and the rebase watcher keeps redoing them. Counted from `git log` since
2026-11-25 (about 1,170 commits) and the open GitLab MRs:

| File | Commits touching it | Open MRs touching it | Why it is touched |
| --- | --- | --- | --- |
| `AGENTS.md` | 64 | !14, !20, !22 | every new rule from Jim is a bullet here, 330 lines of them |
| `standards/docs/decisions/README.md` | 28 | !14 | every decision adds a row, and takes the next global number |
| `standards/docs/README.md` | 28 | !22 | every new standards doc or plan adds a link |
| `standards/docs/glossary.md` | new | !22 | every new term |
| `standards/docs/tech-radar.md` + `radar.json` | 24, 23 | | generated page plus its data |
| `standards/docs/pull-requests.md`, `evals.md`, `free-tiers.md`, `mise.md` | 15-23 each | | domain rules kept in standards |

Two causes:

1. **Shared lists edited by hand.** A table row or bullet per item means two
   MRs that add items both edit the same lines. Global decision numbers make
   it worse: two MRs pick the same free number (there are already two
   `0007` records), and one has to renumber.
2. **Domain content kept in standards.** Cost, evals, infra, security,
   forge and money rules and plans sit in `standards/` and `AGENTS.md`
   instead of in the project that owns them, so unrelated domains share
   files.

The issue files already solved this for tasks (decision 0006): one file
per item, in the project that owns it, and a generated list. This plan
applies the same idea to decisions, plans, rules and runbooks.

## The rule

**Content lives in the project that owns it; standards and `AGENTS.md`
only link to it.** "Owns" is domain sense 3 in the glossary: the project
whose area it is, such as `cost`, `evals`, `forge`, `deploy`, `infra`,
`secrets` or `risk`.

- **Decisions** go in `<project>/docs/decisions/NNNN-slug.md`, numbered
  within that project from `0001`. Cite them with the project name:
  "deploy 0001". `deploy`, `forge` and `risk` (bug bounty, !18) already
  do this.
- **Plans, runbooks and retros** go in `<project>/docs/plans/`,
  `<project>/docs/runbooks/` and `<project>/docs/`.
- **Rules for agents** that apply only inside one project go in
  `<project>/AGENTS.md`, with a `<project>/CLAUDE.md` holding `@AGENTS.md`
  so Claude Code loads it when it works in that folder (as the root
  `CLAUDE.md` does). The root `AGENTS.md` keeps ground rules, rules every
  agent needs wherever it works (one line and a link each), and how
  agents run threads.
- **`standards/` keeps only what is truly repo-wide**: coding, naming,
  testing, documentation and review standards, planes and kinds, the
  glossary and the tech radar. A standards page about a domain is a short
  pointer to the owning project's page.
- **Indexes are generated, not edited.** A list of decisions, plans or
  rules across projects is printed by a `chores` command from the files
  themselves, never kept by hand. Until that command exists, an index
  lists folders (one link per project), not items, so adding a record
  never touches it.
- **Existing repo-wide decisions 0001 to 0031 stay where they are**, so no
  link breaks and no record is rewritten. Their log in
  `standards/docs/decisions/` is closed to new domain decisions; only a
  truly repo-wide standard gets a new number there.

### Where things go today

| Content now in standards or `AGENTS.md` | Owning project |
| --- | --- |
| Vendors, free tiers, cost check, financial ledger, money, GAAP, actual spend (`cost.md`, `free-tiers.md`, `money.md`, `standards/money/`) | `cost` |
| Evals, requirements, verdicts (`evals.md`, eval engine plan) | `evals` |
| Dashboard settings in IaC, resource cleanup (`infra.md`, resource cleanup plan, IaC runbooks) | `infra` |
| No secrets in git, second approval, rotation (`secret-rotation.md`, credential runbooks) | `secrets` (once !20 merges; `infra` until then) |
| Security checks, bug bounty, end-user protection (`security.md`) | `risk` (folder made by !18) |
| The threat check and its plan (`threat.toml` format, threat check plan) | `threat`, the threat-check project inside the risk domain |
| PR drafts, descriptions, labels, review, merge, lifecycle, branch cleanup (`pull-requests.md`, PR rules in `AGENTS.md`) | `forge` |
| Feedback on every change (deploy feedback plan), Pages names | `deploy` |
| Design system plan | `design_system` |
| jimhillr.com plan | `jimhillr` |

Coding, naming, testing, docs, planes and kinds, the glossary, the tech
radar, code quality, web checks and the agent thread rules stay in
`standards/` or the root `AGENTS.md`.

## Phases

Each phase is a set of small docs-only MRs, one owning project per MR,
so a conflict only ever involves one domain.

1. **The rule (this MR).** The rule in `AGENTS.md`, this plan, the
   decisions README pointing new decisions to the owner, and the issue
   files for the later phases.
2. **Rules out of `AGENTS.md`.** Move each domain's bullets into
   `<project>/AGENTS.md` and leave a one-line pointer in the root file only
   for rules every agent needs. One MR each for `cost`, `forge`, `infra`
   and `evals`. Each MR waits until no open MR edits the same lines.
3. **Docs and plans out of `standards/docs/`.** `git mv` each domain page,
   plan and runbook into its owner, update the links, and leave the
   standards page as a two-line pointer. One MR per owning project.
4. **Generated indexes.** `chores docs index` prints every
   `*/docs/decisions/`, `plans/` and `runbooks/` item with its title and
   status, for pane and for agents; the standards README and the decisions
   README link to it instead of listing items. This is code, so it waits
   for the GitLab code gate.
5. **Glossary per term.** One file per term in `standards/docs/glossary/`,
   or in the owning project for domain terms, with the single page
   generated, so new terms stop conflicting. After !22 merges.

## Downsides

- **Rules are in more places.** An agent working across projects must read
  several `AGENTS.md` files. The root file keeps one-line pointers for
  every rule that applies everywhere, and the nested files load
  automatically in Claude Code.
- **Moves can break links and conflict with open MRs once.** Each move is
  one domain at a time, waits for open MRs on the same lines, and leaves a
  pointer at the old path.
- **Two numbering schemes.** Old repo-wide decisions keep 0001-0031;
  new ones are numbered per project and cited with the project name.

## Cost

$0 now, at 5x and at 100x projects: Markdown moves and, in phase 4, one
`chores` command on the existing CI runners. Claude Code effort is a few
small MRs per phase. Fewer conflicts should save the rebase work that each
conflict costs today.
