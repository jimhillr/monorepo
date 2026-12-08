# Luggage: threat model

The long form of [threat.toml](threat.toml), which the threat check
reads. This page covers the system as **designed** in the
[technical plan](plans/2026-12-architecture.md); none of it is built or
deployed, and the code in the repo today is an undeployed prototype.
Written 2026-12-07. Review it again when the phase 0 format spec is
written, and before each later phase ships.

In this repo "risk" means risk to the people who use what we build
([glossary](../../standards/docs/glossary.md#risk)). That is what this
whole page is about: what luggage could let happen to a person's data,
and what is left over after every mitigation.

There are six models, one per party a person has to deal with, a seventh
for the final stage (owned things), then the
hazards that have no attacker, and a plain list of what remains.

## What is being protected

| Asset | Why it matters | Where it lives |
| --- | --- | --- |
| **Plain data** in cubes | It is the person's life: contacts, money, health, photos | Only on the person's devices, and granted fields at a recipient |
| **Keys** (device keys, root, generation, partition, cube keys) | Whoever has them has the data | Only on the person's devices; the root also in the recovery kit |
| **Tags and definitions in use** | What kinds of data a person has is itself sensitive (a medical definition says a lot) | Sealed, in lockers and on devices |
| **The sharing record** (grants and receipts) | Who a person shares with is sensitive | Sealed in the closet; pseudonymous grant state at the bellhop while live |
| **Locker credentials** | They allow deleting or flooding a person's storage | On the person's devices, sealed in the closet for their other devices |
| **Availability** | Data a person can't reach is lost to them | Lockers, devices, the recovery kit |
| **The person's understanding** | Consent given without understanding is not consent | The consent screen |

## Trust boundaries

The diagram shows the boundaries data crosses and in what form: sealed
everywhere except inside the person's devices and, for granted fields
only, inside a recipient.

```mermaid
flowchart LR
    accTitle: Luggage trust boundaries
    accDescr: Plain data exists only inside the person's devices and, for granted fields, inside a recipient. Everything crossing to lockers, the bellhop or the network is sealed.
    subgraph trusted ["Trusted: the person's devices"]
        dev["Closet app, keys, plain data"]
        apps["Apps with scoped keys"]
    end
    subgraph blind ["Can't read: store or relay only"]
        lock["Lockers"]
        bell["Bellhop"]
    end
    subgraph partly ["Reads only what was granted"]
        rec["Recipient"]
    end
    dev -->|"sealed objects"| lock
    dev -->|"sealed bag, half-key"| bell
    bell -->|"sealed bag, half-key after signed terms"| rec
    dev --- apps
```

## Model 1: a storage vendor

Assume the worst vendor: curious, careless with its own security, willing
to tamper, and subject to legal orders. It has every object a person ever
stored there, forever. LUGG-T1 to T9 are a locker at the default, fully
sealed level. LUGG-T38 to T40 apply only where a person has turned on an
[exposure level](plans/2026-12-architecture.md#exposure-levels) for a
separate query store.

| ID | STRIDE | Threat | Mitigation | What is left |
| --- | --- | --- | --- | --- |
| LUGG-T1 | Information disclosure | The vendor, an attacker inside it, or an authority with an order reads the person's data | Everything is sealed on the device under keys the vendor never has (LUGG-101, 106); object names are random | Nothing readable. An order served on the vendor yields ciphertext |
| LUGG-T2 | Information disclosure | Recorded ciphertext is opened years later by a quantum computer | Hybrid post-quantum sealing for every public-key step, 256-bit symmetric keys (LUGG-107) | A break of both halves of the hybrid, or of the composition; hence the public review |
| LUGG-T3 | Information disclosure | The vendor infers things from shape: how much a person stores, when they are active, how big items are | Packs and padding hide item counts and sizes; the tag and definitions are sealed (LUGG-105) | The vendor knows an account exists, its total size, when it changes and from which network address. A photo-heavy closet looks different from a text one |
| LUGG-T4 | Tampering | The vendor alters or swaps objects | Authenticated sealing: a changed object fails to open. Log segments are signed and chained (LUGG-104) | None beyond denial of service |
| LUGG-T5 | Tampering | The vendor serves an old state (rollback) or hides recent objects | Devices remember the newest log head seen from every device and compare across lockers | A person with one device and one locker can be shown an old state until another device or locker disagrees |
| LUGG-T6 | Denial of service | The vendor loses, deletes or withholds the data, or closes the account | Two or more lockers, homelab first if wanted (LUGG-002, 003); the device keeps a working copy (LUGG-304) | A person who chose one locker and loses their device loses data. The app says so when only one locker is on |
| LUGG-T7 | Repudiation | The vendor keeps objects after being asked to delete them | Erasing destroys the key, so kept copies can't be opened (LUGG-302) | Kept ciphertext is still exposed to LUGG-T2's residue |
| LUGG-T8 | Elevation of privilege | Stolen locker credentials let someone delete or fill a person's storage | Credentials scoped to one bucket or folder, held only on devices; a second locker | Deletion at one locker, recovered from another |
| LUGG-T9 | Information disclosure | Two vendors compare notes to link the same person | Each locker has its own credentials and the same sealed objects, which reveal nothing | Identical object names and sizes at both show that the two accounts hold the same closet |
| LUGG-T38 | Information disclosure | A query store at exposure level 1 (blind keys) is used to learn about the person | Opt-in per store; the hashing key never leaves the device; fields marked personal or special stop here (LUGG-108) | The store sees how many cubes of each unnamed kind exist, which rows share a value, and how often each is read. Common values (a country, a category) can be guessed from frequency, and read patterns can be matched to outside events |
| LUGG-T39 | Information disclosure | A query store at level 2 (open keys) or 3 (open index fields) is read by the vendor, an attacker or an authority | Opt-in per store and per definition; never for personal or special fields; the app lists what the store sees; a query store on the person's own machine leaks to nobody | At level 2 the kinds of data, their counts and change times are plain, and a definition's name alone can be sensitive. At level 3 the chosen values are plain. Neither can be taken back once seen |
| LUGG-T40 | Tampering | A query store returns wrong, partial or stale answers | The device checks every cube it fetches against the sealed, signed closet; the query store is an index, never the record | A query store can hide matches. Anything that must be complete is checked on the device at level 0 |

## Model 2: the network

| ID | STRIDE | Threat | Mitigation | What is left |
| --- | --- | --- | --- | --- |
| LUGG-T10 | Information disclosure | Traffic is recorded now and decrypted later | Objects are already sealed end to end, and TLS to lockers and the bellhop uses the repo's hybrid post-quantum rule | Traffic timing and volume |
| LUGG-T11 | Spoofing | Someone in the middle swaps keys when a device joins or a recipient is looked up | Devices check each other's keys with a short code a person compares; recipients' keys come from their own web address over TLS and are pinned after first use | A person who doesn't compare the code; a recipient whose web address is taken over |

## Model 3: the bellhop, and us

The bellhop is ours by default, so this model is "what if we are the
attacker, are broken into, or are ordered to help".

| ID | STRIDE | Threat | Mitigation | What is left |
| --- | --- | --- | --- | --- |
| LUGG-T12 | Information disclosure | The bellhop operator reads data passing through | It holds only half-keys and sealed bags; the other half is sealed to the recipient | Nothing readable |
| LUGG-T13 | Information disclosure | The bellhop operator learns who shares with whom | Per-recipient sender ids; grant state deleted when a grant ends and its receipts are delivered; a person can run their own bellhop | While a grant is live the operator sees a pseudonymous sender, the recipient, times and sizes. Linking a sender id to a person needs network addresses or push tokens, which the operator also sees |
| LUGG-T14 | Tampering | The bellhop releases a half-key late, or to the wrong party | A half is useless without the half sealed to the recipient; releases are logged and need the recipient's signed acceptance | A bellhop colluding with a recipient can extend that recipient's first opening past the end date. Split gatekeepers (later) remove the single point |
| LUGG-T15 | Denial of service | The bellhop is down or refuses | The person can switch bellhops; syncing and the closet itself never depend on it | Handovers stall while it is down |
| LUGG-T16 | Repudiation | The bellhop drops or forges receipts | Receipts are signed by whoever acted, so they can't be forged; missing ones show as overdue | A dropped receipt looks like an overdue recipient until the recipient is asked directly |
| LUGG-T17 | Tampering | We, or someone who breaks our build or update channel, ship code that sends keys elsewhere | Open source, reproducible and signed builds, native or installed apps (no web closet at first), pinned and audited dependencies ([security rule 5](../../standards/docs/security.md#rules), the SBOM plan) | The largest technical exposure in the design. A person who installs a malicious build has no defence. Independent builders and binary transparency are later work |
| LUGG-T18 | Elevation of privilege | An authority orders us to open a closet or add a back door | We hold no key and offer no reset (LUGG-106); the person can run every part themselves | An order to ship a targeted bad update is LUGG-T17 |

## Model 4: a recipient

The party the third requirement is about. Assume it is a real company
that signed the terms and may still misbehave, by intent, by sloppiness
or after being breached.

| ID | STRIDE | Threat | Mitigation | What is left |
| --- | --- | --- | --- | --- |
| LUGG-T19 | Spoofing | A fake recipient asks for data under a trusted name | Requests are signed with keys published at the recipient's own web address; the consent screen shows the verified name and address; unverified requests are refused or marked (LUGG-207) | Look-alike names and addresses. A registry of vetted recipients is later work |
| LUGG-T20 | Information disclosure | The recipient gets more than was granted | The bag holds only granted compartments and no closet key (LUGG-201) | None |
| LUGG-T21 | Information disclosure | **The recipient keeps the data after the grant ends** | Signed terms with a duty to delete; a signed deletion receipt, or an overdue mark; shortest end date by default; the person can revoke early and send a signed deletion demand that starts a fixed clock (LUGG-204, 205, 210) | **Not preventable by technology.** A recipient that breaks its word keeps a copy, and the person may never know |
| LUGG-T22 | Information disclosure | **The recipient copies, sells, passes on or trains models on the data** | Signed terms forbidding it; per-recipient markers in fields that allow them, so some leaks are traceable (LUGG-208) | **Not preventable by technology.** Markers cover few fields and can be stripped |
| LUGG-T23 | Elevation of privilege | The recipient opens a bag after the end date or after the grant was ended | The gatekeeper stops releasing its half; the recipient library keeps the full key in memory only (LUGG-202, 203) | A recipient that deliberately saved the key, or the plain data, during the window |
| LUGG-T24 | Information disclosure | The recipient is breached and the data leaks | Fewer fields and shorter grants mean less to steal; the terms require telling the person | Whatever the recipient held at the time |
| LUGG-T25 | Information disclosure | Two recipients combine what they each got to learn more, or to match the same person | A different sender id per recipient; aliases for fields that allow them | Fields that identify a person by themselves (a name with a birth date, a real phone number) still match |
| LUGG-T26 | Repudiation | The recipient denies accepting the terms or receiving the data | Its signed acceptance is the condition for getting the half-key, and the receipt is in the person's closet | Whether a court gives that signature the weight we intend is a legal question |
| LUGG-T27 | Tampering | The recipient claims the person sent different data | The bag is signed by the person's device, and field hashes tie values to the tag | None |
| LUGG-T28 | Information disclosure | A recipient learns from a derived answer more than intended, by asking many narrow questions | Answers are fixed by the definition, not free queries, and each is a grant the person sees | Careless definitions; reviewed like code |

## Model 5: an app on the person's device

| ID | STRIDE | Threat | Mitigation | What is left |
| --- | --- | --- | --- | --- |
| LUGG-T29 | Information disclosure | An app reads cubes it wasn't given | Trolley hands an app only the partition keys the person approved (LUGG-301) | An app with operating-system rights beyond its sandbox is LUGG-T31 |
| LUGG-T30 | Information disclosure | An app sends the cubes it was given to its maker's servers | The consent screen says the app can read those definitions; our own products don't | Not preventable by technology: an app that can read can send. Same class as LUGG-T22 |
| LUGG-T31 | Tampering | A malicious cube definition or a crafted cube attacks the parser | Definitions are data, not code; strict, size-limited parsing; fuzzing in CI | Parser bugs, found by fuzzing and the bug bounty |

## Model 6: the person's devices and the person

| ID | STRIDE | Threat | Mitigation | What is left |
| --- | --- | --- | --- | --- |
| LUGG-T32 | Information disclosure | A device is stolen or lost | Keys in the operating system's key store behind the device lock; removing the device starts a new key generation (LUGG-303) | What was on that device, if its lock is beaten |
| LUGG-T33 | Information disclosure | Malware on a device reads keys or plain data | None that holds: a compromised device is a compromised closet | Total, for that person. Stated plainly in the user guide |
| LUGG-T34 | Spoofing | Someone tricks the person into adding the attacker's device or giving up the recovery kit | Adding a device needs a device already in the closet and a compared code; the app never asks for the kit except on a new device | Social engineering |
| LUGG-T35 | Information disclosure | The recovery kit is found or photographed | It is a high-entropy secret shown once, with advice on storing it; an optional passphrase on top | A found kit plus access to any locker opens the closet |
| LUGG-T36 | Information disclosure | Someone with power over the person (a partner, an employer, a border official) makes them unlock or share | Out of reach of technology. The app should not make things worse: no feature that proves to a third party that nothing is hidden | Coercion |

## Model 7: owned things (final stage, a sketch)

For the deeds of
[plan section 12](plans/2026-12-architecture.md#12-owned-things-deeds-final-stage-a-sketch),
which nothing builds before phase 8. The new parties are a **seller**,
who signs deeds, and a **player**, an app that checks them. It is here so
the earlier phases are designed with it in view; phase 8 redoes it
against a real format.

| ID | STRIDE | Threat | Mitigation | What is left |
| --- | --- | --- | --- | --- |
| LUGG-T41 | Spoofing | A forged deed: someone signs deeds in a seller's name, or with a stolen seller key | Deeds are signed with the seller's hybrid key, published at its own web address with a key history; the closet's signed log records when each deed arrived, so deeds logged before a key was reported stolen stay good | Deeds signed with a stolen key before anyone notices. The harm is to the seller, not the person |
| LUGG-T42 | Information disclosure | **The work is copied and passed on** | By default each release is one sealed file under its own work key, double sealed: each deed holds half the key wrapped for its owner, and players whose makers signed the player terms hold the other half, so a copied file opens only with a valid deed and a holder alone can't release the key. Services (updates, transfer) need a live proof of the holder key. A key per release keeps a leak to that release. A seller who wants traceable copies seals per owner and marks them instead. No hardware-bound keys, by choice: they would end player choice and backups | **Not preventable** once a holder digs the key out of a player, or signs the player terms and breaks them, and publishes the work key or a plain copy: that opens the release for everyone and can't be taken back. This is the seller's hazard, and the reason some sellers won't take part |
| LUGG-T43 | Denial of service | A seller withdraws a purchase, changes its terms, closes the account or closes down | The deed and the work are in the closet; players check offline and never ask the seller; the deed has no end date and states its own refund window (LUGG-401, 403) | A seller that never issues a real deed, or a player that chooses to obey a seller's blocklist |
| LUGG-T44 | Information disclosure | Deeds become a tracker: sellers match one person across stores, or a player reports what is played and owned | A different holder key per seller; a player gets only deeds of the kinds the person approved; checking needs no network (LUGG-404) | A player the person approved can still phone home with what it sees (as LUGG-T30). A marked copy identifies its buyer if it leaks |
| LUGG-T45 | Tampering | A transferable deed is given away or sold twice, or kept after being given | An append-only, signed transfer log names one current holder; players of transferable deeds check it now and then; kept deeds can't be transferred at all (LUGG-405) | A player that hasn't seen the newest entry plays the old holder's copy for a while. The old holder still has the file (LUGG-T42) |
| LUGG-T46 | Repudiation | A seller denies the sale, or a person claims a purchase they never made | The deed is the seller's signature over the work, the holder key and a hash of the payment reference; the person can reveal the payment reference to prove it | A seller with no assets or no interest in honouring its signature |
| LUGG-T47 | Spoofing | A seller sells deeds for work it has no right to sell | The deed names the seller, so the claim is the seller's and is traceable. Luggage says plainly that a deed proves the seller's promise, not the rights behind it | The buyer of a deed from a seller who had no rights owns a promise from a wrongdoer |
| LUGG-T48 | Tampering | A signature scheme is broken years later, and old deeds can be forged or doubted | Hybrid signatures; the closet log timestamps each deed and can be re-signed under a newer suite before the old one fails | A break nobody announces before forgeries appear |
| LUGG-T49 | Denial of service | The person loses their closet and with it everything they bought | Mirrors and the recovery kit (LUGG-303); a living seller may issue the deed again if its terms say so | Total for kept deeds if the seller is gone too. Owning a thing includes being able to lose it |
| LUGG-T50 | Information disclosure | A players' key, which holds the seller half of double-sealed works, is dug out of a player's code or handed over by a maker that signed the player terms | Signed player terms name the maker; the gatekeeper's seats hold the players' key in shares; later releases move to a new players' key; the key alone opens nothing without a deed's half | Releases already out are open to anyone who has both that key and a deed. Software keys are dug out in time |

## Hazards with no attacker

These harm users without anyone attacking, and under
[user trust](../../standards/docs/user-trust.md) they count the same.

### The person loses access

LUGG-T37 in [threat.toml](threat.toml). With no reset by us (LUGG-106), a person who loses every device and the
recovery kit has lost everything in the closet, permanently. This is the
price of "only the person holds the keys", and the most likely way
luggage hurts someone.

- The app won't finish setup until the person has proved they hold the
  kit, and asks again at long intervals (LUGG-303).
- It pushes for a second device or a second locker and shows the closet
  as "one loss from gone" until one exists.
- Recovery through trusted contacts, each holding a share, is planned as
  later work.
- The user guide says in its first screen that we can't recover a closet.

What is left: some people will still lose data. That must be Jim's
informed choice ([decision 0001](decisions/0001-sealed-closet-on-dumb-lockers.md),
question 2).

### Consent that isn't understood

A screen full of field names, approved on reflex, is not consent. The
consent screen names the recipient, lists fields in plain words with the
sensitive ones marked, defaults to the shortest time, and separates what
technology enforces from what the terms require (LUGG-206). Long grants
ask again at intervals, as open banking does.

### Promising more than is true

If the product ever says "they can't keep your data", people will share
what they otherwise wouldn't. LUGG-206 makes the wording a requirement,
and the table in the
[plan](plans/2026-12-architecture.md#what-technology-can-and-cant-enforce)
is its source.

### Our own bugs

A flaw in the format or the sealing code silently breaks every promise
at once. Mitigations: standard pieces only
([decision 0003](decisions/0003-cryptographic-suite.md)), a written spec
with test vectors, a public review before real data (free, by Jim's
choice on 2026-12-08, so weaker than a paid one: nobody is paid to read
every line), a second implementation from the spec, fuzzing, and the
bug bounty ([risk decision 0001](../../risk/docs/decisions/0001-bug-bounty-program.md)).

### Terms that don't hold

If the terms turn out not to bind in a given country, the contractual
half of the third promise is empty there. Jim chose on 2026-12-08 to
share only with our own products and not to engage a lawyer, so today
the terms bind nobody outside us. A lawyer's review is the gate before
any outside recipient ([runbook](../../standards/docs/runbooks/luggage-data-terms-legal-review.md), not open), and the consent screen
must not suggest any legal protection beyond the product's own privacy
notice.

## What remains, in one list

After everything above, a person using luggage is still exposed to:

1. **A recipient that breaks its word** (LUGG-T21, T22): it keeps or
   passes on what it was shown. Bounded by how little was granted;
   answered by contract and law, not by technology.
2. **A compromised device or a malicious build of our own app**
   (LUGG-T17, T33): total for that person.
3. **Losing every device and the recovery kit**: total and permanent.
4. **Metadata**: a storage vendor sees size and timing; a bellhop sees
   pseudonymous sharing patterns while grants are live; and a query
   store sees exactly what its exposure level lists, if the person
   turned one on (LUGG-T38, T39).
5. **A break in young cryptography**: hedged by hybrids and the suite id,
   not removed.
6. **Coercion and trickery** aimed at the person.
. **In the final stage only: a bought work can be copied, and a deed
   is worth what sellers and players make of it** (LUGG-T42, T47).

Nothing on this list is unique to luggage; items 1, 2, 6 and 7 are true
of every system that lets a person share data. The difference luggage
aims for is that the list is short, written down, and shown to the
person.

## When to review

- When the phase 0 format spec exists: redo models 1 to 3 against the
  bytes.
- Before phase 4: redo models 3 and 4 against the real bellhop and
  recipient library.
- Before phase 8: redo model 7 against the deed format and a real
  seller and player.
- When a surface is first deployed: [threat.toml](threat.toml) gains its
  surface, headers, secrets and sign-in, and the live threat check starts
  covering it.
- On any change to the suite, the key hierarchy or the terms.
