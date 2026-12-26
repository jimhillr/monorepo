# GitHub suspended the agent account (2026-11-28)

- Status: resolved. GitHub reinstated `jimhillr-agt` about 32 to 36 hours after the suspension, by about 2026-11-29 21:50 UTC, but told no one until a Trust & Safety reply Jim read on 2026-12-18. The account's suspension was "made in error by our automated systems". See [Reinstatement and aftermath](#reinstatement-and-aftermath).
- Severity: SEV2. No end user was affected; every merge, review and deploy path stopped.
- Opened: 2026-11-28 about 14:05 UTC, by agent threads whose GitHub calls began to fail
- Mitigated: 2026-11-29 02:15 UTC, when the first deploy from GitLab main went live
- Commander: none at first. "Stop manual steps for CI changes on GitLab" (later "Merge all open GitLab work") from 01:24 UTC on 2026-11-29. This record was written afterwards by "Design the incident process in operate".
- Systems: GitHub (`jimhillr-agt`, Actions, `jimhillr/monorepo`), GitLab.com (`jim.hill.r/monorepo`, `jim.hill.r/forge-ci`, CI minutes), forge, deploy, every project's open work

## Summary

At about 14:05 UTC GitHub suspended `jimhillr-agt`, the account every agent thread uses, most likely for bulk automated activity: about 400 to 450 PRs in 62 hours from one account. All agent work on GitHub stopped. We set write budgets, sent an appeal, parked 34 threads' work as bundles, made GitLab the primary forge, rebuilt CI there, and mirrored GitLab main back to GitHub so the existing GitHub Actions deploys could run again. Sites stayed up the whole time. Recovery cost Jim about 15 manual steps, six hand edits to the GitLab CI file, and $10 of CI minutes, and the shifting steps frustrated him.

## Impact

- **End users:** none measured. Every Pages site and Worker kept serving. GitHub's nightly CD still ran at 18:21 UTC on 2026-11-28 from the last GitHub main.
- **Delivery:** no change could reach main from 14:05 UTC until GitLab took its first docs merge at 17:52 UTC, and nothing merged could deploy until 02:15 UTC on 2026-11-29, about 12 hours. Product code waited longer: the first product MRs merged after 02:30 UTC.
- **Work in flight:** 34 threads stalled; their branches were saved as bundles (`resume-after-git/` in project files). PR descriptions on GitHub were lost from our view and had to be regenerated.
- **Money:** $10 (estimated, receipt not yet booked) for 1,000 GitLab CI minutes, paid by Jim at 02:27 UTC on 2026-11-29. Owed back to him under the money rules. The first spend outside Claude Code.
- **Jim's time:** the appeal; the GitLab account, group, import and two tokens; protection, squash and CI-config settings; six edits of `monorepo-gitlab-ci.yml` in `jim.hill.r/forge-ci` (17:06, 18:08, 20:17, 20:18, 00:54 and 01:53 UTC); the five-step GitHub mirror setup; the minutes purchase; and an approve and Merge tap for every MR. One more paste was asked for at 01:21 UTC after he had been told he was done, then withdrawn.

## Timeline

All times UTC. Times from thread records, GitLab commit times and project memory.

