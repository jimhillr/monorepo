# forge: agent rules

Rules the `forge` project owns: how every pull request (merge request on
GitLab) is opened, described, reviewed, labeled, landed and driven to
closure. They apply to every PR in the repo, not only to work in this
folder. The root `AGENTS.md` keeps one pointer here ("Docs live in their
domains"). Some rules still name GitHub features;
[decision 0001](docs/decisions/0001-provider-agnostic-processes.md) makes
them provider-agnostic over time.

## Rules

- **Pull requests always open as drafts.** Mark a PR ready for review only once
  you judge it ready for human review. The `open-pull-request` skill has the
  full checklist. Don't hand a PR to a human (or present it as awaiting their
  review) until its checks are green and it is out of draft.
- **One forge per pull request (Jim, 2026-12-01).** Push the branch to both
  forges (`chores creds push`), but open the PR on **one** forge only (GitHub
  by default, via `chores creds pr`). Never open duplicate PRs/MRs on both
  forges; once approved with green checks, the merger service (`forge/merger`)
  merges the same commit onto `main` on both forges ("One forge per pull
  request" in `standards/docs/pull-requests.md`).
- **Fewer, bigger pull requests (Jim, 2026-12-30).** Several to-dos of one
  project share a PR instead of a series of small ones ("How much goes in
  one PR" in `standards/docs/pull-requests.md`).
- **Stack pull requests only when you must (Jim, 2026-12-08).** "We
  should also try hard to never stack PRs unless we have to. Try to keep
  changes as independent as possible. Sometimes we have to stack but most
  of the time we dont." Branch each change from `main` and keep it
  independent of other open work; build a branch on another open PR's
  branch only when it truly can't work without it. When you must, the gate
  lands the stack bottom first ("Stacked pull requests" in
  `standards/docs/pull-requests.md`, decision
  [0011](docs/decisions/0011-stacked-pull-requests.md)).
- **PR description sections (Jim, 2026-11-27).** "Every PR should have
  these sections: 1) What changed summary (50 words) 2) Why changed
  summary (50 words) 3) Cost changes (<25 words) 4) Risk changes (<25
  words) 5) Details (anything else agents want to include)." Above them,
  "the top most section should be 1) Attention (list of strongly enum'ed
  tags)", one of which is cost changed. This replaces the 75-word
  executive summary. So after any required attribution lines, every PR
  description has `## Attention` (the tags from `chores badges`: one
  requirements, one cost, one risk and one docs tag from a closed
  set; Jim, 2026-11-28: "state if it is only docs being updated which
  includes plans", so a PR whose every file is docs says `docs-only` and goes to the
  `docs-reviewer`, Jim for now, decision 0019), `##
  What changed` (at most 50 words), `## Why` (at most 50), `## Cost
  changes` and `## Risk changes` (under 25 each, `None.` when nothing
  changes) and `## Details` (testing, review notes, links to committed
  plans, decisions and issues). Write it with `chores pr-body`. The format
  and tags are under "Pull request descriptions" in
  `standards/docs/pull-requests.md` and in
  `.github/pull_request_template.md`; the PR summary check (PR-001) warns
  on a missing section, an unknown tag or a summary over its limit.
- **Screenshots for UI changes (Jim, 2026-12-09).** "Is it possible to
  include screenshots anytime we are changing user interfaces in the PR
  descriptions?" A PR that changes what users see has a `## Screenshots`
  section above Details: each changed page before and after, at phone
  and desktop sizes, taken with `chores screenshots capture` and stored
  with `chores screenshots publish` (a commit that adds them and one that
  takes them out, so they never reach `main`;
  [decision 0013](docs/decisions/0013-pr-screenshots.md)), or `None.`
  and why nothing visible changes. PR-001 warns when UI files change
  without it ("Screenshots" in `standards/docs/pull-requests.md`).
- **Back to draft before working on a PR (Jim, 2026-11-26).** Before an agent
  starts any work on an existing PR (a fix, a review answer, a merge from
  `main`, any push), it first converts the PR to draft, and marks it ready for
  review again only once its checks are green and it meets the
  `open-pull-request` checklist. This applies to every PR an agent works on,
  including in PR triage.
- **The gate lands every PR; never auto-merge (2026-12-05).** The merge
  gate (`forge/merger`) is the only writer of `main`: it lands an
  approved PR with green checks as one commit on both forges. Never turn
  on GitHub auto-merge or use a forge's merge button: on 2026-12-05 #1130
  merged that way on GitHub only, and the gate stopped until a
  break-glass deploy. An agent marks its PR ready once its checks are
  green, and the approval is the last step. Details are under "Landing"
  in `standards/docs/pull-requests.md`.
