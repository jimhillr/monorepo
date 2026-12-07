# Rust, Post-Quantum Cryptography, and You

- **Owner:** The Rust Foundation.
- **Original:**
  <https://rustfoundation.org/media/rust-post-quantum-cryptography-and-you/>
  (published 2026-12-04, updated 2026-12-05).
- **Licence:** copyright the Rust Foundation. Summary only here, with the
  post's check commands quoted for reference.
- **Added:** 2026-12-07, by Jim: "relevant to our encryption". Rewritten
  the same day from the full text Jim pasted; the first version was built
  from secondary sources because our sandboxes can't reach the site.

The Foundation wrote it in answer to the NSA's 2026-12-02 release, "NSA
Advises Immediate Transition to Post-Quantum Cryptography to Protect
National Security Systems", which CISA, the US Government, Mozilla,
OpenAI, Anthropic, AWS, Google Chrome, Cloudflare and others followed
with statements to shorten post-quantum timelines. It is the same
advisory behind
[risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md).

## What the post says

**For most Rust users post-quantum support already exists**: rustls,
openssl and native-tls support it, and most common crates default to one
of them. Make sure your crypto library supports post-quantum algorithms
for your use, keep it up to date, and watch RustSec advisories (security
and maintenance) by running `cargo-deny` or `cargo-audit` in CI. For
lower-level needs, RustCrypto's `ml-kem`, `ml-dsa` and `slh-dsa` crates
implement the primitives.

**Ecosystem gaps** (top 1,000 crates, as of 2026-12-04):

| Crate | Finding |
| --- | --- |
| rustls | Post-quantum key exchange by default since 0.23.27 (May 2025), but through a default-on feature: many downstreams set `default-features = false` and lost `prefer-post-quantum` without knowing. 0.23.48 (2026-12-03) always prefers PQ key exchange, prefers safer elliptic curves when PQ is unavailable, and deprecates the `ring` provider. |
| hyper | `hyper-rustls` defaults to PQ with rustls 0.23.48. |
| reqwest | PQ from 0.12 with `native-tls`; from 0.13 with either `native-tls` or `rustls` (the new default). |
| ring | No PQ support. |
| quinn, quinn-proto | Use `ring` by default; enable `rustls-aws-lc-rs`. |
| native-tls | System-dependent: needs OpenSSL 3.5+ on most platforms, and has no PQ on macOS, whose Secure Transport API is deprecated. |
| ureq | Defaults to PQ through `aws-lc-rs` from 3.6.0 (2026-12-05). |
| rcgen | Uses `ring` by default; enable `aws_lc_rs` (ML-DSA through `aws_lc_rs_unstable`). |

**Recommendations:**

1. Every rustls consumer updates to 0.23.48.
2. Every ureq consumer updates to 3.6.0, which defaults to `aws-lc-rs`
   (preferred over turning on `aws-lc-rs` in an older ureq, since 3.6.0
   also brings rustls 0.23.48).
3. rustls users use the `aws-lc-rs` (default) or `rustls-graviola`
   provider. Third-party providers aren't maintained by the rustls team.
4. Every `ring` user migrates to a library with PQ support.
5. Users of crates built on openssl use OpenSSL 3.5+.

**Check one-liners** (a hit is a place to look, not always a problem):

| Check | Command |
| --- | --- |
| rustls without prefer-post-quantum | `cargo tree --workspace --prefix none -f "{p} {f}" 2>/dev/null \| grep -E '^rustls v' \| grep -vE '[ ,]prefer-post-quantum(,\| \|$)' \| sed 's/ *(\*)$//' \| sort -u` |
| rustls with ring enabled | `cargo tree --workspace --prefix none -f "{p} {f}" 2>/dev/null \| grep -E '^rustls v[^ ]+ ([^ ]*,)?ring(,\| \|$)\|^rustls v0\.([0-9]\|1[0-9]\|2[01])\.'` |
| Other ring usage | `cargo tree --workspace --prefix none -f "{p} {f}" \| grep -E '^ring v'` |
| openssl-sys < 0.9.110 | `cargo tree --workspace --prefix none -f "{p} {f}" \| grep -E '^openssl-sys v0\.([0-8]\.[0-9]+\|9\.([0-9]\|[1-9][0-9]\|10[0-9]))( \|$)'` |
| OpenSSL < 3.5 (static) | `strings "<YOUR_BINARY>" \| grep -m1 -E '^OpenSSL [0-9]+\.[0-9]+' \| grep -E '^OpenSSL ([0-2]\|3\.[0-4])\.'` |

**The Rust project's own work:**

- crates.io, index.crates.io and static.crates.io support PQ and prefer
  it (Fastly CDN services moved to PQC, #1379). crates.io
  servers run OpenSSL 3.5+; the database upgrade is in progress; secrets
  are stored with AES-256-GCM. Trusted Publishing tokens from GitHub
  aren't PQ yet; crates.io is preparing for when they are.
- cargo: versions from rustup default to PQ since 1.89 (August 2025) on
  every platform except Windows, where no version does without manual
  configuration (rust-lang/cargo#17857).
- rustup: supports PQ since 1.28.0 (March 2025), but up to 1.29.3 doesn't
  prefer PQ over classical groups; 1.29.4 is planned to.
- Infrastructure: tracking issue "Move to Post-Quantum Cryptography"
  (#1376) and raising TLS policies on AWS (#1377).

## What we take

All of the recommendations, in
[risk/docs/rust-post-quantum.md](../../../risk/docs/rust-post-quantum.md)
and rule 6 of [security.md](../../../standards/docs/security.md#rules):

- The version floors (rustls 0.23.48, ureq 3.6.0, openssl-sys 0.9.110
  with OpenSSL 3.5), `aws-lc-rs` everywhere, the `aws-lc-rs` features of
  quinn and rcgen, and no `ring`.
- The one-liners, rewritten in Rust as `chores pqc-deps` (PQC-101 to
  PQC-106), which reads each `Cargo.lock` instead of running `cargo tree`,
  so it needs no download and runs in every audit.
- `cargo-deny` in CI, which we already run (SEC-003).
- The work to get there:
  [risk/docs/issues/rustls-off-ring.md](../../../risk/docs/issues/rustls-off-ring.md).

## What we leave

- **OpenSSL and native-tls.** We standardise on rustls, so the OpenSSL
  3.5 advice only matters for a crate that drags native-tls in; we
  replace that crate rather than upgrade OpenSSL. The static-binary
  OpenSSL check isn't automated: we build no binary that links it.
- **`rustls-graviola`.** A third-party provider; we stay on `aws-lc-rs`
  unless a decision says otherwise.
- **RustCrypto primitives.** `ml-kem`, `ml-dsa` and `slh-dsa` exist, but
  adopting them for production is a risk decision of its own.
- **Signatures.** The post is about key exchange in transit. Our signing
  choices (ML-DSA, or a hybrid with Ed25519, as in
  [forge decision 0010](../../../forge/docs/decisions/0010-generated-changes.md))
  come from risk decision 0002.
- **WebAssembly targets** (Workers, Dioxus web) use the host's TLS,
  Cloudflare's or the browser's, so the crate advice doesn't apply there.
- **Windows cargo and Trusted Publishing.** We don't build on Windows or
  publish crates.
