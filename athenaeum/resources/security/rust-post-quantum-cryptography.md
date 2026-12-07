# Rust, Post-Quantum Cryptography, and You

- **Owner:** The Rust Foundation.
- **Original:**
  <https://rustfoundation.org/media/rust-post-quantum-cryptography-and-you/>
  (published 2026-12-04).
- **Licence:** copyright the Rust Foundation. Summary only here.
- **Added:** 2026-12-07, by Jim: "relevant to our encryption".

The Foundation wrote it in answer to the NSA's 2026-12-02 advisory to move
to post-quantum cryptography now, the same advisory behind
[risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md).
Our agent sandboxes can't reach rustfoundation.org, so this summary was
put together from coverage and issue threads that quote the post (listed
under Sources). Check it against the original before leaning on a version
number.

## What we take

- **Much of the Rust ecosystem already has post-quantum key exchange**
  through its TLS libraries, but whether you get it depends on the crate
  version, the crypto provider, feature flags and the platform. Check;
  don't assume.
- **rustls 0.23.48 or later.** That release always prefers the hybrid
  post-quantum key exchange (X25519MLKEM768) and deprecates the `ring`
  provider.
- **Move off `ring`.** It has no ML-KEM, so a rustls built on it can't
  offer post-quantum key exchange. Use the `aws-lc-rs` provider, which is
  rustls's default.
- **`native-tls` and OpenSSL:** post-quantum key exchange only from
  OpenSSL 3.5. On other platforms native-tls uses the OS TLS stack, which
  moves at the OS vendor's pace.
- **Watch advisories.** Run `cargo-deny` or `cargo-audit` and follow
  RustSec, so an old crypto crate shows up as a finding instead of sitting
  in a lockfile.
- **Check the tree.** `cargo tree -i ring` and `cargo tree -i aws-lc-rs`
  in a project show which crates pull each provider in, often through
  `reqwest`'s or a client SDK's default features.
- **Rust's own sites already serve post-quantum TLS**, and crates.io is
  moving its delivery services to prefer it, so `cargo` downloads are
  covered from the server side once the client is too.

## What we leave

- **OpenSSL and native-tls.** We already standardise on rustls (security
  rule 6), so the OpenSSL 3.5 advice only matters for a crate that drags
  native-tls in; we replace that crate rather than upgrade OpenSSL.
- **Signatures.** The post is about key exchange in transit. Our choices
  for signing (ML-DSA, or a hybrid with Ed25519, as in
  [forge decision 0010](../../../forge/docs/decisions/0010-generated-changes.md))
  come from risk decision 0002, not from this post. Pure-Rust `ml-kem`
  and `ml-dsa` crates exist in RustCrypto, but we haven't approved them
  for production yet.
- **WebAssembly targets** (Workers, Dioxus web) use the host's TLS,
  Cloudflare's or the browser's, so none of the crate advice applies there.

## Where it shows up

- Rule 6 in [security.md](../../../standards/docs/security.md#rules) and
  [risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md)
  (rustls on `aws-lc-rs` with `prefer-post-quantum`, not `ring`).
- The cryptography inventory in the
  [SBOM and crypto inventory plan](../../../risk/docs/plans/2026-12-sbom-and-crypto-inventory.md),
  which counts `ring` and `aws-lc-rs` per lockfile.
- [risk/docs/issues/rustls-off-ring.md](../../../risk/docs/issues/rustls-off-ring.md):
  on 2026-12-07 every Rust lockfile with rustls was on 0.23.46 or 0.23.47
  with `ring`.

## Sources used for this summary

- The original (not reachable from our sandboxes):
  <https://rustfoundation.org/media/rust-post-quantum-cryptography-and-you/>
- rust-cookbook issue quoting its recommendations:
  <https://github.com/rust-lang-nursery/rust-cookbook/issues/983>
- binance-connector-rust issue on its rustls and native-tls advice:
  <https://github.com/binance/binance-connector-rust/issues/123>
- Discussion: <https://hn.today/s/rust-post-quantum-cryptography-and-you>
