# Audits

An audit is a deep, read-only look at one thing in the repo or in
production that writes what it finds as issue files and a short report,
without opening a merge request of its own. Audits exist to use Claude
credits the forge write budgets leave idle (Jim, 2026-11-29: "if our PR
budget is too slow to use all the credits, we should establish processes
that need credits but don't result in significant PR traffic (things such
as audits, deep reviews of existing patterns, reconciliation of design
flaws, etc...)"). Why this design was chosen is in
[decision 0036](decisions/0036-audits-for-spare-credits.md).

Audits are what the [agent actors](actors.md) run: each actor picks
audits from this catalog for the projects in its scope. The procedure is
the [`run-an-actor`](../../.agents/skills/run-an-actor/SKILL.md) skill.
This page is the catalog and the rules every run follows.

## Rules

- **No forge writes (AUD-001).** An audit thread never pushes, opens a
  branch or merge request, comments, or files a forge issue, on any host.
  Reading (a clone, a fetch, the API) is fine. So audit threads don't
  count toward the write budgets in `standards/reviewers.toml`
  (`threads`, `prs_per_day`, `writes_per_hour`).
- **Findings go to the inbox (AUD-002).** Each audit leaves one folder,
  `/mnt/project-files/audits/inbox/<YYYY-MM-DD>-<actor>-<audit>-<target>/`, with
  `report.md`, `findings.patch` (one local commit made with
  `git format-patch`, holding the issue files and the report at its repo
  path) and, written last, an empty `READY` file. A folder without
  `READY` is still running or was abandoned.
- **One harvest MR a day (AUD-003).** Once a day the harvest (the second
  half of the skill) applies every `READY` patch onto a fresh branch and
  opens one MR, "audits: findings from <date>". Audits never make their
  own MRs, so the whole process costs at most one new MR a day.
- **At most 10 issue files per audit (AUD-004).** The ten most useful
  findings become issue files with `chores new-issue` (most of them
  `backlog`); the rest go under "Smaller notes" in the report. A finding
  that already has an issue file updates nothing and is listed as
  "already tracked" with its path.
- **Reports live with what they audit (AUD-005).** The report is
  committed at `<target>/docs/audits/<YYYY-MM-DD>-<actor>-<audit>.md`,
  or at `standards/docs/audits/` for a repo-wide audit, and names its
  actor. Those folders are the actors' memory and the rotation record.
- **Urgent end-user risk can't wait (AUD-006).** A finding that puts end
  users at risk now (a live security hole, exposed personal data, a
  leaked secret) is reported to the coordinator at once, with the
  evidence, instead of waiting for the harvest. Everything else waits.
- **Deep, not wide (AUD-007).** An audit reads everything in its scope and
  checks claims against the code or the live site rather than skimming.
  That is the point: the credits are there to be spent on care.

## Catalog

Each audit has an id, what it targets, and what it checks. "Product"
audits target a product-tier project (decision 0019) and count toward
the product share (decision 0013).

### Product audits

| Id | Target | What it checks |
| --- | --- | --- |
| `live-ux` | one deployed product | Walk the live site on a phone and a desktop viewport with Playwright: every page and main flow, broken links, console errors, layout faults, accessibility (axe), and the [web standard](web.md) rules. Screenshots go in the report folder in the inbox, not in the patch. |
| `requirements-reality` | one product | Each requirement in its `evals.toml` and docs against what production and the code actually do: requirements with no eval, evals that pass without checking real content, features shipped with no requirement. |
| `user-docs` | one product | The user guide (`docs/user/README.md`) against the app: steps that don't work, missing features, words users wouldn't use. |
| `risk` | one product | End-user risk ([glossary](glossary.md)): what personal data it keeps and where, sign-in and session handling, headers and CSP, dependency CVEs (`cargo audit`, `npm audit`, read-only), and its threat model against the code. |
| `anonymous-visit` | one deployed app (product or internal tool) | Visit it as someone who has never signed in: a fresh browser profile with no cookies, phone and desktop viewports, starting from its home page, a deep link and a search-style link. [Security rule 11](security.md#rules): `/` answers `200` on our host with a landing page and a Sign in button, nothing redirects to a sign-in page on its own, and a deep link shows the landing page or an in-page sign-in prompt on our host. Then the experience: does the page say what the app is and who it is for, what can a visitor do or read without an account, are empty states and calls to action clear, does anything dead-end at "sign in" with no reason given, is the consent prompt honest, and does nothing from behind sign-in show. Counts as product work when the target is a product. |
| `search-health` | one public product | Monthly ([WEB-513](web.md#web-5xx-search-presence-and-site-reputation)). Reads the search job's records (queries, pages, index drift, rich result errors) and the live pages: do titles and descriptions match what people search for, does each page answer it, is the content first-hand and helpful, do pages link to each other sensibly, any page Google indexes that it shouldn't or skips that it should, and any WEB-512 spam-policy risk. Never signs in to Search Console or Bing itself. |

### Cross-cutting audits

| Id | Target | What it checks |
| --- | --- | --- |
| `decision-drift` | the accepted decisions of one folder (`standards`, or a domain such as `forge`) | Each accepted decision against the repo: decided but never built, built differently, superseded but not marked, or contradicted by a later decision. Findings say which one should change. |
| `pattern-drift` | one concern across all projects (config loading, error types, Worker setup, test harnesses, auth with `auth_sdk`, deploy files, and so on) | Every way the repo solves it today, which one should be the pattern and why (with an athenaeum note where one applies), and one issue per project that should move to it. |
| `docs-truth` | one project or `standards` | READMEs, AGENTS.md files and standards against the code: commands that don't exist, stale paths, rules no check enforces, rules a check enforces differently. |
| `issue-backlog` | one project's issue files | Issues that are done, duplicated, stale or not workable as written. The patch deletes or rewrites them; it doesn't count toward the 10. |
| `cost-drift` | one project | `docs/cost.toml` and the tech radar's budgets against what the project really uses. |
| `perf-budget` | one deployed service or site | Its budgets (evals in `evals.toml`, PERF-601, and `standards/perf.toml`) against reality: warm and cold latency from outside, Worker CPU per request under `wrangler dev` and in Workers analytics where readable, bundle and wasm sizes, a Lighthouse mobile run on its live pages (WEB-3xx), and any hot path with no budget. |

The weekly [deep project review](../../.agents/skills/deep-project-review/SKILL.md)
and the [code review](../../.agents/skills/code-review/SKILL.md) are
audits too, but keep their own skills and MRs.

Add an audit to the catalog by MR when a kind of review keeps coming up.

## Picking and starting runs

Which actor runs next, and which target and audit it takes, is in
[actors.md](actors.md#who-starts-runs) and the skill.
