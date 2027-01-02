---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 5: deploys off runners"
order: 54
added: 2026-12-25
blocked_by: [forge/issues/deploys-2-keep-the-checked-bundle.md, forge/issues/deploys-3-deploy-credential-for-our-runner.md]
---

Deploy one low-risk Worker from our side instead of Push Main: `operate/events`, which is private and serves no customer. Needs [deploys-2](deploys-2-keep-the-checked-bundle.md), [deploys-3](deploys-3-deploy-credential-for-our-runner.md) and the lease ([deploy/service](../../deploy/service/README.md), built, and live only to keep bundles).

1. Start from the gate's merged event on the event hub (operate decision 0004), with a sweep of `main` for a missed event. Refuse a commit that isn't on `main`.
2. Take the target's lease, so an older landing never replaces a newer one and two deploys of one target never overlap. Different targets deploy at the same time; the job runner's one-run-at-a-time rule is too strict for this.
3. Upload the bundle `main` built, once its hash checks out, check `/version.json` or the version's record, and write the result where pane reads it. Follow the split into deploy and deliver of decision [deploy 0004](../../deploy/docs/decisions/0004-deploy-deliver-distribute.md) and any later amendment.
4. Run beside Push Main in dry-run for a day and compare, then take the target out of Push Main's deploy jobs in the same PR that turns it on. Turning it back is reverting that PR.

About $0 to $2 a month for every target together. Done when a landing that changes only `operate/events` goes live without a GitHub deploy job, with its time from landing to live written here.
