# reliability

A dev-plane project. It owns how everything we run stays up: the uptime and recovery targets, the rule that every vendor dependency has two SaaS seats and one self-hosted seat, the map of what can fail together, and the drills that prove a switch or a restore works. Deploy and operate meet the targets; reliability sets them and reviews designs against them.

- Mission: [docs/mission.md](docs/mission.md)
- Roadmap: [docs/roadmap.md](docs/roadmap.md)
- Rules: [vendor redundancy](docs/vendor-redundancy.md) (REL-1xx), [uptime and failure domains](docs/uptime.md) (REL-2xx)
- Register: [every vendor dependency and its three seats](docs/vendors.md)
- Decisions: [0001 A reliability domain](docs/decisions/0001-reliability-domain.md), [0002 Two SaaS seats and one self-hosted seat](docs/decisions/0002-two-saas-one-self-hosted.md), [0005 Recover a product whose data is broken](docs/decisions/0005-recover-a-product-whose-data-is-broken.md)
- Plans: [vendor seats and uptime](docs/plans/2026-11-vendor-seats-and-uptime.md), [break-glass disaster recovery](docs/plans/2026-12-break-glass-dr.md)
- Runbooks: [docs/runbooks](docs/runbooks) (the break-glass procedures)
- Research: [what restoring a Cloudflare database does](docs/research/2026-12-database-restore-trial.md)
- Issues: [docs/issues](docs/issues)
- User docs: [docs/user/README.md](docs/user/README.md)
- Works with: [forge](../forge/README.md) (the first dependency built this way), [deploy](../deploy/README.md) (rolls a change out seat by seat), operate (measures uptime, pages and runs incidents), [secrets](../secrets/README.md) (where a secret may live), [risk](../risk/README.md) (end-user data on any seat), [cost](../cost/README.md) (what each seat costs)
