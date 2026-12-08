# Plan: luggage architecture

Started 2026-12-07 from Jim's ask in the project thread, quoted in full in
the [product definition](../product.md). In short:

> The main goal is to invert end users dependence on a single vendor. ...
> I want it to be one click to move your data from one vendor to another,
> sync to two vendors or even sync to a homelab and only to vendors as a
> backup. ... The second requirement is zero trust with vendors. They are
> just a storage solution ... Finally ... share our data for a limited
> time with some companies that have a SaaS ... field level decryption
> where a user provides only what they are permitting for the saas which
> expires. ... the payload should include legal bindings ...

Status: **proposed**, waiting on Jim. Jim asked for the design
now, and on 2026-12-08 took luggage off hold for phases 0 and 1 only, at
low priority ([question 7](#questions-for-jim)). The choices are in four decision records:
[0001](../decisions/0001-sealed-closet-on-dumb-lockers.md) (where data and
keys live), [0002](../decisions/0002-sharing-by-sealed-bags.md) (how
sharing works), [0003](../decisions/0003-cryptographic-suite.md) (the
cryptography) and
[0004](../decisions/0004-queries-and-exposure-levels.md) (queries and
what a store may see). The work is issue files with `epic: Architecture / ...` in
[luggage/issues/](../../issues/).

It builds on, and doesn't repeat:

- the [product definition](../product.md) and
  [requirements](../requirements.md) (the LUG ids used below);
- the [prior art survey](../prior-art.md): what exists, and what we reuse;
- the [threat model](../threat.md): who can attack what, and what is left;
- [user trust](../../../standards/docs/user-trust.md),
  [security rule 6](../../../standards/docs/security.md#rules)
  (post-quantum where feasible) and
  [risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md);
- [vendor redundancy](../../../reliability/docs/vendor-redundancy.md)
  (two SaaS seats and one self-hosted) and
  [planes](../../../standards/docs/planes.md);
- the [SQLite store issue](../../../reliability/issues/sqlite-store-port.md)
  from PR 1275, which is a plain storage layer for our own services'
  rows. It can sit under a luggage service as one backend. It carries none
  of luggage's promises.

Not legal advice. Not a finished cryptographic specification either: this
plan fixes the shape, and [phase 0](#phases) writes the byte-level format
that goes through a public review ([question 1](#questions-for-jim))
before any real person's data is sealed
with it.

## Summary

- **Seal on the device, store anywhere.** Every cube is sealed field by
  field on the person's device. A locker (a vendor bucket, a consumer
  drive, a disk at home) gets opaque, randomly named objects and is asked
  only to store, fetch, list and delete them.
- **A closet is a set of immutable objects**, like a backup repository.
  Mirroring is copying the objects a locker lacks, and moving is mirroring
  then switching. Nothing is re-sealed, because the keys were never the
  vendor's.
- **Keys stay with the person**, wrapped for each of their devices and for
  a recovery kit. Nobody else can open or reset a closet, us included.
- **Sharing is a new sealed bag, not a key to the closet.** The person's
  device builds a bag with only the granted fields, sealed for one
  recipient. The recipient needs a second half-key from a gatekeeper,
  which hands it over only after the recipient signs the terms, and only
  until the grant ends. The gatekeeper can open nothing.
- **Terms and receipts are part of the format.** A bag names its terms by
  hash, and acceptance, opening and deletion are signed records. A person
  can revoke any grant early, which also sends a signed demand to delete
  now.
- **Queries run on the device by default,** where SQL has all the data
  and nothing leaks. A store sees more only at explicit, opt-in levels
  that say what they leak.
- **Standard, hybrid post-quantum cryptography** put together
  conservatively: HPKE with the highest-level hybrid KEM we can pick up
  ready-made (MLKEM1024-P384, else X-Wing), ML-DSA with a classical
  signature, 256-bit
  symmetric keys. No proxy re-encryption, no attribute-based encryption,
  no searchable encryption.
- **One small service, the bellhop**, relays requests and plays
  gatekeeper. A person can run their own or use another.
- **Last stage, a sketch only: owned things.** A purchase is a signed
  **deed** in the closet that any player can check, so the licence and
  the player come apart ([section 12](#12-owned-things-deeds-final-stage-a-sketch)).
- **Technology stops at decryption.** The section below is the contract
  between this design and the truth.

## What technology can and can't enforce

Jim: "I understand once it is decrypted that it can be copied". This
table is the line, and every consent screen draws from it (LUGG-206).

| Promise | Enforced by | How |
| --- | --- | --- |
| A storage vendor can't read anything | Technology | Sealed on the device; the vendor never has a key |
| A store sees more than sealed objects | Only by the person's explicit choice | Opt-in exposure levels on a separate query store, each listing what it leaks ([section 11](#11-queries-and-performance)) |
| A storage vendor can't change or roll back data unnoticed | Technology | Authenticated sealing, signed and chained logs, a second locker to compare |
| A storage vendor keeps an object after "delete" | Technology makes it useless | The key is destroyed, so the kept copy can't be opened |
| A recipient gets only the granted fields | Technology | Nothing else is in the bag, and no closet key is |
| A recipient can't open a bag before signing the terms | Technology | The gatekeeper holds half the key until it has the signature |
| A recipient can't open a bag for the first time after the end date or after the grant is ended | Technology, if the gatekeeper is honest | The gatekeeper stops releasing its half |
| A recipient can't read what is written after the grant ends | Technology | No bag is made for it |
| Who received what, when, under which terms | Technology | Signed receipts held by the person |
| The person revokes a grant and demands deletion now, before the end date | Technology for the cut-off and the demand; **terms only** for the deleting | The gatekeeper stops at once, a signed deletion demand reaches the recipient, and the terms give it a fixed time to delete and confirm |
| A recipient deletes what it opened when the grant ends or is revoked | **Terms only** | Signed duty; a signed deletion receipt; nothing can check the disk |
| A recipient doesn't copy, pass on, or train on what it opened | **Terms only** | Signed duty; per-recipient markers make some leaks traceable |
| A recipient doesn't keep the opened key to re-read its own copy | **Terms only** | It already has the data |
| A recipient uses the data only for the stated purpose | **Terms only** | Signed duty, and the law where it applies |
| The recipient runs only code that deletes on time | Technology, later and only for recipients that opt in | Hardware attestation ([stronger modes](#stronger-modes-later)) |
| The recipient never has the data at all | Technology, where an answer is enough | Derived answers; running the recipient's logic on the person's device |

The rows marked "Terms only" are not weaknesses of this design. They are
true of every design, and the [survey](../prior-art.md) found no system
that honestly claims otherwise.

## Parties and what each is trusted for

The diagram shows who holds what: plain data and keys exist only on the
person's devices and, after a handover, the granted fields at a
recipient.

```mermaid
flowchart LR
    accTitle: Parties in luggage and what each can see
    accDescr: The person's devices hold keys and plain data. Lockers hold sealed objects only. The bellhop relays messages and holds half-keys that open nothing alone. A recipient gets a sealed bag and can open only the granted fields.
    subgraph person ["The person's devices"]
        app["Closet app and apps using trolley"]
        keys["Keys and plain data"]
    end
    subgraph lockers ["Lockers: store only"]
        la["Vendor A"]
        lb["Vendor B"]
        lh["Homelab"]
    end
    bell["Bellhop: relay and gatekeeper"]
    rec["Recipient's service"]
    app -->|"sealed objects"| la
    app -->|"sealed objects"| lb
    app -->|"sealed objects"| lh
    app -->|"grant, gatekeeper half-key"| bell
    app -->|"sealed bag"| rec
    rec -->|"signed terms"| bell
    bell -->|"half-key while the grant is live"| rec
```

| Party | Trusted for | Not trusted for |
| --- | --- | --- |
| The person's devices | Everything: they hold the keys | Being online, or not being lost |
| A locker | Keeping objects available, most of the time | Privacy, integrity, honest deletion, or being the only copy |
| The bellhop (ours, another's, or the person's own) | Being reachable, and stopping the release of half-keys on time | Reading anything; it has no key that opens data |
| An app on the device | The cube definitions the person approved for it | The rest of the closet |
| A recipient | Keeping its signed word | Anything technical after it has opened a bag |
| Us, as authors of the code | Shipping the code we publish | Being trusted blindly: builds are reproducible and signed |

## Layers

Each layer is a small crate with one job
([small files](../../../AGENTS.md)), and each depends only on the ones
above it in this list.

| Layer | Crate (working name) | Job |
| --- | --- | --- |
| Cube model | `luggage_cube` | Cube definitions (schemas), cubes, tags, field paths |
| Sealing | `luggage_seal` | Keys, the key hierarchy, sealing and opening fields, signatures |
| Locker port | `luggage_locker` | Store, fetch, list, delete; one adapter per kind of store |
| Closet | `luggage_closet` | The repository of immutable objects: packs, logs, index, merge, mirror, move, delete |
| Bags | `luggage_bag` | Grants, bags, half-keys, receipts |
| Terms | `luggage_terms` | The terms' machine-readable form, and consent records |
| Trolley | `trolley` | What an app calls: typed read and write on the device; open a bag in a recipient's service |
| Bellhop | `bellhop` | Relay and gatekeeper, as a library with a thin Worker or container around it |

This is the split [crates/README.md](../../crates/README.md) already asks
for. Everything from Sealing down to Bags must build for native targets
and for WebAssembly, since apps run in browsers and on phones.

## 1. Cubes, definitions and tags

A **cube** is one item of data in a public shape: a contact, a recipe, a
bank transaction. Its shape is a **cube definition**: a JSON Schema, as
the code already generates with `schemars`, plus a few luggage notes on
each field. A definition's id is the hash of its text, so it can't change
underneath data that uses it; a new version is a new id that names the one
it follows.

Per field, a definition can say:

- **Sensitivity** (ordinary, personal, special), used to warn on the
  consent screen.
- **Compartment:** fields sealed together because one is useless without
  the other (a street and a house number). The default is one compartment
  per top-level field.
- **Alias:** the field can be replaced by a per-recipient value (an email
  alias), for LUGG-208.
- **Answers:** derived values the field can give instead of itself ("is
  over 18"), for LUGG-209.

Definitions are plain JSON, not Linked Data: Solid's experience is that
RDF raised the bar for app makers. Where a shared vocabulary exists
(vCard, iCalendar, schema.org, the Data Transfer Project's models) a
definition maps to it. Every definition a closet uses is stored in the
closet too, so the data explains itself without any registry of ours
(LUGG-103).

A sealed cube has two parts, sealed under different keys:

- the **tag**: the "header data so we know what it is". Cube id,
  definition id, version counter, created and changed times, the list of
  compartments, and one salted hash per compartment;
- the **compartments**: the field values.

The salted hashes are SD-JWT's idea. A bag that carries some compartments
plus the tag lets a recipient check, against the signature covering the
tag, that each value it got is genuine and unaltered, without seeing the
others.

Nothing in a tag is visible to a locker. The only cleartext on a stored
object is a fixed marker, the format version and the suite id.

## 2. Sealing and keys

The diagram shows the key hierarchy: each level wraps the one below it,
and the two dashed arrows are the only keys that ever leave the person's
devices, both new and both narrow.

```mermaid
flowchart TD
    accTitle: Luggage key hierarchy
    accDescr: Device keys and a recovery kit wrap the closet root key. The root wraps generation keys. A generation key wraps one partition key per cube definition. A partition key wraps each cube's own key, from which tag and compartment keys are derived. Apps get partition keys. Recipients get only fresh bag keys.
    dev["Device keys, one set per device"]
    kit["Recovery kit"]
    root["Closet root key"]
    gen["Generation key"]
    part["Partition key, one per cube definition"]
    cube["Cube key, random, one per cube"]
    tag["Tag key"]
    comp["Compartment keys"]
    appk["App on the device: partition keys it was granted"]
    bag["Bag key: fresh, for one recipient"]
    dev --> root
    kit --> root
    root --> gen
    gen --> part
    part --> cube
    cube --> tag
    cube --> comp
    part -.-> appk
    comp -.->|"values re-sealed"| bag
```

- **Device keys.** Each device makes a sealing key pair and a signing key
  pair, both hybrid ([decision 0003](../decisions/0003-cryptographic-suite.md)),
  and keeps the private halves in the operating system's key store.
- **Closet root key.** Random, 256 bits. It is stored only wrapped: once
  for each device's sealing key and once for the recovery kit.
- **Generation keys.** The root wraps a current generation key. Removing a
  device, or erasing data for good, starts a new generation; the old
  generation key is destroyed on every device.
- **Partition keys.** One per cube definition, wrapped under the
  generation key. A partition key wraps the cube keys of that definition.
  This is the unit an app on the device is given (LUGG-301).
- **Cube keys.** Random, one per cube, kept in the closet's index, which
  is itself sealed under the partition keys. Random, not derived, so a
  single cube can be erased: remove its key from the index, start a new
  generation, destroy the old one, and no copy any locker kept can be
  opened (LUGG-302). The index is small, so this is cheap.
- **Tag and compartment keys.** Derived from the cube key, the
  compartment's path and the version counter, so every sealed part has its
  own key and a part's key is never reused.
- **Bag keys.** Fresh for each bag. See [sharing](#6-sharing-grants-bags-and-the-gatekeeper).

Signatures are not put on every cube: a hybrid post-quantum signature is
about 3.4 to 4.7 KB, far larger than most cubes. Devices sign the **log
segments** that list what they wrote, with each cube's tag hash in the
segment, so one signature covers many cubes.

## 3. The closet: a repository of immutable objects

A closet on a locker looks like a restic or Kopia repository: a flat set
of objects with random names, none ever changed in place.

| Object | Holds | Written |
| --- | --- | --- |
| **Pack** | Many sealed tags and compartments, padded to one of a few sizes | When a device has enough changes, or on a timer |
| **Log segment** | One device's signed, ordered list of changes (which cube, which version, where in which pack), with the hash of its previous segment | With each pack |
| **Index snapshot** | The sealed index: cube ids, definitions, cube keys, where the latest version is | Now and then, to save reading every log |
| **Keyring** | The root key wrapped for each device and the recovery kit; generation and partition keys wrapped | When devices or generations change |
| **Closet card** | Sealed list of lockers and devices | Rarely |

Why this shape:

- **Vendors need no logic** (LUGG-102). Every write is "store a new
  object". There is nothing to update, lock or query.
- **Mirroring is set difference** (LUGG-002). List both lockers, copy what
  is missing. Any device can do it, in any order, and be interrupted.
- **Moving is mirroring, then switching** (LUGG-001). No key or object
  changes, so it is as fast as the two vendors' networks.
- **Devices don't collide.** Each writes only its own log segments and
  packs. Merging happens on the device when it reads: per compartment,
  the latest change wins, ordered by a hybrid logical clock with the
  device id as tie-break. A definition can ask for a richer merge
  (Automerge) where that matters; that is later work.
- **Homelab first is a setting** (LUGG-003): which locker a device writes
  to first and waits for, and which get copies in the background.
- **Tampering shows** (LUGG-104). A changed object fails to open. Each
  device remembers the newest log head it has seen from every device, so
  a locker serving an older state is caught, and with two lockers the
  honest one supplies what the other withheld.
- **Sizes say little** (LUGG-105). Packs hide how many cubes there are and
  how big each is. Large files (photos, video) are split into chunks
  across packs.

Deleting objects a closet no longer needs (after a merge into a new index
snapshot, or an erasure) is the one step that needs care on a store with
no locks: an object is first listed as retired in a signed log entry, and
removed by any device only after a grace period, the two-step scheme
backup tools use.

**Search and queries** happen on the device, over a local index rebuilt
from the closet, and the index can be saved as a sealed object to save
other devices the work. A locker is never asked to search.
[Section 11](#11-queries-and-performance) covers performance, and the
explicit, opt-in levels at which a separate query store may see more.

## 4. Lockers

The port is four calls on opaque names: store, fetch, list, delete. A
conditional store ("only if absent") is used where a store offers it and
is never required.

| Adapter | Covers | Notes |
| --- | --- | --- |
| Folder | A disk, a NAS, a USB drive, a synced folder | The reference adapter and the test double |
| S3 API | Cloudflare R2, Backblaze B2, AWS S3, and self-hosted MinIO or Garage | One adapter for most vendors and most homelabs |
| WebDAV | Nextcloud, many NAS boxes | Homelab |
| Consumer drives | Google Drive, Dropbox, OneDrive, iCloud Drive | Storage people already pay for; each needs its own sign-in flow and rate limits |

The person signs in to each locker themselves, and the credentials stay
on their devices (sealed in the closet card for their other devices). We
never hold them. Credentials for a locker should be as narrow as the
vendor allows: one bucket or one app folder.

A **conformance suite** runs against every adapter: the four calls, large
objects, interrupted uploads, listing thousands of objects, and the
LUGG-101 check that nothing readable was stored.

## 5. Devices, recovery and updates

- **Adding a device:** an existing device shows a code; the new device
  scans it, the two check each other's keys over a short authenticated
  exchange, and the existing device wraps the root key for the new one.
- **Recovery kit:** made at setup, as a printable code. It wraps the root
  key under a key stretched from a high-entropy secret (Argon2id). The app
  asks the person to prove they still have it at setup and at long
  intervals (LUGG-303). Recovery by trusted contacts (split among friends)
  is later work.
- **Removing a device:** starts a new generation, so the removed device's
  copy of the old keys opens nothing written afterwards. What it had
  already synced, it had.
- **No reset by us.** A person who loses every device and the kit has
  lost the closet. This is the main hazard to users in the whole design,
  and the [threat model](../threat.md#the-person-loses-access) treats it
  as one.
- **Updates.** The code that holds the keys is the softest target: a bad
  update could send keys anywhere. Apps are native or installed builds,
  signed, and reproducible from the public source. A closet app delivered
  as a web page from our origin would let whoever controls that origin
  swap the code, which is at odds with "luggage is one of the vendors",
  so a web closet is not in the plan until that is solved (Jim,
  2026-12-08: installed apps only at first,
  [question 6](#questions-for-jim)).

## 6. Sharing: grants, bags and the gatekeeper

A recipient never gets a key that opens anything in a locker. The
person's device makes a new sealed object for that recipient alone.

**Grant.** The person's signed decision: the recipient (by its verified
keys), the cube definitions and compartments, which cubes (these ones, or
all matching a filter), the purpose, the start and end, how often the
data is refreshed, and the terms by hash.

**Bag.** Made on the person's device from a grant:

- a **manifest**, readable by the recipient before it opens anything:
  grant id, a sender id used only with this recipient (so two recipients
  can't match the same person by id), the definitions and compartment
  names, purpose, end date, the terms' hash and machine-readable form, and
  the gatekeeper's address;
- the granted compartments' values and their tags' salted hashes,
  re-sealed under a fresh **bag key**;
- the person's signature over all of it.

**Two half-keys.** The bag key is derived from two random halves. One is
sealed to the recipient's public key inside the bag. The other is given
to a **gatekeeper**, which releases it to the recipient only when all of
these hold: the recipient has signed an acceptance naming this grant and
these terms; the time is inside the grant's window; the grant has not
been ended; the count of releases is within the grant's limit. Each
release is logged and reported to the person as a receipt.

The sequence below is one handover, from request to deletion receipt.

```mermaid
sequenceDiagram
    accTitle: One handover from request to deletion receipt
    accDescr: A recipient asks for fields. The person approves on their device, which makes a bag and gives the gatekeeper a half-key. The recipient signs the terms to get the half-key, opens the bag, and at the end confirms deletion.
    participant R as Recipient
    participant B as Bellhop
    participant P as Person's device
    R->>B: Request: fields, purpose, time, signed with published keys
    B->>P: Request delivered
    P->>P: Person checks who is asking and approves
    P->>B: Grant record and gatekeeper half-key
    P->>R: Sealed bag, by way of the bellhop or directly
    R->>B: Signed acceptance of the terms for this grant
    B->>R: Half-key, if the grant is live
    B->>P: Receipt: accepted and released
    R->>R: Open bag, use for the purpose
    Note over R,P: Grant ends, or the person revokes it early
    P->>B: Revoke: stop releases, signed deletion demand
    B-->>R: No more releases, deletion demand delivered
    R->>B: Signed deletion receipt
    B->>P: Receipt: deletion confirmed, or overdue
```

What this buys, precisely:

- The gatekeeper can't open a bag: it has one half and, when it also
  relays the bag, ciphertext it has no way into.
- A recipient that never accepted the terms has nothing.
- A recipient that follows the protocol can't open a bag after the end.
  The recipient's library keeps the full key only in memory and asks again
  each time, so "follows the protocol" is the default path.
- A recipient that deliberately keeps the key or the plain data can. That
  is the "Terms only" row, and its signed acceptance is the evidence.
- A dishonest gatekeeper can refuse (the person sees no receipt and can
  use another) or release late (no worse than a dishonest recipient,
  since it needs the recipient's half too).

**Revoke and delete now.** A person can see every grant and end any of
them before its end date (LUGG-203, LUGG-210). Revoking does three
things at once:

1. The gatekeeper stops releasing the half-key, so nothing unopened can
   be opened and no refresh is made.
2. The person's device signs a **deletion demand** naming the grant, and
   the bellhop delivers it to the recipient, retrying until it is
   acknowledged.
3. A clock starts. The terms give the recipient a fixed time to delete
   everything it holds from that grant, backups and derived copies
   included, and to return a signed deletion receipt. Past that time the
   grant shows as overdue, with the signed acceptance and the demand as
   the person's evidence.

The recipient library handles the demand for a recipient that uses it:
it drops cached keys at once, calls the service's own delete hook, and
sends the receipt when the hook reports done. "Revoke everything" does
the same for every live grant. A demand can also be sent after a grant
has ended, to a recipient that never confirmed. As everywhere, the
cut-off is technical and the deleting is the recipient's signed word.

**Ongoing grants.** "Share my transactions for 90 days" means new bags as
data changes. The person's device makes them whenever it is online and
the grant is live. A person who wants refreshes while their phone is off
can run a **steward**: luggage's own agent on a machine they control,
holding only the partition keys the live grants need. We do not host
stewards, since a hosted steward would be a server holding the person's
keys.

**The other direction.** A service that makes data about a person (a
bank, a lab, one of our products' servers) seals new cubes to the
person's public sealing key and drops them at a locker's drop-off folder
or by way of the bellhop. The person's device files them into the closet.
This is how "apps get data from you, not the other way around" starts:
new data is born in the closet.

**Who is asking** (LUGG-207). A recipient publishes its keys and legal
name at a fixed path on its own web address, and requests are signed with
them. The consent screen shows the address and name. A registry of vetted
recipients, like the Data Transfer Initiative's, is later work; until
then, and by Jim's choice on 2026-12-08 until he decides otherwise, our
own products are the only recipients.

**Apps on the device** are not recipients. They get partition keys
through trolley and work on the person's device, so nothing is handed
over at all. This is the preferred way to build on luggage, and what our
own products should do wherever the work can happen on the device.

### Why not the cleverer cryptography

- **Giving the recipient keys to stored objects** (as Cryptree-style
  systems do) is permanent until everything is re-sealed, lets a recipient
  and a vendor together read the closet's past and future for those
  fields, and makes vendors serve recipients.
- **Proxy re-encryption** would let a vendor re-target ciphertext without
  the person online. There is no practical post-quantum scheme
  ([survey](../prior-art.md#3-sharing-by-the-field-for-a-time-on-terms)),
  and it needs a vendor that computes.
- **Attribute-based encryption** has the same post-quantum gap, plus an
  authority that can open everything.
- **A server that decrypts and applies access rules** is Solid's model,
  and that server is a trusted vendor.

Details and costs are in
[decision 0002](../decisions/0002-sharing-by-sealed-bags.md).

## 7. Terms and receipts

The terms are a short, standard, versioned licence for personal data
handed over in a bag, in three layers like a Creative Commons licence:

1. **Legal text**, written with a lawyer. Not written for now: Jim chose
   on 2026-12-08 to share only with our own products
   ([question 2](#questions-for-jim)), so this layer is each product's
   own privacy notice until outside recipients are wanted
   ([runbook](../../../standards/docs/runbooks/luggage-data-terms-legal-review.md), not open).
2. **A plain summary** shown on the consent screen and to the recipient's
   developers.
3. **A machine-readable policy** in the bag: an ODRL policy using the Data
   Privacy Vocabulary for purposes, with the grant's values filled in.

What they must say, at least: use only for the stated purpose; no copies
beyond what the purpose needs; no passing on, selling, or use for
training models; delete everything, derived copies and backups included,
by the end date, or within a fixed time of a deletion demand when the
person revokes early (the time is the lawyer's to set; we propose 72
hours, longer only for backups); confirm deletion with a signed receipt; tell the person of a breach; let the person end the
grant at any time; which law governs and what a breach costs. Whether the
recipient acts as a controller or a processor under the GDPR, how
consumer law treats terms proposed by a consumer's software, and whether
a breach amount holds up, are the lawyer's questions.

A bag names its terms by the hash of the exact legal text, so "the terms"
can never mean a later edit. A small set of standard terms (by purpose:
provide a service, verify something once, research) keeps recipients from
having to read new text each time.

**Receipts** follow ISO/IEC TS 27560's consent record: who, what, purpose,
when, until when, plus luggage's own events (accepted, released, revoked, deletion
demanded, deleted, overdue). Each is signed by whoever did the thing, and all
of them are stored as cubes in the person's closet, so the record of who
has their data is theirs and moves with them (LUGG-205).

**Markers.** For fields marked as aliasable, the bag carries a value
unique to the grant (LUGG-208). When that value turns up somewhere it
shouldn't, the receipt says whose it was.

## 8. Trolley: what apps call

- **On the person's device:** an app defines a Rust struct, derives its
  cube definition, and reads and writes cubes through trolley. Trolley
  asks the closet app for the partition keys once, with the person's
  approval, and never sees keys for other definitions.
- **In a recipient's service:** trolley verifies a bag's signature and
  terms, signs the acceptance, fetches the half-key, opens the bag in
  memory, hands the values to the caller with their end date attached,
  wipes keys after use, and sends the deletion receipt when the caller
  confirms deletion. It makes keeping the promise the easy path. It can't
  make it the only path.

## 9. The bellhop

The one service in the design, and it is small:

- **Relay:** carries requests to the person's devices (a push
  notification, as in the existing
  [login flow](../architecture/README.md)) and bags to recipients, all
  sealed end to end.
- **Gatekeeper:** holds half-keys and the state of grants, and releases
  or refuses.
- **Receipt log:** forwards signed receipts to the person.

What it sees: sender ids that differ per recipient, recipient ids, grant
times and sizes. Not names, not fields, not values. That is still a
record of who shares with whom, so it is kept only while a grant is live
and its receipts are undelivered, and the person can run their own
bellhop so that nobody else has even that.

What it stores is a few small rows per live grant, written at runtime, so
it needs a small database: the first hosted database luggage would need,
which under [files before databases](../../../AGENTS.md) needs its own
decision when phase 4 starts. The
[SQLite store port](../../../reliability/issues/sqlite-store-port.md)
fits.

Luggage is a product, so by [planes](../../../standards/docs/planes.md)
its bellhop is luggage's own service, at `luggage.jimhillr.com`. Our other
products use the trolley library on the person's device and never route
their requests through it. A person picks their bellhop the way they pick
a locker.

## 10. Bringing data in

Importers turn a vendor's export archive into cubes on the device
(LUGG-005). The first is whichever export has the most of Jim's own data;
each importer is its own small crate with test archives. The Data
Transfer Project's data models are the starting vocabulary.

## 11. Queries and performance

Jim, 2026-12-07: "We should talk about technical performance. SQL is
pretty performant because it has access to all the data. There might be
some tradeoffs there, but I think it might be okay to expose the keys of
data, just not the data itself so that we can build some SQL support or
something similar based on keys even if the data itself is encrypted
(there will be a ton of design trade-offs in this space, but we can't
sacrifice privacy without being explicit about it)."

We read "keys" as the identifying parts of a record (which cube, which
definition, field names, chosen index fields), not cryptographic keys.
The choice is recorded in
[decision 0004](../decisions/0004-queries-and-exposure-levels.md).

### Where SQL has all the data: the device

A database is fast because it sits next to plain data. In luggage the one
place that is true without giving anything up is the person's device. So
the default is:

- **A local SQLite index on each device,** built from the closet's tags
  and, for definitions that ask for it, chosen fields. It lives only on
  the device, inside the operating system's protected storage, and is
  rebuilt from the closet at any time.
- **Trolley gives apps real SQL over it:** typed queries, filters, joins
  and sorting on the cubes the app was granted.
- **Tags are sealed apart from content,** so building the index for a
  large closet means fetching tags, not photos.

This costs no privacy, and for one person's data it is fast: a closet is
thousands to a few million rows, which SQLite handles in milliseconds on
a phone. What it costs is the first sync on a new device (fetch and open
the tags) and storage on the device.

Rough sizes, to be measured in phase 1 and held as performance evals
([performance rules](../../../performance/docs/rules.md)); they are
estimates from general knowledge, not measurements:

| Step | Expected | What bounds it |
| --- | --- | --- |
| Sealing or opening on the device | Hundreds of MB a second per core | Never the bottleneck next to the network |
| Wrapping a key for a device or recipient (hybrid) | Under a millisecond, about 1.1 to 1.7 KB | Done once per device or bag, not per cube |
| Signing a log segment (hybrid) | About a millisecond, about 3.4 to 4.7 KB | Once per segment, not per cube |
| A query on the local index | Milliseconds | SQLite on the device |
| First sync of a new device | Seconds to minutes | Number of packs holding tags, and the locker's speed |
| Mirror or move | The two lockers' network speed | Nothing is re-sealed |

### Where it gets hard

The local index does not help when:

1. **A device can't hold the index:** a thin client, or a closet with tens
   of millions of small records.
2. **A service must query for the person while their devices are off:** a
   recipient that wants "transactions since March" without receiving
   everything, or a steward on a small machine.
3. **One of our products wants to query across its users.** That is
   analytics on personal data and is not a luggage feature: it needs each
   person's grant like any other recipient.

For 1 and 2 the store has to see something. The rule is Jim's: nothing is
exposed silently.

### Exposure levels

A cube definition names the highest level it permits, the person turns
it on per locker, and the app shows what that locker can then see
(LUGG-108). Level 0 is the default and the only level a plain locker
needs.

| Level | What the store sees | What it can do | What leaks |
| --- | --- | --- | --- |
| **0. Sealed** (default) | Random object names and padded packs | Store, fetch, list, delete | Total size and timing only |
| **1. Blind keys** | One row per cube, with keyed hashes of the cube id, definition and chosen index fields. The hashing key stays on the device | Fetch one cube, look up by exact match, join on equal keys | How many cubes of each (unnamed) kind, which rows share a value, how often each is read. Common values can be guessed from how often they appear |
| **2. Open keys** | As level 1, with real definition ids, field names, cube ids and change times in the clear. Values stay sealed | Filter by kind and time, fetch only some fields, plain SQL over the structure | What kinds of data a person has, how many and when they change. A medical definition's name says a lot |
| **3. Open index fields** | As level 2, plus the plain values of fields the definition marks as low-sensitivity (a date, a category) | Range queries and sorting on those fields | Those values, to that store, permanently |

Hard limits:

- A field marked personal or special never goes above level 1.
- No order-preserving or deterministic encryption of sensitive values
  dressed up as "encrypted search": published attacks recover data from
  it, and it would be a silent trade.
- Levels 1 to 3 are a second port, the **query store**, separate from the
  locker port. A query store is a SQLite-style database through the
  [SQLite store port](../../../reliability/issues/sqlite-store-port.md)
  (D1, libSQL, or SQLite at home). A person who wants one level-0 locker
  and nothing else never meets it.
- A query store at home, on the person's own machine, can run at any
  level at no privacy cost. That is the recommended way to get
  server-side SQL: the homelab holds the queryable copy, and vendors hold
  sealed backups.
- Turning a level off again rotates the hashing key and deletes the rows,
  but what a vendor already saw, it saw.

What we leave out for now: private information retrieval, oblivious
storage and homomorphic encryption. Each hides more, and each costs
orders of magnitude in speed or bandwidth.

## 12. Owned things: deeds (final stage, a sketch)

Jim, 2026-12-08: "One final requirement that is more of a stretch or a
final stage is to allow people to own digital things again. So when you
buy a song it's yours forever. You get choice of music player back
instead of the music license and the music player being linked. So some
design around how we sign licenses and allow them to be portable between
different 'content players' is a long term vision."

This is the last stage, after phases 0 to 7, and nothing in the earlier
phases waits for it. It is a sketch to keep the earlier phases from
closing the door, not a decision: phase 8 writes the decision record
(LUGG-401 to 407, [issue](../../issues/architecture-phase-8-deeds.md)).

### The idea

Today a bought song is a row in one store's database, readable only by
that store's player, for as long as the store and the account last. The
licence and the player are one product. Luggage already has the parts to
pull them apart: a closet the person holds, signatures a stranger can
check, and machine-readable terms.

- A **deed** (working name) is a signed statement by a seller: "the
  holder of this key bought this work, on these terms, for good". It is
  a cube like any other, so it is sealed, mirrored and moved with the
  closet, and outlives the seller.
- The **work** is the file itself (the song, the book, the film, the
  game), kept in the closet as sealed cubes, or fetched again from
  anywhere: by default it is one sealed file per release, the same for
  every buyer, so a copy from a friend, a mirror or another store opens
  with the person's own deed.
- A **player** is any app that reads the deed and the work through
  trolley. The player is the person's choice, and the seller has no say
  in it.

```mermaid
sequenceDiagram
    participant S as Seller
    participant C as Person's closet
    participant P as Any player
    S->>C: deed (signed) + the work, at purchase
    Note over C: sealed, mirrored, moved like any cube
    P->>C: ask for deeds of kind "music" (trolley)
    C->>P: deed + proof the closet holds its key + the work
    P->>P: check the seller's signature offline, then play
```

### What a deed holds

A deed follows the W3C Verifiable Credentials Data Model 2.0 in shape
(issuer, subject, claims, proof), so existing wallets and verifiers can
read it, and uses luggage's own suite for the proof, since the W3C's
recommended signature suites are classical only
([prior art](../prior-art.md#4-owning-digital-things)).

| Part | Holds |
| --- | --- |
| Issuer | The seller's name, web address and signing key, as for a recipient in section 6 |
| Holder | A public key made by the closet for this seller alone, so two sellers can't match the same person by key |
| Work | Standard identifiers (ISRC for a recording, ISBN for a book, and so on) and the hashes of the sealed files of the release, so the deed names exact bytes and any copy with those hashes is the right one |
| Work key | The release's key wrapped to the holder key, or only the holder half of it when the work is double sealed |
| Rights | An ODRL policy, as in section 7: play, keep private copies, change format, on any device and any player, with no end date. Whether it may be given, lent, sold or inherited is stated, never implied |
| Sale | Date, and a salted hash of the price and payment reference, so the person can prove the purchase without showing the price to every player |
| Kind | Open, sealed to the work, double sealed or sealed to the owner (see "Requiring a deed to use the work"), kept or transferable, and whether the copy is marked |
| Proof | The seller's hybrid signature (ML-DSA with a classical signature, [decision 0003](../decisions/0003-cryptographic-suite.md)), plus the seller's key history at the time of sale |

### How it stays the person's forever

"Forever" fails in four ways, and the design answers each:

1. **The seller closes.** The deed and the work are in the closet, and
   the seller's key history is archived with the deed, so a player
   checks the signature with no server at all. Nothing is ever fetched
   from the seller to play.
2. **The seller changes its mind.** A deed has no end date and players
   never ask the seller "is this still good?". The only withdrawal is a
   refund inside a short window that the deed itself states, shown as a
   signed receipt in the closet.
3. **The signature scheme breaks.** The closet's signed log records when
   the deed arrived. A deed logged before a scheme was broken stays
   good, and the closet can re-sign its log under a newer suite.
4. **The person loses the closet.** The same as any cube (LUGG-303):
   mirrors and the recovery kit. A seller that is still alive may issue
   the deed again, and the terms say whether it must.

### Portable between players

- The deed format, the work's packaging and the trolley calls are an
  open spec with test vectors, like the closet format (phase 0). A player
  needs no agreement with any seller and no key from us.
- A player asks trolley for deeds of the kinds it plays. The person
  approves that once, as for any app (LUGG-301). The player gets the
  deed, a proof that this closet holds the deed's key, and the work.
- A store that is not the seller may honour a deed too (a re-download,
  a better format, a stream). That is a business choice between stores.
  Luggage only makes the deed checkable by anyone.

### Requiring a deed to use the work

Jim, 2026-12-08: "without copy protection how can we require a deed to
use the content. Like does the deed contain a secret key that unencrypts
the content, and then we need to have copy protection on the deed, but
that goes against our backups strategy."

He has found the real knot. Three things are wanted, and only two can be
had together:

1. **Any player** can play the work.
2. **The person can back up and move** everything they own, with no
   seller's help.
3. **Nobody without a deed can ever play it**, whatever an owner does.

To hold (3) against an owner who wants to leak, the key that opens the
work must sit somewhere its owner can't copy it from. In practice that is hardware which answers
to the seller, and only players the seller approves are given it, so
(1) goes. A key that can't be copied also can't be backed up, so every
new device must ask the seller's server again, and (2) goes with it.
Every copy protection scheme in use picks (3) and gives up the other
two. Luggage picks (1) and (2), because they are what "yours forever"
and "your choice of player" mean. So a deed is required of everyone
except someone an owner chooses to leak to, and this plan doesn't
pretend otherwise.

What the deed can do is make the honest path easy and the dishonest one
deliberate. Jim then made the requirement sharper (2026-12-08):
"Copying a file should be allowed, but that file should be able to play
with SOME valid deed, not just the specific deed I own. So lets say
person A owns a deed for song A and person B also owns a deed for song
A. Person B loses their download of song A, then Person A can copy
theirs to Person B and Person B's deed should still open it. Maybe
deeds are tied to some metadata on the file or a hash or something."
That is the default below: the file is the same for everyone, and the
deed is what differs.

- **One sealed file per release, the same for every buyer.** The seller
  seals each release of a work (this recording, in this format) once,
  under one random **work key**. Every buyer gets the same bytes, named
  by their hash. The file can be copied, mirrored, posted and passed
  between people freely; it is useless without a deed.
- **Each deed carries the work key, or half of it, wrapped for its
  owner** (the half is "double sealing", below). A deed
  names the release by the hash of its sealed file and holds the work
  key sealed to the deed's holder key. So any copy of the file opens
  with any valid deed for that release: when B loses their download, A
  copies theirs across and B's own deed opens it. The hash in the deed
  also tells B the copy is the genuine file, unaltered, whoever it came
  from.
- **The deed is not the secret, so it needs no protection.** A deed is
  a signed statement that names a holder key. Copying it gains nothing:
  only the closet with the matching private key can unwrap the work key
  or prove ownership. That private key is an ordinary closet key, so it
  is backed up, mirrored and moved with the closet like everything
  else. This is how the backup clash goes away: the thing we protect is
  the person's own key, which their own backups are meant to carry.
- **The file never has to come from the seller again.** Friends, public
  mirrors and other stores can all hold the sealed file. A seller that
  closes takes nothing with it, and nobody needs an account to fetch a
  copy. The identical file also carries nothing about who bought it.
- **Players built to the spec** play a sealed work only with a deed
  that names its hash and a proof that the closet holds the deed's key.
- **Everything that needs a server really does require the deed.** A
  better format, updates to a game or an app, online play, giving,
  selling and leaving it to someone: each is a request a server answers
  only for a live proof of the holder key, checked against the transfer
  log. For works that are mostly a service, the deed is fully
  enforceable.

The price of one file for everyone is one key for everyone, and it is
stated here plainly:

- **With a single seal, any deed holder can take the work key out**,
  because it is in their own deed. Double sealing, below, keeps half of
  it from them. One buyer who publishes that key opens every copy of
  that release for everyone, deed or no deed, and it can't be taken
  back for files already out. A published plain copy does the same
  harm, so this is no worse than selling files without locks, but it is
  no better than that either against someone who sets out to leak.
- **A key per release limits the damage.** Each release, format and
  edition has its own work key, so a leaked key opens that one release,
  never a seller's catalogue. A seller can issue a new release under a
  new key and give existing owners deeds for it; the old file stays
  open to the leak.
- **A shared file can't be marked per buyer.** Marking each sold copy
  with the deed id (as LUGG-208 does for shared fields) needs a
  different file per buyer, and then A's copy is no use to B. A seller
  picks one or the other.
- **The work key is a secret between the seller and all buyers,** not
  the person's own secret. It is held in the deed, sealed in the closet
  like any cube.

#### Double sealing: keeping the work key from its holder

Jim, 2026-12-08: "the deed would be sealed from a deed holder, so a
dishonest deed holder can't release it. So some mechanism where a deed
is double sealed. like it can only be opened by the holder but also the
internals can only be opened by the owner of the song, so when you go
to play it in a player, the player would need your key and the songs
key".

Luggage already has this shape: a bag's key is in two halves, and the
second comes from a gatekeeper (section 6). Here the work key is split
the same way:

- The **holder half** is in the deed, wrapped to the holder's key.
- The **seller half** is never given to the holder. It reaches the
  player.
- The player joins the two in memory, plays, and forgets the result.

The hard fact is where the joining happens. The player runs on a device
the holder controls, so for a moment the whole key is on that device. A
holder who replaces or inspects the player can take it. So a double
seal can't make release impossible. What it changes is who has to
misbehave, and how hard that is. It depends on where the seller half
comes from:

| The seller half comes from | Offline play | If the seller closes | Player choice | What a dishonest holder must do | What else it costs |
| --- | --- | --- | --- | --- | --- |
| **A. Nowhere** (single seal, as above) | Yes | Nothing changes | Any player | Read the key out of their own deed | Nothing |
| **B. Signed players** (recommended) | Yes, once a player has enrolled | Enrolled players keep working; new players enroll through the other gatekeeper seats | Any player whose maker signs the open player terms. No seller's approval and no fee | Dig the key out of a player's code or memory, or sign the player terms under a name and break them | An enrolment service (the gatekeeper), and a leaked player key must be replaced for later releases |
| **C. A service, on every play** | No | Needs an escrow of several operators that outlives the seller | Any player | The same as B: capture the key while it plays | Every play is reported to a service, against LUGG-404, and it stops when the network does |
| **D. Hardware that proves which player runs** | Yes | Depends on the chip maker and the seller's approval list | Approved players only | Break the hardware | Backups need the seller. It is the copy protection this stage exists to remove |

**B is the recommendation**, and it is Jim's sketch made concrete:

- The seller seals each release's seller half to a **players' key**. A
  player's maker gets the players' key from a gatekeeper once it has
  signed the **player terms**: use the key only to play for a holder
  who presents a valid deed, never store or reveal a joined work key,
  never export a plain copy unless the deed allows it. This is the
  bag machinery again: signed terms, then a key
  ([decision 0002](../decisions/0002-sharing-by-sealed-bags.md)).
- Enrolment is open. Any maker who signs gets the key, so the choice of
  player stays with the person; the seller never picks players. It is
  per player app, not per person or per play, so nobody learns what
  anyone plays.
- The player keeps the players' key, so play works offline and after
  the seller is gone. The gatekeeper has the usual three seats, and the
  players' key is split between them so no one seat can hand it out or
  lose it.
- A holder now holds only half of what opens the work. With ordinary
  tools they can copy the file and their deed, and neither opens it for
  anyone else. Releasing the work takes pulling a key out of a player,
  or enrolling a player of their own under a signature and breaking the
  terms they signed, which is a traceable breach by a named party.
- **What is left, plainly:** a players' key lives in software, and
  software keys get dug out in time, as they were for film discs. When
  one is, the seller issues later releases under a new players' key;
  releases already out stay exposed to anyone who also holds a deed's
  half. A work key or plain copy that gets published still opens that
  release for everyone. Double sealing raises the effort and puts a
  name on the breach. It does not make a leak impossible, and only D
  claims to.

So a seller picks one of four kinds for each deed, and the deed says
which:

| Kind | The work is | A copied file | Fits |
| --- | --- | --- | --- |
| **Open** | A plain file, with the deed as proof of purchase | Plays anywhere | Sellers who already sell without locks |
| **Sealed to the work** | One sealed file per release, the same for everyone; each deed holds the whole work key wrapped for its owner (row A) | Opens with any valid deed for that release, in any player at all; a holder can read the work key out of their own deed | Sellers who want no enrolment step for players |
| **Double sealed** (the proposed default; Jim, 2026-12-08) | The same one file per release; each deed holds half the work key, and signed players hold the other half (row B) | Opens with any valid deed for that release, in any signed player; a holder alone can't release the key | Most sellers: copies travel freely, a deed is needed to play, and a leak takes real effort and a broken signature |
| **Sealed to the owner** | Sealed separately for each buyer, and can be marked with the deed id | Opens only with that owner's closet key, so one owner's copy is no use to another | Sellers who put a traceable copy above sharing between owners |

A fifth kind, **hardware-bound** (row D), where the key lives only in
chips that prove which player is running, is the only one that claims a
holder can never take the key out. It is not in this plan: it limits people to approved
players and breaks backups without the seller, which are the two things
this stage is for. If a seller ever insists on it, that is a separate
decision for Jim, stated on the deed as a lesser kind of ownership.

The remaining bullets are the plain consequences:

- **We don't build copy protection that fights the owner.** Sealing
  protects the work from people with no deed, which is what luggage does
  for all data.
- **A deed proves a purchase, opens any copy of the release and gates
  every service. It does not make a leak impossible.** An owner who
  publishes the work key or a plain copy breaks the deed's terms, as
  with a bag (section 6): the answer is the terms, not technology.
- **Sellers must choose this.** Many large rights holders won't.
  Independent music has sold plain files for years; that is where this
  starts.

### Giving, selling and inheriting

A deed that may change hands needs one thing a closet can't give alone:
proof that the old holder no longer holds it. Copies are free, so
"I gave it away" must be recorded somewhere both sides trust.

- Transfer is a signed handover from the old holder's key to the new
  holder's key, entered in an append-only **transfer log** kept by the
  seller, with the bellhop as a second seat and a self-hosted third
  ([seats](#seats)). The newest entry names the owner. No blockchain:
  a signed log with witnesses does this at no cost per transfer.
- A transfer makes players ask the log once in a while, which brings
  back a server. So a deed says which kind it is: **kept** (never
  checked, never transferable, the default) or **transferable** (checked
  against the log, can be given, sold or left in a will).
- Whether resale is allowed is the seller's term and the law's. Courts
  in the US and the EU have ruled that reselling a downloaded file is
  not covered by the rules that let people resell a disc or a paper
  book, so luggage transfers only what the deed's terms permit.
- Inheritance uses the closet's own recovery path: whoever the person
  gave a recovery kit to opens the closet and its kept deeds. The terms
  must say that is allowed.

### Not in this stage

Hardware-bound copy protection, a store of our own that sells other
people's work, proof that the seller really held the rights it sold (a
deed proves the seller's promise, not the chain behind it), and any
token on a public ledger.

## Stronger modes, later

- **Answers instead of data** (LUGG-209): the device computes the derived
  value and signs it.
- **Run their logic here:** a recipient ships a small sandboxed
  WebAssembly function, the person's device runs it on the data and
  returns only the result.
- **Attested recipients:** a recipient that runs inside hardware which
  proves what code it runs gets its half-key only for an approved build.
  This moves some "Terms only" rows towards "Technology", at the price of
  trusting the chip maker, and few services will do it.
- **Split gatekeepers:** the gatekeeper's half split across two or three
  operators, so one can't release late or refuse alone.

## The code that exists

The current crate (an Axum bellhop, cubes with JSON Schema, a SurrealDB
closet) predates this plan. Cubes, definitions and ids carry over. The
SurrealDB closet does not: SurrealDB is on Hold in the tech radar, and a
closet is now objects in a locker, with SQLite at most as a local cache
on the device. Phase 1 replaces it.

## Seats

By the [vendor rule](../../../reliability/docs/vendor-redundancy.md), each
outside dependency has two SaaS seats and one self-hosted, behind one
port. Luggage's whole purpose is that rule applied to a person's data.

| Dependency | Port | SaaS A | SaaS B | Self-hosted |
| --- | --- | --- | --- | --- |
| A person's lockers | The locker port (four calls) | Any S3-style bucket, such as Cloudflare R2 | A second vendor, or a consumer drive | A folder, NAS, MinIO or Garage at home |
| Bellhop compute | The service core with a thin adapter ([register row 3](../../../reliability/docs/vendors.md)) | Cloudflare Workers | As row 3 names | A container at home or on FluxCloud |
| Bellhop rows | The SQLite store port ([register row 4](../../../reliability/docs/vendors.md)) | Cloudflare D1 | As row 4 names | SQLite on our own or the person's node |
| Push delivery to devices | A "wake this device" call | Apple and Google push (no choice on phones) | Web Push | Polling |
| Deed transfer log (phase 8 only) | An append-only signed log: add an entry, read the newest | The seller's own log | The bellhop | A log the person or a seller runs at home |

Lockers are the person's choice. A locker they bring is their cost, so
it adds no vendor to our approved list. Our own paid locker (question 4)
sits on a store we pay for, R2 first, and gets its seats and its cost
decision with its [issue](../../issues/our-own-locker.md). The register gets its row when phase 2
builds the port
([issue](../../issues/architecture-phase-2-many-lockers.md)).

## Phases

Each phase is an issue file in [luggage/issues/](../../issues/), and
each ends with something that works alone. Phases 0 and 1 are cleared to build at low priority (Jim, 2026-12-08);
the rest wait until Jim says so.

| Phase | Builds | Done when |
| --- | --- | --- |
| 0. Format and review | The byte-level format and key hierarchy as a public spec with test vectors; the pure-Rust post-quantum crates approved by the risk domain; the public review of question 1 opened | The public review has run its 60 days and its findings are fixed or filed |
| 1. A sealed closet on one locker | `luggage_cube`, `luggage_seal`, `luggage_locker` (folder and S3), `luggage_closet`; a command-line closet tool; the stand-alone reader | LUGG-004, 101 to 103, 106, 107, 302 pass on test data |
| 2. Many lockers | Mirror, move, homelab first, rollback detection, the conformance suite, a consumer drive adapter | LUGG-001 to 003, 104, 105 pass; Jim's own data moves between two vendors and a homelab |
| 3. Devices and apps | Device joining, recovery kit, removal; trolley on the device; one of our products keeps its users' data in closets | LUGG-301, 303, 304 pass |
| 4. Bags | Grants, bags, half-keys, the bellhop, receipts, recipient identity, trolley for recipients, with one of our own services as the first recipient | LUGG-201 to 207 pass |
| 5. Terms | The terms for our own products: the machine-readable policy, the plain summary, standard purposes, markers, and each product's privacy notice committing to them. No lawyer and no outside recipients (question 2) | LUGG-204, 208 pass between a person and one of our products |
| 6. Imports | The first vendor export importer | LUGG-005 passes on Jim's own export |
| 7. Stronger modes | Answers, run-their-logic-here, attested recipients, split gatekeepers | LUGG-209 passes; the rest by decision |
| 8. Owned things (final stage, a sketch for now) | Its own decision record first; then the deed format, a seller signing tool, trolley calls for players, one of our own products selling or giving a deed, a reference player; the transfer log last | LUGG-401 to 404, 406 and 407 pass with a deed from one of our products opened in two unrelated players; LUGG-405 by decision |

Real people's data enters only after phase 0's public review and phase 3.
There are no outside recipients: bags go only to our own products until
Jim decides otherwise (question 2).

## Cost at scale

Luggage's cost follows people, not projects, so the table gives both.
"People" are active users of any product built on luggage. Storage in a
person's own locker is not our cost; that is the design's main cost
decision ([0001](../decisions/0001-sealed-closet-on-dumb-lockers.md)).
The bellhop is the only thing we run, and sync never touches it: assume
about 20 bellhop requests a person a day while they have live grants.

| Scale | Projects | People | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- | --- |
| Now | 27 (none use luggage) | 0 | $0: nothing is deployed | None | This design: 1 session. Phases 0 to 3: about 25 to 35 sessions. Phases 4 to 6: about 20 to 30 more |
| 5x | 135 (about 5 products on luggage) | about 1,000 | $0 for the bellhop: about 20,000 requests a day against Workers' 100,000 | Workers requests a day; D1's 100,000 rows written a day is next | About 1 session a month of upkeep, plus an importer or adapter now and then (2 to 3 sessions each) |
| 100x | 2,700 (about 100 products) | about 100,000 | About $20 to $30: 2 million requests a day is past the free plan, so Workers Paid ($5 plus about $0.30 a million requests past 10 million a month), which needs Jim's cost decision. Or people's own bellhops carry it | Workers free requests, passed at about 5,000 active people | A standing actor for the format and adapters, about 1 session a week |

Two one-off costs sit outside the table and outside the free-plan rule,
so both are [questions for Jim](#questions-for-jim):

- **A paid outside cryptographic review** would typically cost tens of
  thousands of dollars for a format and its Rust code (an estimate from
  general knowledge, not a quote). Jim chose the free public review
  instead (question 1), so this is $0 unless the revisit trigger there
  fires.
- **A lawyer for the terms** would cost a few thousand dollars upward
  (also an estimate). Jim chose our own products only (question 2), so
  this is $0 unless he later opens luggage to outside recipients.

Our own paid locker (question 4) is outside the table too, because its
price has to cover it: at R2's list price of about $0.015 a GB-month,
1,000 people with 5 GB each is about $75 a month and 100,000 is about
$7,500, before payment fees. R2 is at a budget of zero in the free-tier
rules today, so turning it on is part of that cost decision.

Owned things (phase 8, section 12) add no cost of ours while deeds are
the kept kind: the seller signs, the closet stores, the player checks
offline. Now and at 5x that is $0. At 100x a transfer log on the bellhop
is a few rows per transfer, inside the bellhop figure above. Claude Code
effort is about 10 to 15 sessions, and only after phase 5.

## Downsides

- **It is a lot to build well**, and cryptography done slightly wrong is
  worse than none, because people trust it. Hence the public review gate
  and the refusal to invent anything. The gate is free, not a paid
  review, by Jim's choice, so it leans harder on inventing nothing.
- **No reset.** Some people will lose their closet. Every mitigation
  (kit checks, a second device, trusted contacts later) is persuasion,
  not a guarantee.
- **Sharing needs the person's device online** to make a bag, or a
  steward they run. A phone that is off means stale data for the
  recipient. A hosted answer would break the first promise.
- **The bellhop sees who shares with whom**, in pseudonymous form, while
  a grant is live.
- **Vendors still see shape and timing:** an account, a total size, when
  it changes.
- **There are no lawyer-written terms.** By Jim's choice luggage shares
  only with our own products, under their privacy notices. The
  contractual half of the third promise therefore covers only us, and
  Jim's original case, an outside company's service, waits for a later
  decision and a lawyer.
- **Recipients must integrate.** A company has to use trolley and accept
  standard terms. Until the idea has pull, our own products are the only
  recipients. Solid and others stalled here.
- **Post-quantum pieces are young.** X-Wing is still a draft, and the
  pure-Rust post-quantum crates were unaudited at the last public review.
  The format carries a suite id so it can move.
- **Owned things depend on sellers, not on us.** A deed is worth what
  sellers and players make of it. Large rights holders sell licences
  tied to players on purpose, so this may stay small, and a deed can't
  stop an owner who sets out to leak the work or its key (section 12).
- **Field-level sealing costs bytes:** about 16 bytes of authentication
  per compartment, plus padding. Fine for records; packs keep it small.
- **Merging by "latest change wins" can drop a concurrent edit** to the
  same compartment. Acceptable for records; richer merges come later.

## Not doing

- Proxy re-encryption, attribute-based encryption, or searchable or
  order-preserving encryption of values on a server. The opt-in exposure
  levels of section 11 show a store keys in the open or hashed; they
  don't pretend to search sealed values.
- Any server, ours included, that holds a key which opens a closet.
- A hosted steward, or account reset. (A hosted locker is planned, by
  Jim's choice: it holds only sealed objects.)
- A blockchain or token for receipts. A signed log in the person's closet
  is enough.
- A web closet app, until its code delivery can be trusted.
- Shared or family closets, in this plan.
- Promising, anywhere, that a recipient is unable to keep a copy.
- Hardware-bound copy protection for owned works, or a deed on a public
  ledger
  (section 12).

## Questions for Jim

1. **Paid outside review before real data?** **Answered (Jim,
   2026-12-08): free review only.** The gate before real data is a
   **public review**, at $0: the format spec and test vectors are
   published; a call for review stays open for at least 60 days; luggage
   is in scope of our bug bounty
   ([risk decision 0001](../../../risk/docs/decisions/0001-bug-bounty-program.md));
   the stand-alone reader is written from the spec alone, as a second
   implementation checked against the same test vectors; the sealing code
   is fuzzed in CI; and every finding is fixed or filed. This proves less
   than a paid review (we had recommended one), and the threat model says
   so. Revisit a paid review before the first outside recipient, or when
   a product on luggage has revenue to pay for it.
2. **A lawyer for the terms?** **Answered (Jim, 2026-12-08): our own
   products only** ($0). Luggage hands bags only to our own products'
   services, each under its own published privacy notice, and no outside
   company can be a recipient. Bags still carry the machine-readable
   terms, end dates, deletion demands and receipts, so the mechanism is
   proven and our products are held to it; what is missing is legal text
   a lawyer wrote, so nothing in the app may suggest a contract with an
   outside party. Opening luggage to outside recipients is a new decision
   for Jim, and its first step is the lawyer
   ([runbook](../../../standards/docs/runbooks/luggage-data-terms-legal-review.md), kept but not open).
3. **Is "we can't enforce it fully through technology" the right reading
   of the ask?** **Answered (Jim, 2026-12-08): yes, he meant can't.** The
   limit and the can-and-can't table stand.
4. **Lockers are the person's own, and we sell no storage?** **Answered
   (Jim, 2026-12-08): also offer our own locker.** Bring-your-own stays
   the base and costs us $0. We add a paid locker of ours as one option:
   the same locker port, sealed so we can't read it, priced to cover
   storage (about $75 a month at 5x and $7,500 at 100x if everyone kept
   5 GB with us) and payment fees. It is never required, the app always
   suggests a second locker somewhere else, and leaving it is the same
   one-click move. It is built after phase 2 and needs its own cost
   decision first ([issue](../../issues/our-own-locker.md)).
5. **Hybrid at the ML-KEM-768 level (X-Wing), not 1024?** **Answered
   (Jim, 2026-12-08): "Lets use the highest level possible without
   building our own, but let's keep a todo to track this and update it
   to higher levels as soon as possible."** So phase 0 takes
   MLKEM1024-P384 from the IETF's post-quantum HPKE draft if a maintained
   Rust implementation exists, and X-Wing at 768 if not; ML-DSA-87 for
   signatures where a crate offers it. We never compose a hybrid
   ourselves. A
   [standing issue](../../issues/raise-the-cryptographic-level.md) moves
   luggage up as higher rungs become available
   ([decision 0003](../decisions/0003-cryptographic-suite.md), point 9).
   $0 either way.
6. **No web closet app at first?** **Answered (Jim, 2026-12-08):
   installed apps only at first.** The closet and its keys run only in
   native and installed apps, signed and reproducible from the public
   source. A web closet is its own later phase, and only once code
   delivery on the web can be pinned and checked. The price is a slower
   first run for new users. $0 either way.
7. **When does luggage come off hold?** **Answered (Jim, 2026-12-08):
   phases 0 and 1 now, at low priority** behind Bear Down and Blue Eel.
   They need no vendor, no money and no user data, only Claude Code
   effort, and they give the free public review something real to read.
   Phases 2 to 7 wait until Jim says so. $0 in money now, at 5x and at
   100x.
8. **Which product goes first** as the app that keeps its users' data in
   closets (phase 3)? **Answered (Jim, 2026-12-08): Cookbook.** Its
   curator data is small, private and ours, so it is the safest first
   real test. $0 now, at 5x and at 100x.
