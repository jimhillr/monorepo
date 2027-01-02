# deploy

A dev-plane project. It owns everything that happens after a change lands on main: putting the right version of every jimhillr service live, one change at a time, in order, and undoing it when it breaks. It runs on its own Cloudflare compute, not on forge runners.

- Agent rules: [AGENTS.md](AGENTS.md) (every deploy serves `/version.json`)
- Mission: [docs/mission.md](docs/mission.md)
- Roadmap: [docs/roadmap.md](docs/roadmap.md)
- Decisions: [0001 A deploy domain that owns everything after merge](docs/decisions/0001-deploy-domain.md), [0002 Status endpoints: /livez, /readyz, /startupz, /healthz, /infoz](docs/decisions/0002-status-endpoints.md), [0004 Deploy, deliver, distribute](docs/decisions/0004-deploy-deliver-distribute.md), [0005 Safe to deliver: evidence before traffic](docs/decisions/0005-safe-to-deliver.md)
- Service: [deploy/service](service/README.md) (keeps the bundles Push Main builds; the lease and the deploy steps, local only so far)
- Plans: [multi-forge deploys](docs/plans/2026-11-multi-forge-deploys.md)
- Standards: [zero-downtime deploys and rollbacks](docs/zero-downtime.md) (ZDD rules)
- Issues: [issues](issues), [docs/issues](docs/issues)
- Runbooks: [break-glass deploy](docs/runbooks/break-glass-deploy.md)
- User docs: [docs/user/README.md](docs/user/README.md)
- Works with: [forge](../forge/README.md) (the gate says what landed, in order, through the [event hub](../operate/events/README.md)), [infra](../infra/README.md) (the OpenTofu stacks), [tofu_state](../tofu_state/README.md) (state and its lock)
