# risk roadmap

The risk domain protects end users: their privacy, data, accounts and
identity ([README](../README.md)). Much of that work is owned by other
domains; this page lists it so it can be seen in one place, and links to
the owner's issues rather than copying them.

## Technical roadmap

### Now

- **Bug bounty.** Self-run, 1% of revenue shared for 12 months by each
  fixed risk report ([decision 0001](decisions/0001-bug-bounty-program.md),
  [plan](plans/2026-11-bug-bounty.md)). Owner: risk.
- **Known vulnerabilities on `main`.**
  [known-vulnerabilities-on-main.md](issues/known-vulnerabilities-on-main.md).
  Owner: risk.
- **secret management hardening, layers 1 and 2.** Cloudflare Access in front
  of `jimhillr-secrets`, then an audit log, alerts and wrong-key lockout
  ([secrets decision 0002](../../secrets/docs/decisions/0002-broker-hardening.md),
  [roadmap](../../secrets/docs/roadmap.md#secret-management-hardening)). A leaked
  agent key could mint tokens that push code toward products, so it
  matters to end users. Owner: secrets. Not urgent (Jim, 2026-11-29).
- **Post-quantum cryptography and inventories.** Hybrid post-quantum TLS
  wherever we control it, a software bill of materials and a
  cryptography inventory from `chores`, and a ratchet on classical
  public-key uses ([decision 0002](decisions/0002-post-quantum-cryptography.md),
  [plan](plans/2026-12-sbom-and-crypto-inventory.md)). The Rust
  dependency floors and their check are in
  [rust-post-quantum.md](rust-post-quantum.md). Owner: risk.

### Next

- **secret management hardening, layer 3.** The agent key rotated every 30
  days ([issue](../../secrets/docs/issues/service-agent-key-rotation.md)).
  Owner: secrets.

### Later

- **secret management hardening, layer 4.** mTLS or a platform workload
  identity instead of a static key, once Claude cloud sessions can present
  one ([issue](../../secrets/docs/issues/service-client-certificates.md)).
  Owner: secrets.
