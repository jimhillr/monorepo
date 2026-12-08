# 0002. Post-quantum cryptography wherever it is feasible, backed by a bill of materials and a cryptography inventory

- Status: Proposed
- Decided by: Jim (on approving the pull request that adds this record)
- Date: 2026-12-05
- Asked by: Jim, 2026-12-04: "Based on the announcement from the NSA,
  <https://www.nsa.gov/Press-Room/Press-Releases-Statements/Press-Release-View/Article/4662430/nsa-advises-immediate-transition-to-post-quantum-cryptography-to-protect-nation/>,
  we should always use post quantum encryption whenever feasible. We
  should also design tooling for Bill of materials and encryption
  inventories."
- Plan: [2026-12-sbom-and-crypto-inventory.md](../plans/2026-12-sbom-and-crypto-inventory.md)
  (the tooling design)
- Builds on: [risk 0001](0001-bug-bounty-program.md) (the domain),
  [0037](../../../standards/docs/decisions/0037-technology-facet.md)
  (technologies detected from files), the threat check
  ([security.md](../../../standards/docs/security.md#threat-models)),
  the code quality ratchet
  ([decision 0015](../../../standards/docs/decisions/0015-code-quality-process.md))
- Further reading: the Rust Foundation's "Rust, Post-Quantum
  Cryptography, and You" (2026-12-04), summarized in
  [athenaeum](../../../athenaeum/resources/security/rust-post-quantum-cryptography.md)
- Domain: risk (end users' privacy, data and security). Owner:
  `risk-reviewer` (today still named `threat-reviewer`, Jim).

## Context

On 2026-12-02 the NSA published "NSA Advises Immediate Transition to
Post-Quantum Cryptography to Protect National Security Systems", with an
advisory, "Immediate Actions to Push Toward Post-Quantum". The NSA site
can't be reached from our agent sandboxes, so this summary comes from the
press coverage and should be checked against the advisory itself:

- It tells national security system owners, operators and vendors to
  **accelerate the move to post-quantum cryptography (PQC) now**, citing
  findings that frontier AI companies disclosed to the US government.
- It lists six actions, **inventory first**: find every use of
  cryptography (TLS, SSH, PKI, code signing, identity credentials), then
  TLS 1.3 with hybrid post-quantum key exchange
  ([RFC 10024](https://www.rfc-editor.org/rfc/rfc10024), no fallback to
  classical-only handshakes), post-quantum roots of trust, re-signing
  certificates and code, vendor and firmware updates, and isolating what
  can't be upgraded.
- The algorithms are CNSA 2.0's: ML-KEM-1024 for key establishment,
  ML-DSA-87 for signatures, AES-256 and SHA-384 or SHA-512. CNSA 2.0 is
  required for new national security system purchases from 2027.
- Large vendors, Cloudflare and Anthropic among them, signed a joint
  statement backing the move to NIST's post-quantum standards.

We are not a national security system, but the reason applies to our end
users too: anything sent today under classical key exchange can be
recorded now and decrypted once a large quantum computer exists
("harvest now, decrypt later"). Cookbook's family recipes, sign-in tokens
and backups are the data that would leak.

What we have today (counted from the lockfiles on `main`, 2026-12-05):

| Where | What | Post-quantum today? |
| --- | --- | --- |
| Browsers to our sites | TLS at Cloudflare's edge | Cloudflare offers the hybrid X25519MLKEM768 group to browsers that support it |
| Rust HTTPS clients (`reqwest` in 7 lockfiles) | `rustls` in 9 lockfiles, with the `ring` provider in 9 and `aws-lc-rs` in 1 (luggage) | Only with `aws-lc-rs`, whose rustls provider includes X25519MLKEM768 (first with `prefer-post-quantum`); `ring` has no ML-KEM |
| Sign-in (auth_sdk, cahokia, cookbook) | Auth0 tokens signed RS256 | No: the vendor chooses the algorithm |
| GitHub Apps (forge merger, reviewer, secrets broker) | App JWTs signed RS256 | No: GitHub accepts only RS256 |
| Webhooks and internal tokens | HS256, HMAC-SHA-256 | Symmetric, so already safe enough at 256 bits |
| Integrity | SHA-256 (git, Cargo checksums, our own hashing) | Hashes are only weakened, not broken, by quantum computers |

Nothing lists this today; the table above took a grep across 33
`Cargo.lock` files and 7 `package-lock.json` files. That is the gap the
inventory closes.

## Options

| Option | What | Money a month | Effort |
| --- | --- | --- | --- |
| A. Do nothing until vendors switch | Rely on Cloudflare, browsers and crates to move us | $0 | None, but no one knows where we stand |
| B. **Rule plus inventory (recommended)** | A "post-quantum where feasible" rule with a ratchet, and two `chores` commands that list our software and our cryptography | $0 (Rust in our own CI) | About 4 to 6 sessions to build, then minutes a week |
| C. Buy a scanner | A commercial CBOM or PQC readiness product | Paid, not on the approved vendor list | Low build, ongoing vendor |
| D. Rewrite now | Replace every classical algorithm in one push | $0 | Weeks, and blocked by Auth0 and GitHub anyway |

## Decision

Option B.

### The rule

**Use post-quantum cryptography wherever it is feasible.** Concretely:

1. **Key exchange in transit is first**, because it is what harvest now,
   decrypt later attacks. Every TLS connection we control negotiates
   TLS 1.3 with a hybrid post-quantum group (X25519MLKEM768 today, as
   standardized in RFC 10024) when the peer supports it:
   - Rust clients and servers use `rustls` with the `aws-lc-rs` provider
     and its `prefer-post-quantum` feature, not `ring`, wherever it builds.
     WebAssembly targets (Workers, Dioxus web) use the host's TLS, which
     is Cloudflare's or the browser's. The minimum crate versions the
     Rust Foundation recommends (rustls 0.23.48, ureq 3.6.0, openssl-sys
     0.9.110 with OpenSSL 3.5) and their check, `chores pqc-deps`, are in
     [rust-post-quantum.md](../rust-post-quantum.md).
   - Cloudflare zones and Workers keep post-quantum TLS on to visitors
     and to origins (an `infra` setting where a provider covers it,
     decision 0007).
2. **New choices we make freely use the post-quantum or the strongest
   CNSA 2.0 option.** New signing we own (release artifacts, backups,
   audit trailers if we ever sign them) uses ML-DSA, or a hybrid of
   ML-DSA and Ed25519 while tools catch up. New encryption of stored data
   uses AES-256-GCM or ChaCha20-Poly1305 with 256-bit keys, and key
   wrapping uses ML-KEM (or a hybrid with X25519) where the tool supports
   it. New hashing we choose uses SHA-384, SHA-512 or BLAKE3; SHA-256
   stays where a format fixes it (git, Cargo, Subresource Integrity).
3. **Feasible has a test.** A use is "not feasible" only when a vendor or
   format we must use doesn't offer a post-quantum option (Auth0 RS256
   tokens, GitHub App JWTs), when no maintained Rust crate or runtime
   offers one for that target, or when it would break a product's users.
   Each such use is listed in the inventory as an **exception** with its
   reason and a review date, never silently.
4. **Only down, never up.** The count of classical-only public-key uses in
   the inventory is a ratchet, like the code quality findings: a PR may
   lower it, not raise it, unless it adds an exception Jim approves.
5. **Inventory first.** The software bill of materials and the
   cryptography inventory in the [plan](../plans/2026-12-sbom-and-crypto-inventory.md)
   are how we know where we stand. Each gap they find becomes an issue
   file in the owning project.

The rule is rule 6 in [security.md](../../../standards/docs/security.md#rules),
with a one-line pointer in the root `AGENTS.md`.

## Cost at scale

Everything runs in `chores` inside CI we already have, with no new vendor
and no network. Effort is Claude Code sessions; numbers are estimates.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 30 projects, 33 Cargo and 7 npm lockfiles) | $0 | GitHub Actions minutes: the inventory adds well under a minute to PR CI for changed projects and one weekly run of a few minutes | Build: 4 to 6 sessions (rule, SBOM, crypto inventory, ratchet, first migrations). Migrations: about one session per project moving `ring` to `aws-lc-rs`, 9 projects |
| 5x (about 150 projects) | $0 | Weekly full run of 5 to 10 minutes, still far under the free minutes | Same build; one migration session per new project only if it starts on `ring` (the rule stops that) |
| 100x (about 3,000 projects) | $0 for the tool; a hosted dependency-tracking service could make sense here and would need Jim's sign-off | Weekly full run would pass an hour; split it by project, run only changed projects | Exceptions review becomes a standing actor run each week, about one session |

The C build dependency of `aws-lc-rs` adds a little compile time (it
needs a C compiler and, on some targets, CMake), which costs CI minutes on
every project that switches; we measure it on the first migration.

## Downsides

- **Hybrid groups are bigger.** X25519MLKEM768 adds about 1 KB each way
  to the TLS handshake. That is negligible for our sites but is measured
  by the performance domain on the first migration.
- **`aws-lc-rs` is C, not pure Rust.** It brings a C toolchain into builds
  that are pure Rust today, and a different supply chain. It is the
  provider rustls itself recommends, and it is the only maintained one
  with ML-KEM today.
- **Vendors decide much of it.** Auth0 and GitHub tokens stay RS256 until
  they change. The rule can only record them and check again.
- **Pre-standard pieces.** Some hybrid formats (signature hybrids,
  post-quantum `age` recipients) are newer than the NIST standards
  themselves; we use them only where a maintained implementation exists.
- **Secondary sources.** The NSA pages were not reachable from the
  sandbox, so the summary in Context relies on press coverage of the
  advisory.

## Work if accepted

- The tooling phases in the [plan](../plans/2026-12-sbom-and-crypto-inventory.md),
  each an issue file in `risk/docs/issues/`.
- Issue per project still on `ring`: move `rustls` to `aws-lc-rs` with
  `prefer-post-quantum` (auth_sdk, bear_down, cahokia, cookbook, evals,
  forge/ci/gate, homer, luggage, pane), filed from the first inventory run
  rather than by hand.
- Issue in `infra`: keep post-quantum TLS to origins on for every zone,
  as IaC where the Cloudflare provider covers it.
- Exceptions for Auth0 and GitHub App signing, recorded in the first
  inventory with a six-month review date.
