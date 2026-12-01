# 0001. Provider-agnostic processes

- Status: Accepted (Jim, 2026-11-28 17:09 UTC: "I accept source control decisions")
- Date: 2026-11-28
- Deciders: Jim
- Number: project-local, like homer/docs/decisions. Drafted in the project thread as repo-wide 0033.
- Lands in: this project, `forge/`.
- Report: https://claude.ai/artifact/YYP7cHxwkhW9MW7oBp9CbY (sections "Provider-agnostic processes" and "GitLab parity and the merge gate")

## Context

GitHub suspended the jimhillr-agt machine account on 2026-11-28 at about 14:05 UTC, after roughly 450 PRs in 62 hours. Jim has appealed. Our safety processes (CI, rulesets, required reviews, auto-review, the human-review label, scanning, Dependabot, environments) all depend on GitHub, so losing one account stopped all work.

Jim wants every process, not only the code, mirrored across several git hosts. Any host should be able to act as the primary, changes should be forkable and upstreamable from any host, and every host should be guaranteed to behave the same way.

## Decision

Treat each git host as a dumb pipe. Everything that makes a decision lives in the repo or in one service we own.

1. **CI.** All logic lives in `mise` tasks and `chores` (Rust). `chores forge render` generates `.github/workflows/*`, `.gitlab-ci.yml` and, later, Forgejo workflows from one definition. A drift check fails when a generated file is edited by hand.
2. **Merge gate.** A Cloudflare Worker with D1, `jimhillr/gate`, does the following:
   - reads `reviewers.toml` and the write budgets;
   - takes webhooks from every host and posts one commit status, `jimhillr/gate`;
   - records signed approvals from Jim (SSH-signed approval records);
     Amended by Jim on 2026-11-28 ("Tap Approve in GitLab"): because Jim works from his phone, an approval is the host's own Approve, counted only for the exact head commit. SSH or passkey signatures can be added later without changing the gate's rules.
   - merges on the primary and then pushes main to every mirror;
   - imports MRs opened on any host and lands them on the primary.

   Each host only has to require "CI green and `jimhillr/gate` green". It replaces auto-review, jimhillr-reviewer and the human-review label workflow.
