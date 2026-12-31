---
name: open-pull-request
description: Branch, commit, and open a pull request in this monorepo the way it expects - always as a draft, marked ready for review only once the agent judges it ready for a human. Use whenever you are about to push changes or open, update, or ready a PR in this repo.
---

# Open a pull request

## Before pushing

1. Work on a new branch with a unique, descriptive name, for example
   `<agent>/<short-issue-slug>` (`claude/fix-homer-parser`). Never push to `main`.
2. Set up the git hooks from **Dev commands** in `AGENTS.md` before your
   first commit. They run the CI task in every project your commit or push
   touches, so a commit or push that goes through has passed what PR CI
   checks. Fix every failure they report, and never skip them. If a tool
   can't be installed in your sandbox, follow the fallback in
   `standards/docs/git-hooks.md` and run the CI task by hand. CI on `main`
   may itself be red; judge your change by whether *your* projects pass.
3. Finish several to-dos of the same project in one PR, not a PR each (Jim,
   2026-12-30; "How much goes in one PR" in
   `standards/docs/pull-requests.md`), a commit for each. If the change is
   only documents it gets no CI, so its hooks must run here. Don't commit build output, secrets, or local
   editor settings.
4. Don't open a new automated-task PR while another agent-authored PR is still
   open; finish that one first.
5. If the PR adds or changes a requirement, change nothing else but the
   `evals.toml` entries that check it. Each requirement is its own file,
   `<project>/docs/requirements/<ID>.md`: `evals requirements new` writes
   the next one, and a dropped one gains `retired`, never deleted. A project
   that still has `docs/requirements.md` keeps using that one. The format
   and which layout to use are in `standards/docs/evals.md`
   ("Requirements").
6. If the PR renames or removes a resource (a Pages project, Worker,
   binding, URL or release), follow "Renaming a resource" in
   `standards/docs/resources.md`: add a `[[retired]]` entry for the old one
   to `standards/resources.toml` in the same PR, and list in `## Details`
   the inbound references outside the repo (Auth0 URLs, DNS records,
   PostHog hosts, shared links) that must go before it is deleted.
7. Only if you are opening a GitLab MR (instead of a GitHub PR, e.g. when
   GitHub is unavailable), run `chores mr-budget` first. It counts today's
   (UTC) agent MRs against `[budgets] gitlab_prs_per_day` and exits 1 at
   the limit: then don't open one. Wait for 00:00 UTC or add the work to an
   open MR. Pass `--lift <link>` only with a link to Jim's own message
   lifting the limit. Run `chores forge minutes --month` too, and don't open one
   when it exits 1: GitLab's CI minutes for the month are spent.

## Open it as a draft

Always open the PR as a **draft**, against `main`, and on **one forge only**
(never open both a GitHub PR and a GitLab MR for the same branch). Write the
description as "Pull request descriptions" in `standards/docs/pull-requests.md`
says (Jim, 2026-11-27), following `.github/pull_request_template.md`:

1. The attribution lines your platform requires, if any, first.
2. `## Attention`: the attention tags, one requirements, one cost, one
   risk and one docs tag, from `chores badges` (never written by
   hand).
3. `## What changed`: at most 50 words.
4. `## Why`: at most 50 words, with any engineering tradeoffs.
5. `## Cost changes`: under 25 words, or `None.`
6. `## Risk changes`: under 25 words, or `None.`
7. `## Screenshots`, only when the PR changes what users see (Jim,
   2026-12-09): each changed page before and after, at phone and desktop
   sizes, or `None.` and why nothing visible changes. Serve the branch,
   run `chores screenshots capture --page <name> --after <local url>
   --before <live url>` per page, then `chores screenshots publish --out
   /tmp/shots.md` before you push, and pass `--screenshots "$(cat
   /tmp/shots.md)"` to `pr-body` ("Screenshots" in
   `standards/docs/pull-requests.md`).
