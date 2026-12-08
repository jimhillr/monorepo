# Luggage: prior art

What others have built or published for each of luggage's three
requirements, where each falls short for us, and what we reuse. It backs
the [technical plan](plans/2026-12-architecture.md) and the three
[decisions](decisions/). Written 2026-12-07.

**How far to trust this page.** The "Checked" column says `2026-12-07`
where a fact was looked up that day (links under [Sources](#sources)) and
`recalled` where it is from general knowledge and was not re-read. The
agent sandbox could not reach the IETF datatracker or Cloudflare's docs,
so draft and price details come from search results and should be
re-read before anything is built on them. Recalled rows are good enough
to choose a direction, not to cite.

## The short version

1. **Nobody has all three.** Portability projects move copies between
   vendors that can read them. Encrypted storage hides data from one
   vendor and ties it to that vendor. Personal data stores let a person
   pick a host that can still read everything. Usage-control research has
   the sharing ideas and almost no adoption.
2. **Each piece exists and is well understood.** Encrypted repositories
   on dumb storage (restic, Tahoe-LAFS), standard hybrid post-quantum
   sealing (HPKE with X-Wing, as `age` now ships), salted-hash selective
   disclosure (SD-JWT), policy languages (ODRL), consent records
   (ISO/IEC TS 27560) and policy-gated key release (sticky policies,
   OpenTDF). Luggage is mostly assembly, which is the safe way to do
   cryptography.
3. **The clever cryptography doesn't fit yet.** Proxy re-encryption and
   attribute-based encryption have no practical post-quantum form, and
   searchable encryption leaks to exactly the party we don't trust.
4. **Everyone who tried usage control met the same wall:** after
   decryption, enforcement is the recipient's goodwill, a contract, or
   hardware the recipient controls. The honest systems say so.
5. **Adoption, not technology, sank the personal data stores.** They
   launched empty and asked companies to integrate first. Luggage starts
   with our own products' data.

## 1. Moving between vendors

| Prior art | What it is | What it gets right | Where it falls short for us | Reuse | Checked |
| --- | --- | --- | --- | --- | --- |
| **GDPR Article 20** (right to data portability) | EU law: a person can get data they "provided" in a structured, commonly used, machine-readable format, and have it sent to another controller where feasible | Makes exports exist at all | Covers only provided data under consent or contract, narrower than the access right; no common formats; a one-off copy, not ongoing | The exports are luggage's import path (LUGG-005) | 2026-12-07 |
| **EU Data Act** | Applies from 2025-09-12; lets customers switch between data processing services and bans switching charges, egress included, from 2027-01-12 | Makes vendors let data out cheaply | About cloud services generally; says nothing about format or keys | Lowers the cost of LUGG-001 for EU lockers | 2026-12-07 (law-firm summary, not the text) |
| **Data Transfer Project / Data Transfer Initiative** | Open-source adapters (Google, Meta, Microsoft, Apple and others) that move photos, contacts and so on directly between services, now run by the non-profit DTI, which added a Data Trust Registry of vetted recipients (announced 2025-10, out of pilot 2026-04) and an export schema for AI conversations | Common data models per kind of data; a registry answering "is this recipient who it says it is?" | Vendor to vendor, both able to read; the person is not a party that holds anything; Java | Its data models as a source for cube definitions; the trust registry idea for LUGG-207 | 2026-12-07 |
| **Solid pods** (Tim Berners-Lee; Inrupt's Enterprise Solid Server) | A person picks a pod host; apps read and write the pod over a web protocol with access rules (WAC or ACP) | Separates apps from storage; the person picks the host; real standards work | The pod host reads everything and enforces the rules, so it is a trusted vendor; data is Linked Data, which raised the bar for app makers; two competing access-control models still unsettled in 2026; few apps | The split of app from storage; the lesson to keep the data model plain (JSON with schemas) and not to need a smart host | 2026-12-07 for the WAC and ACP state; the rest recalled |
| **remoteStorage, Dataswift HAT, Mydex, digi.me, MyData** | Earlier personal data stores and the principles behind them | Same separation; consent records | Host-trusted, and each launched without data or apps | The adoption lesson | recalled |
| **AT Protocol** (Bluesky) | A person's records live in a signed repository that can move between hosts while keeping its identity | Proves "one click to move hosts" works when the repository is signed by the person and the host is replaceable | The data is public by design; no confidentiality | The signed, host-independent repository shape | recalled |
| **rclone, Syncthing** | Tools that copy and sync files across dozens of storage vendors or between a person's machines | The adapter list luggage needs already exists; shows that copying immutable files is a solved problem | Files, not typed data; no sharing model | A closet of immutable objects can be mirrored by plain tools, luggage's own or rclone | recalled |
| **Local-first software** (Ink & Switch; Automerge) | Data lives on the device and merges without a central server | Offline first, no server logic, merge rules on the client | Not about vendors or sharing with companies | The merge model for a closet written by several devices | recalled |

## 2. Storage vendors that see nothing

| Prior art | What it is | What it gets right | Where it falls short for us | Reuse | Checked |
| --- | --- | --- | --- | --- | --- |
| **restic, BorgBackup, Kopia** | Backup tools: sealed, deduplicated chunks packed into larger files, an index and snapshots, on any dumb store | Exactly "vendor only stores": random names, packs that hide item sizes, integrity checks, many backends, years of use | Whole-repository keys; no field-level access; single-user | The repository layout: packs, index, immutable objects, two-step deletion | recalled |
| **Tahoe-LAFS** | "Least-authority" storage: sealed and split across providers; access is by capability strings | The original "provider-independent security": providers can't read or undetectably change data; separate read and write capabilities | Complex to run; no typed data; no time-limited sharing | Capability thinking: holding a key is the permission | recalled |
| **Cryptree** (Wuala), **Peergos** | Key trees over an untrusted store so a folder's key opens what is under it and nothing else | Scoped access without a trusted server | Giving out a stored key is permanent until everything under it is re-sealed | The per-definition key partition for apps on the device (LUGG-301); the warning against giving stored keys to recipients | recalled |
| **Cryptomator, rclone crypt, Proton Drive, Tresorit** | Client-side encryption over consumer drives, or sold as a drive | Shows ordinary people will use sealed storage on Google Drive or Dropbox | Files only; the sold ones are one vendor again | Consumer drives as lockers | recalled |
| **age** | A small, well-reviewed file sealing tool and format. v1.3.0 added native post-quantum recipients, "based on HPKE with a hybrid ML-KEM-768 KEM" (recipient type `mlkem768x25519`, strings starting `age1pq1`), and v1.4.0 (2026-12-01) is "post-quantum by default" | A conservative, deployed design for sealing to public keys, with the same hybrid we want; already the repo's choice for backups (vendor register row 13) | Whole files; no signing; no field structure | The same sealing construction, and `age` itself for the recovery kit and plain exports | 2026-12-07 |
| **HPKE** (RFC 9180) with **X-Wing** | The standard way to seal to a public key; X-Wing is the hybrid of X25519 and ML-KEM-768 designed to slot into it, at draft 11 (2026-09) and not yet an RFC | Standard, analysed, small, implemented in Rust (RustCrypto `x-wing`, a release candidate; `libcrux` exposes an earlier draft) | X-Wing is still a draft; Rust post-quantum crates were unaudited as of a 2025-07 review, though `libcrux`'s ML-KEM is formally verified | Luggage's sealing step ([decision 0003](decisions/0003-cryptographic-suite.md)) | 2026-12-07 (from search results; datatracker unreachable) |
| **MLS** (RFC 9420), **Keyhive and Beelay** (Ink & Switch) | Group key agreement for messaging; Keyhive adapts it for local-first documents with capabilities and a sync server that sees only ciphertext | Efficient key rotation when a device leaves; a Rust codebase (Apache-2.0) | Keyhive is alpha; both are aimed at groups of peers, not a person and their vendors | Watch Keyhive for the device-group part; don't depend on it yet | 2026-12-07 for Keyhive's state |
| **Searchable and queryable encryption** (SSE; MongoDB Queryable Encryption, AWS Database Encryption SDK, Acra) | Lets a server search or filter ciphertext, or seals chosen database fields in the client | Field-level sealing in the client is normal practice | Search on the server leaks access and result patterns, and published attacks rebuild queries and data from that leakage; it needs a smart server | Field-level sealing, yes. Server-side search, no: luggage searches on the device | recalled |
| **Vanish, Ephemerizer** | Research on data that "self-destructs" by letting keys expire, either scattered in a peer-to-peer network (Vanish) or held by a service that deletes them on a date (Ephemerizer) | Expiry by key destruction is the right mechanism | Vanish was broken by an attack on its network; both protect only data nobody has opened yet | Key destruction for deletion (LUGG-302) and the gatekeeper's half-key for expiry (LUGG-202) | recalled |

## 3. Sharing by the field, for a time, on terms

| Prior art | What it is | What it gets right | Where it falls short for us | Reuse | Checked |
| --- | --- | --- | --- | --- | --- |
| **Sticky policies** (Karjoth, Schunter and Waidner, 2002; Pearson and Casassa Mont, "Sticky Policies: An Approach for Managing Privacy across Multiple Parties", 2011) | A machine-readable policy travels with sealed data; a trusted authority releases the key only once the recipient agrees to the policy | This is Jim's third requirement, published. It says outright that technology stops at key release and audit takes over | The trusted authority could read the data in the original design; little uptake | The whole pattern, with the authority reduced to a gatekeeper that holds half a key and can open nothing | 2026-12-07 |
| **OpenTDF / Trusted Data Format** | Data-centric security: a manifest with the policy is bound to the sealed payload, and a key access service releases the key after checking the policy | A deployed sticky-policy system with an open format | Built for organisations with one policy authority; classical keys | The manifest bound to the payload by hash | recalled |
| **Usage control** (UCON; International Data Spaces, Gaia-X, the Eclipse Dataspace Connector) | Industry "data spaces" where connectors swap data under ODRL policies | A working policy vocabulary and a contract step before transfer | A survey of connectors notes that usage control can be enforced only by mechanisms on the consumer's side; heavy, business to business | ODRL as the machine-readable half of the terms | 2026-12-07 |
| **ODRL 2.2** (W3C), **Data Privacy Vocabulary**, **ISO/IEC TS 27560:2023** consent records | A policy language for permissions, bans and duties; a vocabulary of purposes; a standard structure for a consent record and receipt | Standard words for "may use for X until Y, must delete after", and a record format a regulator recognises | ODRL leaves time, place and count conditions loosely specified; none of it enforces anything | The terms' machine-readable form and the receipt's structure | 2026-12-07 |
| **Creative Commons licences** | Each licence is a legal text, a plain summary and a machine-readable tag, all naming the same version | Shows how standard, versioned, three-layer terms get adopted widely | Copyright, not personal data | The three layers and the idea of a few standard terms that nobody negotiates | recalled |
| **SD-JWT** (RFC 9901, 2025-11), **mdoc** (ISO/IEC 18013-5), **BBS signatures** | Signed data where each field is replaced by a salted hash, so the holder can reveal some fields and the receiver can still check the signature | A standard, simple way to reveal part of a signed record and prove it is genuine | SD-JWT signs with classical algorithms by default; BBS is not post-quantum and unlinkability is not our main need | Salted per-field hashes in the tag, so a bag with some fields can be checked against the owner's or an issuer's signature | 2026-12-07 for SD-JWT |
| **Proxy re-encryption** (Umbral; `umbral-pre` 0.11 in Rust) | A proxy turns ciphertext for the owner into ciphertext for a recipient without being able to read it, so the owner need not be online | Fits "vendors only store" on paper | Elliptic-curve only. A 2024 paper states no post-quantum scheme is secure against adaptive chosen-ciphertext attacks, and a 2025 talk proposes one with only bounded security. It also needs a smart proxy | Not now. Revisit when a post-quantum scheme is standard ([decision 0002](decisions/0002-sharing-by-sealed-bags.md)) | 2026-12-07 |
| **Attribute-based encryption** | Keys or ciphertexts carry attributes, and a policy decides who can open | Fine-grained access in the cryptography itself | Pairing-based, so not post-quantum; a key authority that can open everything; revocation is hard | Not now | recalled |
| **Capability tokens** (macaroons, UCAN, ZCAP) and **OAuth, UMA, GNAP** | Tokens that grant narrowed, expiring access to an API | Narrowing and expiry are routine | They gate a server that can read the data. With no such server, a token has nothing to gate | The grant's shape (who, what, until when, narrowed from a wider grant) | recalled |
| **Open banking consent** (PSD2 in the EU, FDX in the US) | A person lets a third party read named account data for a purpose, with consent that lapses and must be renewed | Proof that ordinary people accept and use time-limited, scoped consent | The bank is the trusted server | The consent screen's shape, and periodic re-consent for long grants | recalled |
| **Confidential computing** (hardware enclaves with remote attestation), **data clean rooms** | The recipient runs its processing inside hardware that proves which code is running | The only technical way to say anything about what happens after decryption | Trust moves to the chip maker; a history of side-channel breaks; few services will re-build for it; proving deletion is still an open problem, and classically a server can always keep a secret copy | A later, optional "attested recipient" level (LUGG-209's stronger sibling) | 2026-12-07 for the deletion limit |
| **Email aliases and canary values** (Apple's Hide My Email, SimpleLogin) | A unique address per recipient, so mail can be cut off and leaks traced | Cheap, already understood by users, and it makes a breach of terms visible | Works only for fields that can be aliased | LUGG-208 | recalled |
| **DRM** | Technical limits on copying media | None for us | Fails the same way: whatever a person or program can read, it can copy | The lesson, stated on every consent screen | recalled |

## 4. Owning digital things

Added 2026-12-08 for the final stage
([plan section 12](plans/2026-12-architecture.md#12-owned-things-deeds-final-stage-a-sketch)).

| Prior art | What it is | What it gets right | Where it falls short for us | Reuse | Checked |
| --- | --- | --- | --- | --- | --- |
| **Stores that sell files without locks** (Bandcamp, GOG, most music download stores since about 2009, some e-book publishers) | The buyer downloads an ordinary file that any player opens | It is ownership in practice, and it has been commercially viable for independent music and older games for years | Nothing proves the purchase once the file leaves the store: no signed record, and a lost file needs the store's account to fetch again | The model for the work itself: a plain file in an open format | recalled |
| **W3C Verifiable Credentials Data Model 2.0** and **Data Integrity** | A standard shape for a signed claim by an issuer about a subject, checkable by anyone. A W3C Recommendation since 2025 | Exactly "a seller signs that this holder bought this"; wallets and verifiers exist | The recommended signature suites (EdDSA, ECDSA) are classical; quantum-safe suites are only a Community Group report (v0.3, 2026-04) | The deed's shape, with our own hybrid proof until a standard post-quantum suite exists | 2026-12-08 |
| **Signed receipts** (ISO/IEC TS 27560 consent receipts, already in section 3; software licence files signed by a vendor key) | A record signed by one party that the other keeps | Offline checking with one public key; decades of practice in software licensing | Licence files are usually tied to a machine or an account server | The deed is a receipt for a purchase, using the receipt machinery of phase 4 | recalled |
| **Readium LCP** (ISO/IEC 23078-2:2024) | An open, royalty-free protection scheme for e-books: a licence document travels with the book, and any certified reading app opens it with the reader's passphrase | The licence is a portable document, not a row in a store; many reading apps support it; no account server needed to read | Still copy protection: apps must be certified to get the keys, so player choice is limited to approved players | The idea of a licence document that travels with the work, without the certified-player gate | 2026-12-08 |
| **UltraViolet** (closed 2019) and **Movies Anywhere** | A shared rights locker: a film bought at one store plays at the others | Proof that buyers want the purchase separate from the store, and that stores will honour each other's sales | The locker is one more central server. When UltraViolet shut, the rights depended on which stores had been linked | A deed any store can check with no central locker | recalled |
| **Platform copy protection** (FairPlay, Widevine, PlayReady, Kindle, console stores) | Keys locked in hardware or a vendor's player; the licence server decides what plays | Rights holders trust it | The licence and the player are one product, which is the problem Jim names; purchases have been withdrawn when stores closed or lost rights | Nothing. The lesson is the row "DRM" in section 3 | recalled |
| **NFTs and "tokenised" media** | A token on a public ledger said to stand for a work | Transfer without the seller's server; a public record of who holds what | A token points at a work and conveys no rights by itself; public ledgers expose every purchase; fees; most projects collapsed | Only the need they tried to meet: transfer needs a log both sides trust. A signed log does it without a ledger | recalled |
| **Token-gated content** (Unlock Protocol, Lit Protocol) and **securities held as book entries** (ETF shares at a central depository) | An ownership record in a ledger; for Lit, a network of nodes that releases a content key to whoever the ledger says holds the token | One owner, clean transfer, and key release that outlives the seller | The key still reaches the holder's device, and nothing controls it after; public ledgers show holdings | The transfer log, and a network release as a possible extra kind ([design thinking](plans/2026-12-digital-ownership.md#what-etfs-and-tokens-show)) | 2026-12-08 |
| **Resale and the law** (Capitol Records v. ReDigi, 2nd Cir. 2018; Tom Kabinet, CJEU 2019; UsedSoft v. Oracle, CJEU 2012) | Court rulings on reselling downloads | UsedSoft allowed resale of a software licence when the seller's copy is made unusable | ReDigi and Tom Kabinet held that reselling a downloaded music file or e-book is not covered by the rule that lets people resell physical copies | A deed transfers only where its own terms allow it; phase 8 checks the law again before building transfer | 2026-12-08 for ReDigi; the rest recalled |
| **California AB 2426** (in force 2025-01-01) | Sellers of digital goods may not say "buy" or "purchase" for a revocable licence without a clear disclosure. Goods provided for permanent offline use are outside it | A legal line between a licence and a thing you keep, drawn where this design draws it | One state; disclosure only | The test for calling something a deed: permanent, offline, not revocable | 2026-12-08 |
| **C2PA content credentials** | Signed statements about where a media file came from, bound to the file by hash | Binding a signed claim to exact bytes, with wide tool support | About origin and edits, not about who bought a copy | Naming the work by the hashes of its files | recalled |

## What we reuse, in one list

- **Repository layout:** restic and Kopia's packs, index and immutable
  objects; AT Protocol's signed, host-independent repository.
- **Sealing:** HPKE with X-Wing, the construction `age` ships; `age`
  itself for the recovery kit and exports.
- **Scoped keys on the device:** Cryptree's idea of a key per subtree.
- **Selective disclosure:** SD-JWT's salted hashes.
- **Sharing:** the sticky-policy pattern, with OpenTDF's bound manifest
  and a gatekeeper that holds only half a key.
- **Terms and receipts:** ODRL, the Data Privacy Vocabulary, ISO/IEC TS
  27560, in Creative Commons' three layers.
- **Recipient identity:** keys published at the recipient's own web
  address, and later a registry like DTI's.
- **Data shapes:** existing vocabularies (vCard, iCalendar, schema.org,
  the Data Transfer Project's models) written as JSON Schema.
- **Leak tracing:** per-recipient aliases.

And what we leave on the shelf: proxy re-encryption, attribute-based
encryption, server-side searchable encryption, Linked Data as the base
format, any host that enforces access rules, and any claim that deletion
is technically guaranteed.

## Sources

Looked up 2026-12-07:

- Solid access control (WAC and ACP) in 2026:
  [public-solid list, April 2026](https://lists.w3.org/Archives/Public/public-solid/2026Apr/0027.html),
  [Inrupt on ACP](https://forum.solidproject.org/t/the-latest-addition-to-inrupts-javascript-libraries-universal-access-control-apis/4104).
- Post-quantum proxy re-encryption:
  [IACR ePrint 2024/1977](https://eprint.iacr.org/2024/1977),
  [SAC 2025 slides](https://www.sacworkshop.org/SAC25/slides/Sato.pdf);
  Umbral in Rust: [umbral-pre on docs.rs](https://docs.rs/crate/umbral-pre/latest).
- Post-quantum HPKE, with MLKEM1024-P384 (looked up 2026-12-08, from
  search results): [draft-ietf-hpke-pq](https://datatracker.ietf.org/doc/html/draft-ietf-hpke-pq-05),
  [concrete hybrid KEMs](https://datatracker.ietf.org/doc/html/draft-irtf-cfrg-concrete-hybrid-kems).
- Owning digital things (looked up 2026-12-08, from search results):
  [Verifiable Credentials 2.0 is a W3C Recommendation](https://www.w3.org/news/2025/the-verifiable-credentials-2-0-family-of-specifications-is-now-a-w3c-recommendation),
  [Quantum-Safe Cryptosuites v0.3](https://www.w3.org/community/reports/credentials/CG-FINAL-di-quantum-safe-20260422/),
  [Readium LCP](https://readium.org/lcp-specs),
  [Capitol Records v. ReDigi](https://law.justia.com/cases/federal/appellate-courts/ca2/16-2321/16-2321-2018-12-12.html),
  [AB 2426](https://www.gtlaw.com/en/insights/2024/12/ab-2426-new-california-law-requires-clear-licensing-disclosures-for-digital-goods).
- X-Wing: [draft-connolly-cfrg-xwing-kem](https://datatracker.ietf.org/doc/draft-connolly-cfrg-xwing-kem/)
  (draft 11, September 2026, per search results);
  [RustCrypto x-wing](https://docs.rs/x-wing/0.1.0-rc.0/src/x_wing/lib.rs.html),
  [libcrux-kem](https://docs.rs/libcrux-kem).
- age releases:
  [github.com/FiloSottile/age/releases](https://github.com/FiloSottile/age/releases).
- Rust post-quantum crates, audit state (July 2025):
  [Project Eleven review](https://www.projecteleven.com/blog/the-state-of-post-quantum-cryptography-in-rust-the-belt-is-vacant).
- SD-JWT: [RFC 9901](https://www.rfc-editor.org/rfc/rfc9901).
- Data Transfer Initiative:
  [Data Trust Registry announced](https://dtinit.org/blog/2025/10/07/announcing-data-trust-registry),
  [out of pilot](https://dtinit.org/blog/2026/04/28/dtr-now-post-pilot).
- Sticky policies: Pearson and Casassa Mont, *Computer*, 2011
  ([copy hosted by FPF](https://fpf.org/wp-content/uploads/2021/05/Sticky-Policies-An-Approach-for-Privacy-Management-across-Multiple-Parties.pdf)).
- Usage control in data spaces:
  [A Survey of Dataspace Connector Implementations](https://arxiv.org/pdf/2309.11282),
  [Policy Patterns for Usage Control in Data Spaces](https://arxiv.org/pdf/2309.11289).
- Consent records:
  [ISO/IEC TS 27560:2023 with DPV](https://w3id.org/dpv/guides/consent-27560).
- Keyhive: [lab notebook](https://www.inkandswitch.com/keyhive/notebook/).
- Proving deletion: [Proving Erasure](https://arxiv.org/abs/1902.06656),
  [Forcing the Cloud to Forget](https://www.ieee-security.org/TC/SP2015/posters/paper_54.pdf).
- EU Data Act switching rules:
  [DLA Piper, July 2025](https://www.dlapiper.com/en-ca/insights/publications/2025/07/understanding-switching-termination-rights-under-the-data-act).
- GDPR Article 20:
  [text](https://www.legislation.gov.uk/eur/2016/679/article/20/data.html),
  [IAPP on its scope](https://iapp.org/news/a/data-portability-in-the-eu-an-obscure-data-subject-right).

Everything marked `recalled` has no link on purpose: it was not re-read,
and a link would suggest it had been.
