# luggage 0003. Standard hybrid post-quantum cryptography, composed and reviewed, with nothing invented

- Status: Proposed (waiting on Jim; the crate choice also needs the risk
  domain)
- Date: 2026-12-07
- Asked by: Jim (project thread, 2026-12-07: "Encryption of the packages
  data needs to be solved"; and 2026-12-04: "We should always use post
  quantum encryption whenever feasible.")
- Plan: [2026-12-architecture.md](../plans/2026-12-architecture.md#2-sealing-and-keys)
- Builds on: [risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md),
  [security rule 6](../../../standards/docs/security.md#rules),
  [rust-post-quantum.md](../../../risk/docs/rust-post-quantum.md),
  [0001](0001-sealed-closet-on-dumb-lockers.md)

## Context

Sealed objects will sit with storage vendors for years, which is the
exact case "harvest now, decrypt later" describes, so luggage's
public-key steps must be post-quantum from the first byte (LUGG-107). The
code must also build for browsers and phones (WebAssembly and mobile
targets), where the `aws-lc-rs` library the repo uses for TLS is awkward
or unavailable. And luggage is the first place in the repo where we seal
data ourselves instead of letting TLS do it, so a mistake here is ours
alone.

What was checked on 2026-12-07 ([survey](../prior-art.md#sources)):
X-Wing, the hybrid of X25519 and ML-KEM-768 built to slot into HPKE, is
at draft 11 and not yet an RFC. The `age` tool ships it for its
post-quantum recipients since v1.3.0 and by default since v1.4.0.
RustCrypto has `ml-kem`, `ml-dsa` and an `x-wing` release candidate;
`libcrux` has a formally verified ML-KEM. A public review in July 2025
found no independently audited Rust crate covering these, and
[rust-post-quantum.md](../../../risk/docs/rust-post-quantum.md) says
adopting the RustCrypto crates needs a risk decision. No practical
post-quantum proxy re-encryption or attribute-based encryption exists.

## Decision (proposed)

1. **Invent nothing.** Luggage composes standard pieces in standard ways.
   Anything that needs a new primitive or a scheme without a standard is
   out ([decision 0002](0002-sharing-by-sealed-bags.md) on proxy
   re-encryption).
2. **Suite 1:**

   | Job | Choice |
   | --- | --- |
   | Sealing to a public key (devices, recipients, drop-offs) | HPKE (RFC 9180) with the highest-level hybrid KEM that exists without our building it (point 9): MLKEM1024-P384 if phase 0 finds a maintained Rust implementation, otherwise X-Wing (X25519 with ML-KEM-768) |
   | Signatures (log segments, grants, bags, receipts) | ML-DSA at the highest level a maintained crate offers (ML-DSA-87 today) and a classical signature together; both must verify |
   | Sealing data (tags, compartments, packs, the index) | ChaCha20-Poly1305 with a 256-bit key used for one message only |
   | Deriving keys | HKDF with SHA-512 |
   | Hashes (definition ids, salted field hashes, log chains) | SHA-512, cut to 256 bits where a short id is needed |
   | Stretching the recovery secret | Argon2id |
   | Random names and keys | The operating system's generator |

3. **Every sealed object starts with a suite id,** so a later suite (a
   higher ML-KEM level, a standardised X-Wing, a new signature) can be
   added and old objects re-sealed without changing the format.
4. **Hybrid, always.** Each public-key step pairs a post-quantum
   algorithm with a classical one, so a break in either alone opens
   nothing.
5. **Pure-Rust implementations that build for WebAssembly,** from
   RustCrypto or `libcrux`, chosen in phase 0 and recorded as a risk
   decision, since risk decision 0002 has not yet approved them. No
   `ring`, and no cryptography written by us beyond calling these.
6. **A written format with test vectors, then a public review, before
   any real person's data.** The byte-level format and key hierarchy are
   published as a spec in phase 0. The gate is the free public review
   Jim chose on 2026-12-08
   ([plan, question 1](../plans/2026-12-architecture.md#questions-for-jim)):
   a 60-day open call, the bug bounty, a second implementation from the
   spec, and fuzzing.
7. **`age` for the edges:** the recovery kit and plain exports use `age`
   with its post-quantum recipients, so a person can open them with a
   common tool.
8. **Listed in the cryptography inventory** with no classical-only use.
9. **The highest level available, never one we build** (Jim, 2026-12-08:
   "Lets use the highest level possible without building our own, but
   let's keep a todo to track this and update it to higher levels as soon
   as possible."). For each public-key job, phase 0 takes the strongest
   construction that is (a) specified by a standards body, as an RFC or
   a working-group draft, and (b) implemented in a maintained Rust crate
   that builds for our targets. Today that ladder is:

   | Job | First choice | Falls back to |
   | --- | --- | --- |
   | Hybrid KEM for HPKE | MLKEM1024-P384, defined in the IETF's post-quantum HPKE draft (draft-ietf-hpke-pq, revision 05, July 2026) | X-Wing (ML-KEM-768 with X25519), which `age` ships and RustCrypto and `libcrux` implement |
   | Signature | ML-DSA-87 with a classical signature | ML-DSA-65 with Ed25519 |

   We don't write a combiner or an HPKE KEM ourselves to reach a higher
   level. A [standing issue](../../issues/raise-the-cryptographic-level.md)
   re-checks the ladder and moves luggage up as soon as a higher rung
   meets (a) and (b); the suite id makes that a new suite, not a new
   format.

## Options

All are $0 a month at every scale: the algorithms are free and run on the
person's device. They differ in exposure and in what exists to build on.

| Option | What | Holds against a quantum computer | Holds if ML-KEM is broken | Rust and WebAssembly today | Money now / 5x / 100x |
| --- | --- | --- | --- | --- | --- |
| A. Classical only (X25519, Ed25519) | What most sealed-storage tools shipped until recently | No | Yes | Mature, audited | $0 / $0 / $0 |
| B. Post-quantum only (ML-KEM-1024, ML-DSA-87), the CNSA 2.0 levels | No classical half | Yes | No | Young crates | $0 / $0 / $0 |
| C. Hybrid at the ML-KEM-768 level: X-Wing (the fallback, and what we first recommended) | The rung below | Yes | Yes | Release-candidate crates; the construction `age` ships | $0 / $0 / $0 |
| **D. Hybrid at the ML-KEM-1024 level (Jim's choice, where it exists without our building it)** | MLKEM1024-P384 from the post-quantum HPKE draft | Yes | Yes | Specified in a working-group draft; a maintained Rust implementation is not confirmed, so phase 0 checks | $0 / $0 / $0 |

A fails rule 6. B bets everything on algorithms standardised in 2024. C
is the level TLS and `age` use and has Rust code today. D is stronger
and is specified (an earlier version of this record wrongly said no
standard hybrid existed at that level; the post-quantum HPKE draft
defines one), but we found no maintained Rust implementation on
2026-12-08. Jim's rule settles it: D wherever it can be picked up, C
until then, and never a hybrid of our own making.

## Consequences

- A risk decision is needed for the pure-Rust post-quantum crates
  ([issue](../../issues/architecture-phase-0-format-and-review.md)).
- Sizes grow: an X-Wing public key is about 1.2 KB and a sealed key about
  1.1 KB; a hybrid signature is about 3.4 KB. So keys are wrapped once
  per device or recipient, not per cube, and signatures cover log
  segments, not single cubes.
- The spec, its test vectors and the stand-alone reader become the
  definition of the format. The Rust crates are one implementation.

## Downsides

- **Young parts.** X-Wing is a draft and could change before it is an
  RFC; the suite id is the hedge. The pure-Rust crates lack independent
  audits.
- **It may start at 768.** If phase 0 finds no maintained Rust
  implementation of MLKEM1024-P384, luggage starts on X-Wing, below the
  CNSA 2.0 level that risk decision 0002 cites, until the standing issue
  moves it up. The classical half and the 256-bit symmetric keys are
  unaffected.
- **Higher levels are bigger.** At the 1024 level a sealed key is about
  1.7 KB and a hybrid signature about 4.7 KB.
- **No paid outside review.** Jim chose the free public review. It costs
  $0 and proves less: nobody is paid to read every line, so a quiet flaw
  can outlast the open call. The design answers by composing only
  standard pieces, and the choice is revisited before the first outside
  recipient.
- **Hybrid signatures are large,** which shapes the log format.
- **No audited fallback for WebAssembly** if the chosen crates turn out
  weak; the adapter boundary in `luggage_seal` keeps a swap small.

## Cost at scale

The cryptography runs on people's devices, so it adds no service.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 27, none on luggage | $0 | None | 4 to 6 sessions: the spec, test vectors and `luggage_seal` |
| 5x | 135 | $0 | None | A session when a suite is added or a crate is replaced |
| 100x | 2,700 | $0 | None | The same, plus a yearly review of the suite against new standards |

A paid outside review (tens of thousands of dollars, as an estimate) is
not planned: Jim chose the free public review, at $0.

## Questions for Jim

1. Accept suite 1 at the X-Wing level? **Answered (Jim, 2026-12-08): the
   highest level possible without building our own, with a todo to move
   higher as soon as possible** ($0). See point 9.
2. Pay for an outside review before real data? **Answered (Jim,
   2026-12-08): no, free review only** ($0): a public review call plus
   the bug bounty, as the plan's question 1 sets out.
