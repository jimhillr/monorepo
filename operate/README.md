# operate

A dev-plane project, the third of build, deploy, operate. It owns everything after deploy has a change live and verified: logs, monitoring, alerts, paging and incidents, for the products and for the platforms we build with (forges, CI, vendors). It was called observability. Its reviewer role is `operate-reviewer` (Jim for now).

- Mission: [docs/mission.md](docs/mission.md)
- Roadmap: [docs/roadmap.md](docs/roadmap.md)
- Plans: [Zero-Trust Agent Observability & Telemetry Query Design](docs/plans/2026-12-agent-observability-zero-trust.md)
- Decisions: [0001 One incident process for everything we run or depend on, on any forge](docs/decisions/0001-incident-process.md)
- Services: [event hub](events/README.md) ([who can listen, and how](docs/subscription-format.md)), [job engine](job_engine/README.md)
- Runbooks: [incident response](docs/runbooks/incident-response.md)
- Incidents: [docs/incidents](docs/incidents/README.md), starting with the [2026-11-28 GitHub suspension](docs/incidents/2026-11-28-github-suspension.md)
- Issues: [docs/issues](docs/issues)
- User docs: [docs/user/README.md](docs/user/README.md)
- Works with: [deploy](../deploy/README.md) (freezes and rollbacks), [forge](../forge/README.md) (the hosts we watch), [risk](../risk/README.md) (incidents that touch end users' data), [telemetry](../telemetry/README.md) (events)

The watchdog Worker and paging choice are [operate decision 0002](docs/decisions/0002-observability.md), as amended by [operate decision 0005](docs/decisions/0005-three-alarm-levels.md), which sets the three alarm levels and how a page reaches Jim.