8. `## Details`: everything else: the issue it addresses (the issue file
   it deletes, or the `TODO`/`FIX` comment), how it was tested (the hooks
   passed, or which commands you ran by hand and their result, and any
   check you couldn't run), anything a reviewer should look at closely,
   and links to the committed plan, decision, issue file or doc. Put long
   explanations in those files, in the same PR, never in the description.

Build it with the `pr-body` command rather than by hand. It writes that
shape and exits 1, printing the PR-001 warnings, until every section is
there and within its word limit, so the description is right before the
PR exists:

```bash
cargo run --quiet --manifest-path chores/Cargo.toml -- pr-body \
  --login <github login> --requested-by <name> --thread-url <project thread link> \
  --what "<what changed, at most 50 words>" \
  --why "<why, and tradeoffs, at most 50 words>" \
  --cost "<under 25 words; leave the flag out for None.>" \
  --risk "<under 25 words; leave the flag out for None.>" \
  --details "<issue it closes; hooks passed, or what you ran; checks that didn't run; review notes; links>" \
  --footer "<closing lines your platform asks for>" --out /tmp/pr-body.md
```

Pass the attribution and footer exactly as your platform's instructions
give them, and leave out the flags it doesn't ask for. Your judgment is
only the words. Send the printed body as the PR description.

Push the branch to both forges with `chores creds push` (which sends GitLab
`-o ci.skip` so GitLab CI minutes aren't spent), then open the draft PR on
**one forge only** — GitHub by default, with `chores creds pr --title "<title>"
--body-file /tmp/pr-body.md` (Dev commands in `AGENTS.md`). Free GitHub Actions
checks run there and reviewers approve there; once approved and green, the
merger service (`forge/merger`) merges the same squash commit onto `main` on
**both** forges automatically (see "One forge per pull request" in
`standards/docs/pull-requests.md`). Do not also open a GitLab MR for the same
branch.

The **Attention** section comes from `chores badges --base origin/main`
(commit first so the diff is complete): 🔴 `must-requirement-changed`,
🟡 `requirement-changed` or 🟢 `requirements-unchanged`; 🟠
`cost-changed` or 🟢 `cost-unchanged`; 🟠 `risk-changed` or 🟢
`risk-unchanged`; 🔵 `docs-only` (every changed file is docs,
plans included), 🟢 `docs-changed` or 🟢 `docs-unchanged` ("Attention tags" in
`standards/docs/pull-requests.md`). Never edit the tags by hand. When a
later push changes which files the PR touches, run `chores badges` and
replace the section. A red requirement tag means the PR gets
`needs-human` and waits for Jim. The Cost changes and Risk changes
summaries are your words on what actually moves; the tags only say which
files changed.

The **PR summary** check (PR-001) warns when a section is missing or
empty, a summary is over its limit, or a tag is unknown; fix the
description (`pr-body --check <file>` checks an edited one), and it reruns
on the edit.

## Mark it ready for review

Mark the PR ready for review once **all** of these hold:

- The change is complete for the issue; nothing is left as "follow-up" unless
  it's recorded as an issue file tagged `[agent-generated]` in an `issues/`
  folder.
- CI for the changed projects passes on the PR's head commit.
- For a Rust change, the code quality ratchet passes for each changed
  project (**Dev commands** in `AGENTS.md`), and no new waiver lacks a
  reason (QUAL-501, QUAL-504).
- The `TODO`/`FIX` you fixed is removed and docs are updated.
- A renamed or removed resource has its `[[retired]]` entry and its
  inbound references listed (step 5 of "Before pushing").
- You've re-read the full diff and would be comfortable with a human reviewing it.
- The description has the Attention, What changed, Why, Cost changes,
  Risk changes and Details sections, and the PR summary check shows no
  warning.

Ready for review hands the PR to a human; it is not approval.

Right before you ask Jim about the PR, every time you ask, run
`chores creds change ask <branch>` (**Dev commands** in `AGENTS.md`). Ask
only when it exits 0, with a link to the PR and any note it prints;
otherwise it says why not to ask ("Check a change right before asking
Jim" in `forge/AGENTS.md`).

## Never turn on auto-merge

The merge gate lands every approved PR with green checks, as one commit on
both forges. Never turn on GitHub auto-merge or press a merge button: a
forge-side merge writes one forge only and stops the gate (#1130,
2026-12-05). A PR labelled `cost` or `human-review`, or whose Attention
section has a red tag (`must-requirement-changed`) or `cost-changed`,
needs a human's approval ("Human review" in
`standards/docs/pull-requests.md`). That is not a check to wait for: mark
it ready once its checks are green, like any other PR, so his approval is
the last step. "Landing" in `standards/docs/pull-requests.md` has the
rules. You still never approve your own PR.

## Stacked PRs: the gate lands them bottom first

Don't stack unless you have to (Jim, 2026-12-08): branch from `main` and
keep each change independent of other open work. If your PR truly must be
one of a stack (its branch is built on another PR's branch), open every PR against `main`, list the stack in the top PR's description
(`Stack: #a, #b, #c`, lowest first), and mark each ready once it is green.
Jim can approve them in any order; the gate holds each until the ones below
it land. After a lower PR lands, don't merge `main` into the branches above
it: the gate merges them from the lower PR's head, so their checks and
approvals stand. The rules are under "Stacked pull requests" in
`standards/docs/pull-requests.md` (forge decision 0011).

## Working on a PR that already exists

Before you start any work on an existing PR (a reviewer's changes, a CI fix,
a merge from `main`, any push), **convert it back to draft first** (Jim,
2026-11-26), and turn off its auto-merge if anyone turned it on
(`gh api -X DELETE repos/jimhillr/monorepo/pulls/<n>/ccr/auto_merge`). Do the work, then mark it ready for review
only once it
meets every point of the list above, including green checks on the new head
commit. Move the PR back to draft too if it stops meeting the list for any
other reason.

Never approve your own PR. Once it is mergeable as defined in
`standards/docs/pull-requests.md` (not a draft, no conflict, an approving
review on the head commit, green checks), you may squash-merge it yourself
instead of waiting for the PR triage task.
