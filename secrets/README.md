# secrets

A dev-plane project, whose main piece will be a service (secret management). It owns how jimhillr makes, stores, hands out, rotates and audits every secret our own automation uses: vendor tokens, passwords, keys and signing material. It sets where a job that needs a secret may run, which is why compute choices in other domains (forge CI on Flux, deploy's tofu runs) check here first.

- Mission and vision: [docs/mission.md](docs/mission.md)
- Roadmap: [docs/roadmap.md](docs/roadmap.md)
- The model: every secret has a domain, plane, kind and credential level ([plan section 2](docs/plans/2026-11-secrets-vision.md#2-the-model))
- Our current stance, in one page: [docs/stance.md](docs/stance.md)
- Decisions: [docs/decisions](docs/decisions) (latest: [0003 Declared secrets, named by kind](docs/decisions/0003-declared-secrets-named-by-kind.md), Accepted)
- Plans: [long-term vision and the Flux path](docs/plans/2026-11-secrets-vision.md), [Zero-trust dev plane and Claude migration](docs/plans/2026-12-zero-trust-dev-plane.md)
- Issues: [docs/issues](docs/issues)
- User docs: [docs/user/README.md](docs/user/README.md)
- Works with: [forge](../forge/README.md) (git-host tokens, the OIDC token exchange in its phase 4), deploy (deploy and infra tokens, once it lands), [infra](../infra/README.md) (Infra Mint, IAC-002 and IAC-005), [tofu_state](../tofu_state/README.md) (state passwords and passphrase), [standards](../standards/docs/security.md) (SEC-001 and the rotation table)

Secrets of end users (their passwords, sessions, personal data) aren't in scope. Those belong to the risk domain and `standards/docs/security.md`. This domain covers the secrets our machines hold to run jimhillr.