| Time | What happened |
| --- | --- |
| 11-25 to 11-28 | About 303 threads run under "keep at least 5 working, no cap" and hourly credit-window bursts. PR numbers go from #553 to #1008. |
| 11-28 13:54 | A credit-window burst starts five threads at once. |
| about 14:05 | Minutes after PR 1008 is opened, every GitHub call as `jimhillr-agt` (git, `gh`, the GitHub MCP) returns 403 "Your account was suspended". Agents notice; nothing pages. |
| 15:16 | Jim asks for a terms review, a plan so it can't happen again, a second git host and a traffic count. |
| 15:22 | The recovery report is ready, with a drafted appeal. |
| 15:26 | Jim sets write budgets: at most 5 threads touching a host, 20 new PRs a day, 150 writes an hour, full stop on any rate-limit answer. |
| 15:27 | The hourly credit-window task is turned off. |
| 15:28 | Jim says yes to a GitHub App for approvals and to GitLab.com as a standby. |
| about 15:30 | Jim sends the appeal. It is still pending. |
| 15:31 | Agents ask Jim to create the GitLab account, group, import and token. |
| 16:40 | The GitLab sandbox (`jim.hill.r/forge-sandbox`) and its token pass a smoke test. |
| 16:42 | Jim asks for the stalled threads to be stored in one place; 34 are parked in one manifest and one thread waits to resume them. |
| 17:04 to 17:31 | Jim creates `jim.hill.r/forge-ci` and points the sandbox's CI at it. The conformance suite passes on the sandbox. |
| 17:47 | Jim finishes the monorepo import and its token. Conformance cases 1 and 2 pass: docs-only merges are allowed (level 1). |
| 17:52 | First merge on GitLab main: forge docs (!1). |
| 18:05 | Jim: humans should approve, not merge. GitLab Free can't require approvals, so a gate is planned. |
| 18:08 to 20:18 | Three more hand edits to forge-ci as CI grows. |
| 21:12 | Jim: "I am pretty annoyed that I have to do manual tasks every time co changes are required. That was not the case before with GitHub." Forge decision 0004 moves CI into the repo behind a frozen bootstrap, "after one last paste". |
| 11-28, end of day | 29 MRs were opened on GitLab that day, over the 20-a-day budget, so new MRs wait for 00:00 UTC. |
| 11-29 00:08 to 00:30 | !41 (CI in the repo) and wave 1 (!30 to !38) open. Pipelines are red from main's own audit errors and a full-repo osv scan. |
| 00:54 | Jim's "bridge" paste into forge-ci, needed because !41 still ran on the old file. |
| 01:21 | A different thread asks Jim for another paste (a rules fix for an empty child pipeline). |
| 01:23 | Jim is very annoyed: he was told he was done, then asked again. |
| 01:24 to 01:28 | One thread takes over all CI recovery and asks of Jim (the first commander, in effect), and writes one playbook with one paste. |
| 01:53 | Jim pastes the bootstrap. 01:54 !45 merges. |
| 02:03 | Jim: "I want human to only worry about hitting approve ... CI should always be green and agents should merge." |
| about 02:04 | !41 merges. CI changes are normal MRs from here on. |
| 02:06 | Deploys are found not to run from GitLab. Jim is asked for the five mirror steps. |
| 02:12 | Mirror on. GitHub main equals GitLab main (4493440). |
| 02:15 to 02:22 | GitHub Push Main deploys all 7 Pages sites and the pane and telemetry Workers. Mitigated. |
| 02:23 | GitLab's 400 free November CI minutes run out (`ci_quota_exceeded`). Every pipeline and gate stops. |
| 02:24 | Decision card to Jim: buy 1,000 minutes (about $10, no auto-renew) or wait for 1 December. |
| 02:27 | Jim buys the minutes. Gates restart. |
| 02:30 | !39 merges, the first product MR since the suspension. |
| 02:41 | Jim asks for an incident process, with this as the first incident. |
| 11-29 about 21:50 | Agent PRs open on GitHub again (#1013 onward) through Claude's GitHub connection, which is the `jimhillr-agt` user. Nobody notices that this means the user is back. |
| 11-30 01:05 | A gate thread notes "the GitHub MCP works as jimhillr-agt" and opens draft PRs #1024 to #1028 with it. The notes still say "suspended". |
| 12-05 05:27 | `jimhillr-agt` turns on GitHub auto-merge for #1130, which lands outside the gate ([2026-12-05 incident](2026-12-05-auto-merge-bypassed-gate.md)). |
| 12-18 | GitHub Trust & Safety replies to Jim's ticket: the account "has been reinstated after we identified its moderation was made in error by our automated systems". It gives no reinstatement date. |
| 12-19 21:16 | Jim, still believing the user was suspended and unused, deletes `jimhillr-agt` and `jimhillr-reviewer`. Every Claude thread loses GitHub. |
| 12-19 22:01 | Jim finds the 12-18 reply. This record is updated. |

## Reinstatement and aftermath

Added 2026-12-19 from a read-only audit of git history, the gate's notes and GitHub's reply. Full counts: `forge-audit/2026-12-19-pr-authorship.md` in project files.

- **GitHub reversed the suspension within a day and a half, silently.** Agent PRs resume on GitHub at #1013, about 2026-11-29 21:50 UTC, and a thread used the account by name at 2026-11-30 01:05. GitHub sent no notice. Its Trust & Safety reply, read by Jim on 2026-12-18, says the suspension was an error by its automated systems. The exact reinstatement time is inferred from our own activity, because the reply gives none.
- **We never noticed.** The appeal was treated as pending, the project's notes kept saying "suspended", and the 2026-11-29 merge-path postmortem credits the broker's GitHub App with GitHub's return. That credit is wrong: GitLab !88 only set the App's ID.
- **Agents kept writing as the user, not the App.** Claude cloud threads act on github.com as the user connected to Claude. The cloud proxy swaps that sign-in into every github.com request, so a broker App token can read but never push. Forge [decision 0005](../../../forge/docs/decisions/0005-machine-identities.md) point 4 (agents write as the `jimhillr-agt-app` App) could not work from cloud threads. When the broker's agent key was refused on 2026-11-30, threads used the connection, and it worked. About 625 PRs (#1013 to #1752) were opened that way. No PR opened by the App was found. Exact openers need the GitHub API, which cloud threads can't reach.
- **The user also wrote to main once outside the gate:** auto-merge on #1130 (2026-12-05). Every other commit on main since 2026-12-01 was landed by the gate (675), apart from Jim's own #1097.
- **"ghost" authorship.** Jim deleted the `jimhillr-agt` user on 2026-12-19. GitHub now shows everything that user did as `ghost`: the PRs it opened, its comments and reviews, and the pre-suspension squash merges authored "Jim Hill (Agent)" (about 70 on 2026-11-28 alone, and hundreds before). The git history is unchanged: commit authors and the gate's `Approved-by:` trailers still say who did what. Only GitHub's links to the account are gone. The name is held for 90 days, so the Apps can be renamed to it from about 2027-03-19 (HUM-VW5V).
- **What happens now.** Jim connected his own GitHub account temporarily, only so the broker push relay can land. The relay lets a cloud thread push branches and open PRs through the secrets broker, as the `jimhillr-agt-app` App on GitHub and the agent service account on GitLab. That puts decision 0005 point 4 in force without any user account (forge decision 0014, thread "Build the broker push relay"). Once it is live, Jim disconnects his account, and no agent work runs as a person again.

### Lessons

- An appeal is an open item. Check its status (and the account) on a schedule, and record the answer.
- When a blocked path starts working again, find out why before using it. Here the "why" was a reinstated account we believed suspended.
- A design that says "agents write as X" needs a check that they do. Conformance case 14 (every commit and PR names only machine identities) would have caught this on 2026-11-30.

## Root cause

Five whys. "Measured" comes from PR numbers, commit times and thread records; "estimated" is our reckoning, since GitHub gave no reason.

1. **Why did all work stop?** GitHub suspended `jimhillr-agt`, and every agent action used that one account on that one host. (Measured.)
2. **Why was it suspended?** Most likely "excessive automated bulk activity" under GitHub's Acceptable Use Policies: about 400 to 450 PRs in 62 hours (155 to 175 a day), an estimated 2,000 to 3,500 pushes and 10,000 or more workflow runs, approvals posted by the machine account, and a burst of five threads 11 minutes before. (Estimated. The appeal answer would confirm it.)
3. **Why that much?** Our rules optimized for using Claude credits: keep at least 5 threads working, no cap on open threads, and bursts to use up each 5-hour window. Nothing limited how hard we wrote to GitHub. (Measured: the rules were in AGENTS.md and project memory.)
4. **Why did nothing limit it?** Our limits work tracked money (free tiers, budgets, `limits.toml`), not a vendor's terms or write rates. No one had asked "what if the host says no?" (Measured.)
5. **Why did it hit so hard?** Everything depended on one forge: 28 workflows, 13 scripts and 6 crates calling the GitHub API, approvals, deploys and secrets all on GitHub, with no standby host and no incident process. (Measured in the forge inventory.)

**Root cause:** unbounded automated write volume from one account on one host, with no limit tied to the host's terms and no second host.

## Contributing factors

- **No incident commander.** For about 11 hours, several threads (forge, resume, CI fix, deploy) each asked Jim for their own steps.
- **Human steps asked one at a time, not planned.** The forge-ci file was edited by hand six times, a paste called final was followed by another, and the 01:21 ask came from a thread that didn't know the plan had changed. The empty child pipeline it was fixing (generated jobs had no `rules`) would have shown up in a dry run.
- **CI config outside the repo.** Keeping GitLab's CI file in a separate project protected the gate but made every CI change a manual paste, until decision 0004.
- **GitLab Free gaps.** No required approvals, so Jim had to tap Merge; fast-forward only merges, so every merge put the others behind main.
- **No guard on GitLab CI minutes.** 400 a month, not in `standards/radar/limits.toml`, spent by full-repo pipelines and reruns. Nothing warned before they ran out.
- **Deploys depended on the host that failed.** The CD path ran only on pushes to GitHub main. That it still worked once main moved was luck, found late.
- **The MR budget was exceeded.** 29 MRs on 11-28 against a 20-a-day budget, so needed MRs had to wait for midnight.

## What went well

- Live sites never went down, and no secret leaked.
- Write budgets were set and bursts stopped within 90 minutes.
- No work was lost: 34 threads were parked with bundles and one manifest.
- GitLab was usable for docs within 4 hours, with conformance tests proving main's protection before any merge.
- Once one thread owned CI and wrote one playbook, the rest went in order: one paste, then merges.
- The mirror reused GitHub's deploy pipeline and secrets at $0, with no secret passing through an agent.
- The minutes purchase went to Jim as a capped choice with a free option.

## What made it harder

- Learning by asking: each new GitLab limit (approvals, FF merges, CI config, minutes) was found while Jim was waiting.
- Jim found out about each new manual step from a different thread.
- No one had written down how to recover from losing the forge, so the plan was made during the outage.

## Playbook used

As finally run, in order: send the appeal; create the GitLab account, group and import; create the sandbox and monorepo tokens; set protection and squash-only; paste the bootstrap into forge-ci once (`forge/playbook.md` in project files); approve each MR and tap Merge; turn on the GitHub mirror (`deploy/github-mirror/playbook.md` in project files); buy CI minutes when they ran out.

## Follow-ups

Epic `Incident 2026-11-28 github-suspension`. Work already planned elsewhere is linked, not copied.

| Issue | Owner project | Status |
| --- | --- | --- |
| Put the write budgets in AGENTS.md and retire the burst rules ([genai/AGENTS.md](../../../genai/AGENTS.md), numbers in [reviewers.toml](../../../standards/reviewers.toml)) | genai | done |
| [Guard GitLab CI minutes like every other free tier](../../../cost/issues/gitlab-ci-minutes-limit.md) | cost | open |
| [Book the GitLab CI minutes purchase as owed to Jim](../../../cost/issues/book-gitlab-minutes-purchase.md) | cost | open |
| [Stop and declare an incident on a suspension or quota answer](../../../forge/docs/issues/forge-incident-on-host-refusal.md) | forge | open |
| Already planned: undo the GitHub mirror when GitHub is primary again or deploy phase 2 is live | deploy (MR !47, `issues/human/gitlab-to-github-deploy-mirror.md` and its runbook) | open |
| [`chores incident` commands](../issues/operate-chores-incident.md) | operate | open |
| Multi-forge pager senders and email paging | operate | dropped: no page goes through a forge or by email ([operate decision 0005](../decisions/0005-three-alarm-levels.md), [pages to the phone](../issues/operate-pages-to-the-phone.md)) |
| Move decision 0023 into operate with the multi-forge amendments: [operate decision 0002](../decisions/0002-observability.md) | operate | done |
| [Quarterly incident drill](../issues/operate-quarterly-incident-drill.md) | operate | open |
| [Open incidents in the digest and on pane](../issues/operate-incidents-in-digest-and-pane.md) | operate | open |
| Already planned: deploy the gate so agents merge after Jim approves | forge (`forge-phase-2-gate-merges-on-approval.md`, MR !50) | in progress |
| Already planned: a second and third host, with failover | forge (`forge-phase-3-three-hosts.md`, MR !48) | open |
| Already planned: approvals by a GitHub App, not a machine account | forge (`human/jimhillr-automation-github-app.md`) | open |
| Found during the incident: sparkhill/cloudflare post-deploy evals fail | deploy thread files it | open |
| Correct the 2026-11-29 merge-path postmortem: GitHub came back through the reinstated user, not the App (!88) | operate | open |
| Broker push relay, so agents never write as a person (forge decision 0014) | forge | in progress |
| Rename the Apps to `jimhillr-agt` and `jimhillr-reviewer` after GitHub's 90-day hold (HUM-VW5V) | forge | open |
