# Break-glass: deploy a commit that is not on main

Part of the [break-glass disaster recovery plan](../plans/2026-12-break-glass-dr.md), procedure 3.

- **Who:** Jim only (Jim, 2026-12-05: "Only me"). An agent may start the run once Jim has approved the PR's head commit; nobody else's approval counts, and the guard checks it is his.
- **When:** only when a fix must go live and can't land on main first. Today that means the gate or merger is broken or stopped and the fix is to the merger itself ([procedures 1 and 2](../plans/2026-12-break-glass-dr.md#procedures)). Never to skip review, a red check or a slow queue.
- **Cost:** $0. One Push Main CI/CD run (GitHub Actions free minutes).
- **Permissions:** `actions: write` on `jimhillr/monorepo` to start the run; Jim's GitHub account to approve the PR. Secrets: none new; the run uses the deploy secrets it already has.

Precedents: [#1095](https://github.com/jimhillr/monorepo/pull/1095) ([run 46684669393](https://github.com/jimhillr/monorepo/actions/runs/46684669393), Dec 1) and [#1131](https://github.com/jimhillr/monorepo/pull/1131) ([run 47488452114](https://github.com/jimhillr/monorepo/actions/runs/47488452114), Dec 5). Both were done before this procedure existed; the guard below is what they lacked.

## Steps

1. **Declare or join the incident.** A break-glass deploy is always part of an incident record ([incident response](../../../operate/docs/runbooks/incident-response.md)). The commander thread is the only one that asks Jim.
2. **Open the fix as a normal PR** on GitHub, as small as it can be, with green checks. Its description says "BREAK-GLASS" in `## Risk changes` and links the incident.
3. **Jim approves the PR's head commit.** Any later push needs a new approval: the guard checks the approval is on the exact commit deployed.
4. **Start Push Main CI/CD from main** (Actions tab > Push Main CI/CD > Run workflow, branch `main`; never another branch) with:
   - `project`: the one project to deploy, such as `forge/merger`;
   - `ref`: the PR's head commit SHA (40 hex);
   - `break_glass`: ticked;
   - `reason`: one sentence on why main can't wait;
   - `pr`: the PR number.

   Through the API: `gh api -X POST repos/jimhillr/monorepo/actions/workflows/push-main.yml/dispatches -f ref=main -f 'inputs[project]=forge/merger' -f 'inputs[ref]=<sha>' -F 'inputs[break_glass]=true' -f 'inputs[reason]=<why>' -f 'inputs[pr]=<n>'`.
5. **The guard job** (`chores deploy-ref`) refuses the run unless the run is on main, the commit is the PR's head and Jim (`jimhillr`) approved that head. With no `break_glass`, any commit not on main is refused. Its job summary is the record: commit, PR, reason and who started it, and a `BREAK-GLASS` warning on the run.
6. **Verify:** the deploy job's "Check live version.json" step names the commit; for the merger, `GET /v1/coordinator` shows the expected state.
7. **Record it:** add the run link, commit and time to the incident timeline.

## Back to normal

The procedure is finished only when all of these hold; the incident stays open until then.

- The PR lands on main through the gate (Jim's approval is already there).
- The next push-main run deploys the project from main, so the live `/version.json` names a commit on main.
- Any one-off setting the fix added (such as `ADOPT_MAIN`) is removed by a later PR ([forge-remove-adopt-main](../../../forge/docs/issues/forge-remove-adopt-main.md)).
- The incident record lists the run under its timeline.

## Known gaps

- A run started from a branch other than main runs that branch's copy of the workflow, which could leave the guard out. Closed 2026-12-13: the deploy token is only in the `production` environment, which only main may use, so such a run gets no token ([move the deploy token](../../../standards/docs/runbooks/move-deploy-token-to-production.md)). This procedure is unaffected: it starts from main.
- Nothing yet notices a live commit that never reaches main: the daily check is in [deploy-only-main-shas](../../../deploy/issues/deploy-only-main-shas.md).
