# secrets: agent rules

Rules the `secrets` domain owns. They apply to every project, not only to work in this folder. The root `AGENTS.md` keeps a one-line pointer to each. Moved here from the root `AGENTS.md` on 2026-11-28 ("Docs live in their domains"); the [stance](docs/stance.md) lists the same rules in one place.

## Rules

- **No secrets in git or state (Jim, 2026-11-26).** "Never commit secrets
  to git or store them in tf state." No secret value (token, password,
  client secret, key) is ever committed, and none may be in OpenTofu
  state, not even encrypted. OpenTofu never generates or copies a
  secret, and the `infra` plan guard IAC-002 fails any plan that would
  put a sensitive value in state. Secrets are stored only as GitHub or
  vendor secrets. A person makes only the bootstrap credentials in
  `infra-credentials`; the Infra Mint workflow makes every other infra
  secret, piping each value straight into a GitHub secret so no one sees
  it (Jim, 2026-11-27,
  [decision 0011](../standards/docs/decisions/0011-mint-secrets-by-workflow.md)).
  A new credential is declared in `infra/docs/secrets.toml`, not written
  as a human task; Infra Mint makes it once the PR lands (decision 0004). Every long-lived secret has a rotation cadence and owner in
  [standards/docs/secret-rotation.md](../standards/docs/secret-rotation.md)
  (Jim, 2026-11-27): Infra Mint rotates what it makes every quarter, and
  a settings check reminds Jim of the rest. A PR that adds a long-lived
  secret adds its row there.
  The [secrets domain](README.md) owns these rules; its
  [stance](docs/stance.md) lists them all in one place, and it
  decides where a job that needs a secret may run (Jim, 2026-11-28).
- **Second approval for credentials (Jim, 2026-11-26).** A credential
  change (new or edited Auth0 apps and grants, token scopes, Access
  policies, GitHub secrets, environments or rulesets) applies only after
  Jim approves its run in the `infra-credentials` GitHub environment, on
  top of the PR approval
  ([decision 0010](../standards/docs/decisions/0010-credential-second-approval.md)).
  Agents never approve a `credential-change` PR, never put a
  credential-capable token anywhere but that environment, and never ask
  for admin rights for `jimhillr-agt` or the Claude GitHub App.
- **Zero-Trust first for the dev plane; minimum managed secrets (Jim,
  2026-12-02).** Every deployed dev-plane endpoint sits behind Cloudflare
  Access by default (with Workers verifying `Cf-Access-Jwt-Assertion` and
  failing closed `503` when Access vars are absent, and an explicit minimal
  bypass allow-list only for status/version, device-flow, verified webhook
  HMAC, or verified CI OIDC routes). Prefer Service Bindings, Access human
  sign-in, CI OIDC, and browser-approved short-lived sessions (`chores creds
  login`) over static API keys or Basic Auth passwords. Plan:
  [2026-12-zero-trust-dev-plane.md](docs/plans/2026-12-zero-trust-dev-plane.md).
- **A key lives only in its target secret; lost means rotate (Jim,
  2026-12-07).** "I never save keys anywhere but their target env secret
  to reduce leakage possibility. If we lose it, we rotate it. So all keys
  should be easily rotatable." A credential a person makes is created and
  pasted straight into the one secret its job reads, in one sitting: never
  a password manager, a note, a chat or a second copy. Every runbook that
  makes a key therefore puts create and paste in the same step, asks for
  it only once its target exists, and has an "Undo or rotate" section that
  makes rotating as easy as making; a lost key is rotated, never
  recovered. **Keys that seal data are the exception**
  ([decision 0005](docs/decisions/0005-own-keys-only-where-needed.md),
  proposed 2026-12-22): we make one only where a vendor's own encryption
  isn't enough (data in a public place, or a threat model that asks), the
  ones we keep (grants, state) can be rebuilt, Infra Mint never replaces
  one on its own, everything kept has a plain record beside it (what,
  who, when, SHA-256), and a key whose loss would lose data is archived
  at a second vendor before anything is sealed to it.
- **One key per workload, named after it at the vendor (Jim,
  2026-12-22).** "In general, a secret key/token should be 1-to-1 with
  it's user, so we should try to always name our keys in the vendor as
  the workload on our platform using it. That should make it very easy to
  find." Every vendor key or token is used by exactly one workload (a
  Worker, a Container app, a CI job), never shared, and its name or label
  at the vendor is that workload's resource ID (NAM-202), or the
  workload's current name until it has one. A runbook that has a person
  make a key says what to name it, and the key's row in
  [secret-rotation.md](../standards/docs/secret-rotation.md) and its
  `vendor_name` in `docs/secrets.toml` give that name. A replaced
  workload gets a new key and its old key is revoked
  ([decision 0006](docs/decisions/0006-one-key-per-workload-named-after-it.md)).
  This is the name **at the vendor**; the name of the slot the value sits
  in follows [decision 0003](docs/decisions/0003-declared-secrets-named-by-kind.md).
- **Bitwarden holds account recovery only, and every item is listed
  (Jim, 2026-12-08).** "I will store some secrets in my bitwarden
  account. Let's document exactly what secrets are there and when they
  were last rotated." Jim's Bitwarden holds only the recovery codes (or
  where a second passkey is kept) of the accounts the repo stands on,
  never a key or token. Each item has one file in
  [docs/vault/](docs/vault/README.md) with its `last_rotated` date, never
  its value; a PR that adds or drops such an account adds or deletes its
  file.
- **Secret management only issues tokens (Jim, 2026-12-07).** "Why would the
  broker be involved in this at all other than issuing tokens?" The
  secret management service (`jimhillr-secrets`, in `service/`) mints, hands out, verifies and
  revokes credentials, and nothing else: no application features, no
  application data, and no proxying of another service's requests. A
  feature that needs sessions to reach a service behind Cloudflare Access
  gets an Access service token from secret management and calls the service
  itself (Jim said so while designing [claims](../genai/docs/decisions/0003-claims-in-the-repo.md)).
  Jim, 2026-12-19: "Secret management should only ever be worried about secrets
  and secret management." The git and `/changes` relay that agent sessions
  push through ([forge decision 0014](../forge/docs/decisions/0014-app-only-push-through-broker.md))
  runs here only until it moves into a forge Worker
  ([forge decision 0015](../forge/docs/decisions/0015-relay-in-forge.md)).
  After that, secret management issues the relay's callers a short-lived
  token and hands the relay its forge tokens, and proxies nothing.
- **Say "secrets" and "secret management", never "broker" (Jim,
  2026-12-19).** "Maybe we just call it secrets and refer to everything it
  does as secrets or secret management." The domain and project are
  `secrets`, the Worker in `service/` is the secret management service, and
  what it does is secret management. Decisions, audits and reviews written
  before the rename keep the old word.
