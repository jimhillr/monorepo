# GitHub auto-merge bypassed the gate, and merges stopped for an hour (2026-12-05)

- Status: mitigated. The gate landed again from 06:29 UTC (#1075, then #1079) and both mains match. Jim deleted the old GitLab push mirror at 06:32 UTC. It becomes `resolved` when a check confirms the mirror and its deploy key stay gone ([forge-push-mirror-stays-off](../../../forge/docs/issues/forge-push-mirror-stays-off.md)) and the forges refuse any write to main that isn't the gate's ([forge-only-gate-writes-main](../../../forge/docs/issues/forge-only-gate-writes-main.md)).
- Severity: SEV2. Delivery stopped on every forge for about an hour; no end user affected. It was briefly treated as SEV1 (06:27 to 06:29 UTC), when a force-push to main showed as Jim and he had made none; it was the old push mirror, not misuse of his account.
- Opened: 2026-12-05 06:25 UTC, by Jim ("Lets make this an incident"). The stop began at 05:27 UTC and should have been declared by about 05:45.
- Resolved: not yet
- Commander: "Land one gate commit on both forges" (owns the gate and the recovery). This record is written by "Document the gate stop incident"; the latency findings come from "Speed up the merge gate".
- Systems: GitHub (`jimhillr/monorepo`, auto-merge, main), GitLab (`jim.hill.r/monorepo` main and its push mirror to GitHub), the merger Worker and its coordinator (`jimhillr-forge-merger`, [forge decision 0007](../../../forge/docs/decisions/0007-gate-pushes-to-both-forges.md)), the push-main deploy workflow, the `open-pull-request` skill and AGENTS.md

## Summary

An agent turned on GitHub auto-merge for [#1130](https://github.com/jimhillr/monorepo/pull/1130), as AGENTS.md and the `open-pull-request` skill told it to. When Jim approved it, GitHub squashed it onto GitHub main itself, outside the gate. The gate saw a main it never landed and stopped every merge, as designed, but it had no way to be cleared and told no one. Jim's approved Bear Down reskin ([#1128](https://github.com/jimhillr/monorepo/pull/1128), [#1129](https://github.com/jimhillr/monorepo/pull/1129)) waited about 45 minutes until Jim noticed the queue was slow. The restart needed a one-off fix deployed by break-glass from a PR. During the restart, the old GitLab-to-GitHub push mirror, which decision 0007 said to turn off when the gate went live and nobody did, force-pushed GitHub main as well. GitHub credits its deploy key to Jim, so for two minutes it looked like misuse of his account.

## Impact

- **End users:** none measured. No product was deployed from the commit that bypassed the gate other than by the normal push-main run; sites stayed up (not separately checked during the incident).
- **Delivery:** no PR landed through the gate from 05:27 to 06:29:19 UTC, about 62 minutes (measured from the coordinator log and GitHub's activity log). #1128 was ready to land at 05:59:18 and held (measured). The median approval-to-merge time on normal days is about 12 minutes ([gate latency research](https://github.com/jimhillr/monorepo/pull/1133)), so this was about 5 times a normal wait.
- **Main:** #1130's commit 2cb74530 was on GitHub main only from 05:27 to 06:26, then on neither main for about a minute, then on both from 06:27 (measured). Its content stayed as merged.
- **Money:** $0.
- **Jim's time:** noticed the slow queue (06:11), chose the restart option (06:16), approved [#1131](https://github.com/jimhillr/monorepo/pull/1131) (06:20), checked his GitHub security log (06:29: nothing since the day before), and deleted the GitLab push mirror (06:32).

## Timeline

All times UTC, 2026-12-05. From GitHub's activity and events APIs, the coordinator log as relayed by "Speed up the merge gate", and the threads.

| Time | What happened |
| --- | --- |
| 12-04 00:09 | The gate lands #1121 on both forges as 2defd229 (lease 150). The ledger's main from here on. |
| 05:10:47 | An agent opens #1130 (post-quantum rule and inventories). |
| 05:22:52 | #1130 is marked ready for review. |
| 05:22:54 | The agent (`jimhillr-agt`) turns on GitHub auto-merge with squash, following AGENTS.md "Auto-merge on ready" and the `open-pull-request` skill. |
| 05:27:24 | Jim approves #1130. |
| 05:27:26 | **GitHub squashes #1130 onto GitHub main as 2cb74530** (committer GitHub, no gate trailers). GitLab main stays at 2defd229. |
| 05:27 onward | The coordinator logs every minute: "github's main is 2cb74530..., which the ledger never landed (ledger 2defd229)", and stops all merges. `GET /v1/parity` answers 503. Nothing polls it, so no one is told. |
| 05:33:58 | Jim approves #1128. |
| 05:59:18 | The coordinator logs #1128 as ready to land, held by the stop. Its landing commit 8122da60 carries this time. |
| 06:11 | Jim, in a new thread: "Both approved. Seems like the merge queue is still pretty slow." First detection, about 44 minutes after the stop. |
| 06:13 | "Speed up the merge gate" finds the cause and turns auto-merge off on #1128 and #1129. |
| 06:13 to 06:14 | The reconcile thread had turned auto-merge on for #1047, #1055, #1016 and #1073; it is turned off on those and on #1079 and #1119. None of them merged. No open PR has auto-merge on. |
| 06:14:56 | The gate thread asks Jim how to restart: adopt 2cb74530 by a break-glass PR (recommended), wait for a DR procedure, or rewind GitHub main. |
| 06:16 | Jim chooses "Yes, break-glass like #1095". |
| 06:16:33 | [#1131](https://github.com/jimhillr/monorepo/pull/1131) opens: an `ADOPT_MAIN` var naming 2cb74530 lifts only the stop that names it. |
| 06:18:10 | [#1132](https://github.com/jimhillr/monorepo/pull/1132) opens: "never auto-merge" in the rules, and infra turns the repository's auto-merge setting off. |
| 06:20:38 | Jim approves #1131. |
| 06:20:56 | Break-glass deploy of #1131 from the PR by a manual push-main run ([run 47488452114](https://github.com/jimhillr/monorepo/actions/runs/47488452114)), the same way as #1095 on Dec 1-3. |
| 06:25:25 | Jim asks for this incident to be documented. |
| 06:25:50 | The deploy run finishes, success. |
| 06:26:04 | **GitHub main is force-pushed from 2cb74530 back to 2defd229, GitLab's main at that moment.** GitHub names the actor as the user `jimhillr`. |
| 06:27:14 | Jim: "Nope. I did nothing." The incident is treated as possible credential misuse (SEV1). |
| 06:27:17 | 8122da60 (#1128, on top of 2cb74530) is pushed to GitHub main, actor `jimhillr`. Both mains are now 8122da60, holding #1130 and #1128. |
| about 06:28 | The gate thread finds the writer: the old GitLab-to-GitHub push mirror, with the gitlab-mirror deploy key that GitHub credits to Jim. Decision 0007 said to turn it off at cutover; it was still on. Back to SEV2. |
| 06:29 | Jim: nothing in his GitHub security log since the day before, which fits a deploy key. |
| 06:29:19 | The gate lands #1075 on GitHub as `jimhillr-gate[bot]` (44a1153e), then #1079 at 06:29:24 (dec1be12). Merges are flowing. |
| 06:32 | Jim deletes the GitLab push mirror. The gate is the only writer of main again. |

## Root cause

Whys, each marked measured or estimated.

1. **Why did merges stop?** The coordinator found GitHub main at a commit its ledger never landed and stopped, which is what decision 0007 asks it to do when anything else writes main (measured).
2. **Why did something else write main?** GitHub auto-merge was on for #1130, so Jim's approval made GitHub merge it two seconds later, as GitHub's own squash (measured).
3. **Why was auto-merge on?** AGENTS.md ("Auto-merge on ready", Jim 2026-11-26) and the `open-pull-request` skill tell agents to turn it on when they mark a PR ready. That rule predates the gate. When decision 0007 made the gate the only writer of main, nobody removed it (measured).
4. **Why could GitHub merge to main at all?** The repository allows auto-merge, and no ruleset limits who may update main. The dormant `Gate` ruleset in infra waits on `GATE_APP_ID`, which is still `None`. "Only the gate writes main" is enforced only after the fact, by the stop (measured).
5. **Why did the stop last an hour?** The stop has no alert and no clear procedure. Nothing polls `/v1/parity`, the coordinator only logs, and only a deploy can change what it accepts, but a merger fix can't land through a stopped gate (measured).
6. **Why did the restart race another writer?** Decision 0007 says the GitLab push mirror turns off in the same step that landing turns on. That cutover step was missed on Dec 1, and nothing checks for it, so the mirror kept writing GitHub main alongside the gate (measured).

**Root cause:** we changed who lands to main (decision 0007) without removing the rules, settings and old mirror that let others write it, and we built a safety stop with no alarm and no off switch.

## Contributing factors

- **Two sources of truth for agent behavior.** The rule lived in both AGENTS.md and a skill, and the gate's decision changed neither (measured; #1132 changes both).
- **The approval is the trigger.** With auto-merge on, Jim's approval merged the PR directly. Nothing between his tap and main checked who would land it (measured).
- **Burst of agent PR work after the usage reset.** Several threads were marking PRs ready and turning auto-merge on in the same hour; one more thread did it after the stop (measured: #1047, #1055, #1016, #1073).
- **No declared incident.** A stop that holds an approved PR is delivery stopped on every forge, a SEV2 by decision 0001, but no thread watches for it (measured).
- **Break-glass is improvised.** The only written break-glass procedure ([break-glass deploy](../../../deploy/docs/runbooks/break-glass-deploy.md)) is about rolling back Cloudflare deploys. Deploying a merger fix from a PR was done twice (#1095, #1131) without a written procedure, and push-main accepts any ref, so a live service can run a commit that isn't on main (measured).
- **Approvals dropped as main moves.** Once the gate resumed, GitHub dismissed Jim's 06:34 approval of #1133 a second later because its merge base changed, so each restart or landing burst costs him re-approvals (measured).
- **A second writer nobody remembered.** The old GitLab-to-GitHub push mirror was still on. It pushes GitLab's main over GitHub's, force included, with a deploy key that GitHub credits to Jim, so its 06:26 rewind looked like misuse of his account (measured).

## What went well

- The gate failed closed. It refused to land on top of a main it didn't know, so the two forges never diverged further.
- Once Jim asked, the cause was found in about 2 minutes, and auto-merge was off on every open PR within 3.
- Jim's restart choice was one card with three options and their costs; the fix was a reviewed PR that names the exact commit.
- Two threads found the same fix independently; the second handed its patch over instead of opening a duplicate PR.
- The odd force-push was traced to the mirror within about two minutes, and Jim's security log confirmed it, so no credentials were rotated needlessly.

## What made it harder

- No alert: Jim found it by noticing slowness.
- No way to clear a stop without a deploy, so recovery needed break-glass from a PR.
- The mirror's 06:26 force-push, credited to Jim, turned a recovery into a possible credential incident for two minutes, and briefly took #1130 off GitHub main.

## Playbook used

1. Turn auto-merge off on every open PR (agent).
2. Jim chooses how to restart (card): adopt the bypassing commit by break-glass.
3. Open a PR that names the exact commit to adopt (#1131), green checks (agent).
4. Jim approves it.
5. Deploy it from the PR by a manual push-main run (agent), following #1095's precedent.
6. The gate adopts, catches the behind forge up and resumes landing, #1128 and #1129 first (gate; the push mirror raced it at 06:26 and 06:27, and the gate landed from 06:29).
7. Land #1132 so agents never turn auto-merge on and the repository can't.

## Follow-ups

Epic `Incident 2026-12-05 auto-merge-bypassed-gate`.

| Issue | Owner project | Status |
| --- | --- | --- |
| [forge-push-mirror-stays-off](../../../forge/docs/issues/forge-push-mirror-stays-off.md): confirm the GitLab push mirror and its deploy key are gone, check they stay gone, and confirm every decision 0007 cutover step (Jim deleted the mirror at 06:32) | forge | open |
| Never auto-merge: AGENTS.md, the `open-pull-request` skill and the PR standard, and infra turns repo auto-merge off ([#1132](https://github.com/jimhillr/monorepo/pull/1132)) | forge, standards | PR open |
| [forge-only-gate-writes-main](../../../forge/docs/issues/forge-only-gate-writes-main.md): rulesets so only the gate can write main on both forges, no force-push | forge | open |
| Comment on each approved PR a stop holds up ([#1133](https://github.com/jimhillr/monorepo/pull/1133)) | forge | PR open |
| [forge-approve-once-per-change](../../../forge/docs/issues/forge-approve-once-per-change.md): GitHub dismisses Jim's approvals when main moves under a PR (#1133 at 06:34); the gate counts approvals on the head commit so he approves once per change | forge | open |
| [forge-gate-stop-pages-jim](../../../forge/docs/issues/forge-gate-stop-pages-jim.md): page Jim within 5 minutes of a stop; a watchdog polls `/v1/parity` | forge | open |
| [forge-gate-clear-stop](../../../forge/docs/issues/forge-gate-clear-stop.md): a standing, reviewed way to clear a stop without a deploy | forge | open |
| [forge-remove-adopt-main](../../../forge/docs/issues/forge-remove-adopt-main.md): remove the one-off `ADOPT_MAIN` after recovery | forge | open |
| [deploy-only-main-shas](../../../deploy/issues/deploy-only-main-shas.md): push-main refuses a ref not on main unless break-glass, which records it (the #1095 and #1131 gap); the guard (`chores deploy-ref`) is done, the daily live-vs-main check stays open | deploy | guard done; check open |
| Deploy token only for runs from main, so a branch's workflow copy can't skip the guard: the `production` environment is limited to main in infra's github stack and holds the token ([runbook](../../../standards/docs/runbooks/move-deploy-token-to-production.md), human task HUM-432E) | deploy | done in code; Jim's two approvals open |
| [operate-break-glass-dr-plan](../issues/operate-break-glass-dr-plan.md): the [reliability DR plan](../../../reliability/docs/plans/2026-12-break-glass-dr.md) with a break-glass procedure for each gate and main failure | operate, reliability | plan proposed; drills open |
| [operate-declare-gate-stops](../issues/operate-declare-gate-stops.md): a stop that holds an approved PR for 15 minutes is a SEV2 | operate | open |