3. **Scanning** runs as CI jobs that are the same on every host: gitleaks, Semgrep, osv-scanner, cargo-audit and Renovate. Native scanners (CodeQL, Dependabot, GitLab SAST) stay on where they're free, but nothing relies on them.
4. **Issues, plans and decisions** stay as files in the repo (decision 0006).
5. **Secrets** are entered on each host by Jim. They are never put in git or tf state, even encrypted. `secrets.toml` lists names and scopes only. An OIDC-to-Cloudflare broker can come later.
6. **Agents** use one machine account per host, under the write budgets Jim chose on 2026-11-28. Those budgets are 5 threads touching a host at once, 20 new PRs a day (30 on GitLab: Jim raised it on 2026-11-29) and 150 writes an hour, with a full stop on any rate-limit response. The gate enforces them.
7. **Merge workflow.** Jim, 2026-11-28: "Lets make sure all forges use the same squash merge workflow." Every host lands a change on main as exactly one squashed commit, with linear history: no merge commits and no unsquashed rebases. The commit is the change's title followed by the host's reference to it. Its body holds only git trailers with the audit record (Jim, 2026-11-29: who authored it, who approved it, kept forever in the history): `Merge-request:`, one `Approved-by:` per standing human approval with its time, `Gate:` (the gate's verdict, naming the roles each approval covered), `Gate-job:`, and the branch commits' `Co-authored-by:` lines. The gate (on GitLab today, `forge/merger`) writes it, and never merges without it. That's GitHub's format today (squash title `PR_TITLE`, message `BLANK`, merge commits and rebase merges off, in `infra/src/stacks/github.rs`): `Title (#123)` on GitHub and Forgejo, and `Title (!123)` on GitLab. The gate's merge trains squash the same way. The settings per host:
   - GitHub: squash merging only, as now.
   - GitLab: under Settings > Merge requests, merge method "Fast-forward merge", squash commits "Require", and the squash commit message template `%{title} (%{local_reference})`.
   - Forgejo: allow only the "Squash" merge style, with a squash message template that gives the same format. The exact template is checked in phase 3, when the host exists.
8. **Guarantee.** `forge conformance --host <name>` (the forge admin CLI) runs scripted cases against a test repo on each host, weekly and after every gate or CI change. A host that fails any case can't be the primary. The cases:
   1. A direct push to main is rejected.
   2. A force push to main is rejected.
   3. Red CI blocks the merge.
   4. A missing gate status blocks the merge.
   5. A change to a protected path needs the right signed approval.
   6. A planted fake secret is caught.
   7. A vulnerable dependency is caught.
   8. Mirrors match the primary's SHA within 5 minutes.
   9. An MR opened on a standby host is landed on the primary.
   10. The secrets in `secrets.toml` exist on the host and are hidden from MR pipelines.
   11. The generated CI files have not drifted.
   12. Every change lands as one squashed commit in the shared format: squash is required, merge commits and unsquashed rebases are off, and the commit message setting matches.
   13. Commits the gate lands for agent MRs name an agent as author and the gate's own account as committer, never Jim (Jim, 2026-11-29). Jim appears only in their `Approved-by:` trailers.

## Three hosts, one stream of work each

Jim, 2026-11-28: when all three hosts are up, each one owns one stream of work. Any host can take everything, but only as failover or disaster recovery. Jim rules out Azure and AWS, and wants more than 60 PRs a day. Over the 62 hours before the suspension we averaged about 155 to 175 a day, from 456 PR and issue numbers.

**Third host: our own Forgejo.** Hosting is in forge decision 0002: FluxCloud shared compute now, replacing the VPS option below, with an Oxide rack via Flux as the 10-year direction. The fallback is a small VPS. It runs in one container, with a Forgejo Actions runner on the same box. It sits behind a Cloudflare Tunnel, so the server has no open ports, and Cloudflare Access protects the web UI. Agents send an Access service-token header through git's `http.extraHeader`.
- There are no third-party rate limits or terms on bot volume. The only limits are our own budgets and the box's size.
- Forgejo Actions reads GitHub Actions-style YAML, so `chores forge render` needs little extra.
- The VPS is a new vendor and needs Jim's sign-off. The cheapest fit is about $5 to $8 a month for 2 to 4 vCPU and 4 to 8 GB RAM. DigitalOcean, Hetzner and Linode are options, all outside Azure and AWS. Cloudflare Containers aren't suitable, because they have no persistent disk for the repo and database.
- Upkeep: the image updates automatically and pinned by digest, the box gets weekly conformance, and nightly `forgejo dump` goes to an age-encrypted file. Git data is already mirrored to GitHub and GitLab. PR discussion is the only thing lost if the box dies, and decisions live in files anyway.

Emerging hosts we looked at (2026): Entire (ex-GitHub CEO, launched Oct 2026, agent-native Trails and Gates, mirroring, Depot CI; pricing and bot terms not yet clear), a watch-list candidate for a fourth public host. Cursor Origin (beta, paid Cursor plans only, pushes still go to GitHub), which isn't independent. Diffinery (open source, runs on Cloudflare), a challenger for the third host in phase 0 (see forge 0002). Tangled (ATProto federation), experimental. Other hosts we looked at and rejected: Azure DevOps and AWS CodeCommit (Jim said no), Codeberg and SourceHut (they ban mostly AI-written projects), Bitbucket (50 CI minutes a month), and Cloudflare Artifacts (storage only).

**Throughput comes from the self-hosted host, not from pushing the public hosts harder.** One Claude Code user was suspended for about 50 PRs in a month, and we did 170 a day. GitHub publishes no safe number for bulk activity, so GitHub and GitLab keep Jim's budget. High-volume agent work goes to Forgejo.

| Stream (tier from `docs/project.toml`, decision 0022) | Home host | Daily PR budget |
| --- | --- | --- |
| Product (most volume, at least 50% of credits) | Forgejo | 150, limited only by CI capacity |
| Technical platform (infra, auth, pane, observability, backups) | GitLab | 20 |
| Software-development platform (standards, chores, CI definitions, the gate, conformance) | GitHub | 20 |

The total ceiling is about 190 PRs a day, which is above our old average. The public hosts each see one mirror push per merge to main, plus their own stream's 20 PRs. Each one stays under 150 writes an hour.

**More work per PR, so fewer PRs and writes are needed:**
- One PR per thread task. Stacks collapse into one PR, and small docs, issue-file and lint fixes are batched into one daily PR per stream.
- Commit locally and push once, when local CI is green. No merge-from-main pushes: the gate rebases at merge time.
- About 4 writes per PR, down from about 12: create with body, labels and assignee in one call, the final push, and the merge. No separate draft-to-ready, review-request or body-edit calls.
- Merges are batched by the gate. It lands a train of up to 10 approved PRs with one CI run and one push to main, then mirrors once.

How it works:
- Every stream's MRs open on its home host, and that host's CI is the required check.
- `jimhillr/gate` is the only writer of main. It merges in order and pushes main to all three hosts, so there's one history. This needs the gate deployed (phase 2), so until then there is a single primary.
- Each host has its own budget. Mirror pushes count toward it.
- **Failover only when a host is down or blocked, never because a budget ran out.** A failed host's stream moves to the next host in order (Forgejo, then GitHub, then GitLab, then back to Forgejo). The receiving host keeps its own budget, with product first (Jim's 50% product rule). If Forgejo is down, product falls back to 20 a day on a public host.
- **Work comes from every host; main has one writer.** Jim asked on 2026-11-29 how commits from all three hosts avoid races. MRs open and run CI on their stream's home host. No host merges into main itself: host merge buttons are off for everyone but the gate. The gate holds one queue for all hosts. For each approved MR, it rebases onto the current main and makes the squash commit itself (step 7 format). Then it pushes that exact commit to main on every host, so all hosts have the same SHAs. Pushes are fast-forward only, so a conflict can only show up while an MR is rebasing, and that MR goes back to its owner.
- **When a host goes down, work keeps going on the other two.** Jim chose this on 2026-11-29.
  1. The gate keeps merging MRs from the hosts that are up, and keeps pushing main to them. The down host's main just stops moving.
  2. The down host's stream moves to the next host in order, following the failover rule above, and keeps that host's budget. Agents re-push their open branches there from their local clones, and the MRs reopen there. Approvals are given again on the new MR. MRs that were approved but not yet merged on the down host wait until it returns, unless they're reopened.
  3. Recovery happens when the host is back and passes conformance. The gate fast-forwards its main to the gate's main in one push, and the stream moves home again. MRs left open on the host are rebased by the gate as usual. Any duplicate of an MR that was reopened elsewhere is closed.
  4. If a host's main is ever not an ancestor of the gate's main, something other than the gate wrote it. The gate stops pushing to that host and alerts Jim. It never overwrites that host's main. Conformance adds a case for this: a merge into main by any account other than the gate is refused.
  5. If Forgejo is lost for good, main is safe on GitHub and GitLab. Only discussion on open PRs is lost (decision 0002), and the nightly dump restores a new box.