- **GitHub inside its documented limits (Jim, 2026-12-20).** "Design our
  system based on its actual policies and not trial and error." Before
  adding or changing anything that calls GitHub (API, git, webhooks,
  Actions), read
  [GitHub's documented limits](docs/research/2026-12-github-limits.md)
  and keep it inside the budgets of
  [decision 0019](docs/decisions/0019-github-inside-its-documented-limits.md):
  no git over HTTPS to github.com from a Worker, one call at a time and a
  second between writes, tokens kept until they expire, webhooks before
  polling, no call that is known to fail, never a second identity for
  more budget, and on any limit answer stop that identity for as long as
  GitHub asks and never retry inside the stop. Cite GitHub's docs for a
  limit and mark anything inferred.
- **Human review for red flags and cost (Jim, 2026-11-27).** "Lets make sure
  no prs with red attention flags get auto merged. Cost changes must be
  reviewed by jim", then "Lets make it needs human review". A PR with a red attention tag
  (`must-requirement-changed`) or `cost-changed`, in its diff or its
  description, or the `cost` label, is labeled `human-review` (PR-004,
  `chores gate`) until a human collaborator approves its head commit
  (Jim: "Any human collaborator is fine"); agent accounts (`-agt`),
  `jimhillr-reviewer`, bots and non-collaborators never count. It is not a
  CI check and posts no status, so CI shows only real results (Jim,
  2026-11-28). Agents and `jimhillr-reviewer` never approve it; an agent
  marks it ready once its checks are green, like any agent PR, so the
  human's approval lets the gate land it (Jim, 2026-11-28: "Yes, merge on
  my approval"). Details are under
  "Human review" in `standards/docs/pull-requests.md`.
- **Labels.** A PR that needs a person (Jim's sign-off, a manual step, an
  unsafe change) gets the `needs-human` label (Jim, 2026-11-26; it replaces
  `needs-jim`). PR CI's **Cost summary** job adds `cost` to any PR that
  changes what the repo uses or costs, and `needs-human` when it adds a
  vendor or money or raises a budget (standards/docs/cost.md). The
  Human review workflow adds `human-review` to a PR waiting for a human's
  approval and takes it off once one approves.
- **Merge rule.** The gate lands any PR, including one an agent's own
  thread opened, once it is mergeable (agents never merge by hand): not a
  draft, no merge conflict, at least one approving review on the current head commit and no outstanding
  "changes requested", and green checks. Green means every check has finished
  and passed, except a check that is also failing on the latest `main` commit
  for reasons the PR didn't cause. A pending check is never green. A PR of
  documents only gets no CI and is green without it
  ([decision 0024](docs/decisions/0024-no-ci-for-docs-only-changes.md)). Agents
  still never approve their own PRs. Details are in
  `standards/docs/pull-requests.md`.
- **Check a change right before asking Jim (Jim, 2026-12-20 and
  2026-12-23).** "You continue to tell me when things are already
  approved", and "I am pretty annoyed at how many PRs you are linking me
  that are already merged or approved." Every thread and the coordinating
  agent run `chores creds change ask <branch>`, in a clone, right before
  any ask about a change (a card, a message or a list), once for each
  change in it. Ask only on exit 0, and pass on its notes (such as "needs
  a fresh approval"). Exit 1 says why not to ask: the change landed, is
  closed, is a draft, isn't green, or is already approved on its head
  commit. Exit 2 means the relay couldn't say: try again later, don't ask.
  An agent without a clone asks the change's thread to run it. Check one
  change at a time, never a sweep of branches, which hits the relay's rate
  limit. To report a change's state instead, use
  `chores creds change status <branch>`; a change that landed before
  2026-12-23 04:57 UTC can read `closed` there, and `ask` finds it on
  `main`.
- **The reviewer account (Jim, 2026-11-27).** "A third GitHub account to
  do approvals so we can be explicit about what is being auto-approved and
  establish a process for that approver." The reviewer App
  (`jimhillr-reviewer-app`, the `forge/reviewer` Worker) approves only the
  green, unlabeled, low-impact PRs its written rules allow ("The reviewer
  account" in `standards/docs/pull-requests.md`, decision 0014); Jim
  approves the rest, and reads every merged PR afterwards on pane's
  Acknowledge page. Agents never hold or ask for its key, never remove
  a red or orange label to get a PR approved, and never split a change to
  dodge its protected paths or size limit.
- **PR lifecycle.** Every PR, from any author, is driven to closure (merged
  or closed). The policy is in `standards/docs/pull-requests.md`. A scheduled
  agent task, "PR triage", runs three times a day as `jimhillr-agt` on
  every open PR: it approves safe dependabot and human PRs (the gate lands
  them), closes superseded or pinned bumps
  (and conflicting ones Dependabot can't rebase, so it recreates them), adopts
  orphaned agent PRs, marks green agent PRs ready, hands bumps that break the build to an agent to fix, and
  labels only real decisions for a person `needs-human`. Each run also
  checks the README's repo health badges and tries to fix what is red, at
  most one fix PR per run ([standards/docs/repo-health.md](../standards/docs/repo-health.md)). Safe to approve means
  green checks, no conflict, never the pinned bumps listed in the root `AGENTS.md`, no auth or secrets
  changes unless trivially safe, and for a major bump (a 0.x minor bump counts
  as major) release notes with no breaking change that CI wouldn't catch
  (Jim, 2026-11-26). It reads the root `AGENTS.md` for extra pins, so list
  any new pins there.
- **CI on `main` may be red.** Judge a PR by whether the projects it changes
  pass, not by the overall status.
- **Fix a broken `main` fast; don't add checks to prevent it (Jim,
  2026-12-30).** "We have to balance perfection in pre merge checks with ci
  cost and merge velocity. i am okay with the occasional conflict as long as
  we can fix it quickly if the benefit is reduced ci cost." A new check
  before merge says what it would have caught and its minutes per change; if
  a quick repair does the job, don't add it. A repair of `main` goes ahead
  of other work, with 20 minutes as the target. Checks that protect users
  stay whatever they cost
  ([decision 0023](docs/decisions/0023-fix-main-fast-not-more-checks.md)).