- **One gate, on Cloudflare, with no backup gate.** Jim chose this on 2026-11-29. If the gate is down, MRs, CI and approvals keep going on every host. Only merges wait until the gate is back, and then it works through its queue in order.
- **Gate cost.** It runs on Workers Free and D1 Free, which refuse work at the limit rather than bill, so the hard cap is $0. Assume about 20 webhook requests and 20 D1 row writes per PR, plus 288 cron runs a day.
  - Now (up to about 190 PRs a day): about 4,000 requests and 4,000 writes a day, against free limits of 100,000 requests and 100,000 writes a day. $0.
  - At 5x projects: the PR budgets, not the project count, limit volume, so this is still under 200 PRs a day. $0.
  - At 100x projects, if the budgets grow to about 4,000 PRs a day: about 80,000 requests and writes a day, near the free limits. Then Workers Paid is $5 a month, and its included 10M requests and 50M D1 writes cover it. Moving to it needs Jim's approval as a cost change, and he sets a billing alert.
  - The real limit on Free is 50 subrequests per run. The gate spreads a merge train over several cron runs, rather than paying to raise that limit.
- **One gate at a time.** The gate takes a D1 lease before each merge, so two runs can't both push. Until the gate is deployed (phase 2), GitLab is the only host taking merges (the forge merger Worker), and GitHub is a push-only mirror of it.

**Terms check.** Spreading separate streams across independent providers isn't evading any provider's limits:
- Each provider only sees its own traffic, under its own limits.
- Each provider has one agent account, which fits GitHub's "no more than one free machine account" rule and GitLab's "five users in the aggregate" Free limit.
- Nothing hides the agents' identity. GitLab's API terms forbid masking "your identity or your systems' identity".
- Forgejo is ours, so no third party's terms apply.

What would count as evasion, and is banned here:
- several accounts or namespaces on one host to multiply its quota;
- moving work to a public host because another host's budget ran out or it rate-limited us;
- running more than one agent account per host.

**Cost of the third host.** Now: about $5 to $8 a month for the VPS, a new vendor. At 5x projects: about $15 to $30 a month for a bigger box or a second runner. At 100x: about $60 to $120 a month for a dedicated runner pool. GitHub and GitLab stay at $0.

## Phase 0: progress that can't break anything while GitHub is blocked

The rule for phase 0 is that nothing touches production. That means no merges to the monorepo, no production secrets, no deploys and no Cloudflare writes.

- **Sandbox only.** Jim created a separate private project, `jim.hill.r/forge-sandbox` (created 2026-11-28 under Jim's personal namespace), that holds throwaway test content. Agents get a project access token for the sandbox only, saved as the environment variable `GITLAB_FORGE_SANDBOX_TOKEN` in the default cloud environment. It has the Developer role and the `api` and `write_repository` scopes, and it can't reach any other project.
- **Gate runs locally.** The gate Worker runs under `wrangler dev` (Miniflare with local D1) inside cloud sessions. Nothing is deployed to the Cloudflare account. Its only outbound target is the sandbox project.
- **Conformance runs against the sandbox.** Cases 1 to 7 and 11 can be built and passed there. Cases 8 to 10 wait until a second host exists.
- **Real code stays as patches.** Work meant for the monorepo is saved as patches or bundles in project files, under `git-provider-agnostic/`. That covers `chores forge render`, the drift check, the scanning jobs and the gate's source. When GitHub returns, it lands through normal PRs, with normal review, under the budgets.
- **Read-only monorepo copy.** If a thread needs the current code, Jim can import `jimhillr/monorepo` into GitLab read-only. Agents only clone it and never push to it until the GitLab merge gate in the report is met.
- **Budgets apply in the sandbox too.** At most 2 threads at once, so we don't build new bad habits on GitLab.

Phase 0 deliverables:

1. A workflow, ruleset and native-feature inventory, mapped to this design.
2. A `chores forge render` prototype, plus generated GitHub and GitLab CI.
3. The gate Worker, running locally against the sandbox.
4. The conformance suite, green on the sandbox.
5. This decision, ready as a PR.

## Unblock gate for product work

Product work resumes on whichever host first passes its gate. Each level is checked by `chores forge conformance --host <name> --report`. The report goes to project files as `git-provider-agnostic/conformance-<host>.json` and later to a pane light.

- **If GitHub is reinstated:** product work resumes on GitHub right away under the write budgets, because the existing CI and rulesets still apply. Agnostic work carries on beside it.
- **If GitHub is still blocked, GitLab unlocks in levels:**

| Level | What it unlocks | Checkable condition |
| --- | --- | --- |
| 0 (now) | Sandbox and patches only | None |
| 1 | Merging docs, plans and issue files on GitLab | Cases 1 and 2 pass on the real GitLab monorepo project. Jim is the only Maintainer, and the agent token is Developer. |
| 2 | Merging product code on GitLab, with no deploys | Cases 1 to 7 and 11 pass on the GitLab monorepo three runs in a row, spread over at least 24 hours. The ci, evals, audit, threat, quality, gate, gitleaks, SAST and osv-scanner jobs are required by "pipelines must succeed". A week of projected CI fits the minutes, or the open source grant is approved. Jim signs off on this decision. |
| 3 | Deploys from GitLab | Level 2, plus case 10 passes. Jim adds the Cloudflare tokens as protected, masked variables (a credential change under decision 0010). Deploy jobs are manual and run on main only. |

Changes to the gate, the CI definitions or the conformance suite always need Jim's review, at every level. If any required case turns red, that host drops back to the previous level until it's green again.

## Later phases

- Phase 1: CI logic fully in `mise` and `chores`, and native scanning replaced by CI jobs.
- Phase 2: the gate deployed for real, after Jim approves the deploy as a credential change under decision 0010.
- Phase 3: conformance runs weekly on each host, and pane shows which hosts are "eligible to be primary".
- Phase 4 (optional): an OIDC secret broker, and Forgejo as a third host.

## Alternatives considered

- **Each host's native rules.** Rejected. They differ by host and tier, and GitLab Free lacks required approvals, push rules, protected environments and dependency scanning.
- **Dagger for CI.** Deferred. It's portable, but `mise` and `chores` already give us one definition with no new vendor.
- **Self-hosted Forgejo as home.** Deferred to about 100x projects. It needs a server and upkeep, and Jim can't work locally.
- **Forgejo federation (ForgeFed).** Not ready. It has no cross-instance pull requests yet.
- **Radicle.** Not ready for us. None of our tools, Claude Code cloud or deploys work with it.
- **Secrets encrypted in git.** Rejected by Jim's rule.

## Cost

| Scale | Cost | Notes |
| --- | --- | --- |
| Now | $0 | Sandbox on GitLab Free. The gate is local only. Build effort is about 3 to 4 weeks of thread work in total, and phase 0 is about 1 week. |
| 5x projects | $0 to $29 a month | GitLab minutes, only while GitLab is the primary. The gate fits the Workers free tier. |
| 100x projects | about $5 to $60 a month | Workers Paid, plus a Forgejo server or runners. |

## Downsides

- The gate becomes our most important piece of software. Once deployed, it holds a write token for each host, so decision 0010's credential rules apply.
- If the gate is down, nothing merges anywhere. That's safe, but it stops work, so a break-glass runbook for Jim is needed.
- Phase 0 work could go stale if GitHub returns quickly. That's acceptable, because the patches still land through normal review.
