# Luggage: product definition

Status: **proposed**, waiting on Jim. Written 2026-12-07 from Jim's ask in
the project thread:

> The main goal is to invert end users dependence on a single vendor. Once
> on Google it's hard to get off Google. I want it to be one click to move
> your data from one vendor to another, sync to two vendors or even sync
> to a homelab and only to vendors as a backup. That is the first major
> requirement. The second requirement is zero trust with vendors. They are
> just a storage solution and shouldn't be able to see my data nor
> interact with it at all, just store it. Which means we need to design a
> data model and schema design that packages up data with some header data
> so we know what it is. Encryption of the packages data needs to be
> solved. Finally the last requirement which really makes this hard. We
> want to be able to share our data for a limited time with some companies
> that have a SaaS. Therefore our encryption and data model needs to have
> a way to do field level decryption where a user provides only what they
> are permitting for the saas which expires. I understand once it is
> decrypted that it can be copied but the payload should include legal
> bindings that state that this is not allowed and any data retained MUST
> be deleted per the payloads requirements. So we can enforce it fully
> through technology but we can enforce it as much as possible via legal
> policies. We should define a product definition, technical plan and
> threat models.

"So we can enforce it fully through technology" means "we **can't**":
Jim confirmed that reading on 2026-12-08. [The limit](#the-honest-limit)
below follows from it.

This page says what luggage is and who it is for. How it is built is in
the [technical plan](plans/2026-12-architecture.md), what can go wrong is
in the [threat model](threat.md), what others have tried is in the
[prior art survey](prior-art.md), and the testable requirements are in
[requirements.md](requirements.md). Only phases 0 and 1 of the plan are cleared to build, at low priority
(Jim, 2026-12-08); the rest is design only.

Not legal advice. Jim chose on 2026-12-08 that luggage shares only with
our own products, with no lawyer for now, so everything here about terms
binding an outside company is design for later
([runbook](../../standards/docs/runbooks/luggage-data-terms-legal-review.md), not open).

## In one paragraph

Luggage is a way for a person to own their data. Their devices seal it
before it leaves, so any storage vendor, or a box at home, can hold it
without being able to read it, and moving or mirroring it between them is
one click. When a company's service needs some of it, the person hands
over only the fields they choose, for a set time, under terms the company
signs first. The person keeps a signed record of every handover.

## The problem

- **Data lives where the app is.** Photos, mail, contacts, documents,
  health and money records sit inside whichever vendor's app made them, in
  that vendor's format, readable by that vendor. Leaving means an export
  that few other apps can read, so people stay.
- **Storage and software are sold together.** The company that stores a
  person's data also reads it, mines it and decides who else sees it. A
  breach, a policy change or a closed account at one company takes the
  data with it.
- **Sharing is all or nothing, and forever.** Giving a service access
  usually means an account-wide permission with no end date. Nobody can
  say afterwards what was taken or whether it was deleted.
- **The fixes so far are partial.** Export tools move a copy but don't
  change who holds the original. End-to-end encrypted drives protect the
  data but tie it to one vendor again. Personal data stores such as Solid
  let the person pick a host, but the host can read everything. The
  [survey](prior-art.md) has the details.

## Who it's for

| Who | What they want | What luggage gives them |
| --- | --- | --- |
| **A person** with data they care about | To stop being stuck with one vendor, and to know who has what | A closet they hold the keys to, on storage they pick, and a record of every handover |
| **A person with a homelab** | Their own hardware first, vendors only as a backup | Any machine they run is a locker like any other, and can be the main one |
| **An app maker** (our own products first) | To build an app without owning, securing and answering for users' data | A library: define a data shape, read and write it in the user's closet |
| **A service** that needs some of a person's data: our own products' services for now, outside companies only by a later decision | Verified, well-formed data, with clear permission to use it | A signed bag with exactly the agreed fields, and proof of the person's consent |
| **A storage vendor** | Nothing: they are not a customer | They sell plain storage and never learn what is in it |

Our own products are the first app makers: a product that keeps its
users' data in their closets has less to protect, less to pay for and
less to answer for. That is also how luggage gets its first real data,
which is where earlier attempts at personal data stores stalled.

## What it promises

Three promises, in Jim's order, and one limit.

### 1. No vendor holds you

- Move everything from one storage vendor to another in one click.
- Keep two or more in step, so losing one loses nothing.
- Make a machine at home the main copy and use vendors only as backup.
- Leave luggage itself: the format is public, and a small open tool reads
  a closet from its objects and the person's recovery kit alone.
- Bring data in from where it is today, starting with the exports the big
  vendors already offer.
- Use a locker of ours if that is easier: paid, sealed like every other,
  and as easy to leave as any vendor's.

### 2. Storage vendors see nothing

- Everything is sealed on the person's device before it is stored: the
  content, the names, and the label that says what it is.
- A vendor is asked only to store, list, return and delete objects. It
  runs no code of ours and holds no key.
- Each sealed item carries a label, readable only with the person's keys,
  that says what it is and which public data shape it follows, so it can
  still be understood in twenty years.
- If a vendor changes, hides or rolls back an object, the person's devices
  notice.
- Only the person holds the keys. Not the vendor, and not us.
- Queries run on the person's device, where nothing leaks. A store is
  shown more (which records and fields exist, never their values by
  default) only if the person turns that on for that store, and the app
  says what it then sees.

### 3. Sharing is by the field, for a time, on terms

- The person picks which fields of which items a company gets. The rest
  never leaves their device.
- Every handover has an end date. After it, the company can open nothing
  it hasn't opened already, and can read nothing written later.
- The person can see every handover and end any of them early. Ending one
  also sends the company a signed demand to delete what it holds now.
- The handover carries terms: what the data may be used for, that it must
  not be copied or passed on, and that it must be deleted when the time is
  up. The company signs them before it can open anything.
- Both sides get a signed receipt, and the person gets another when the
  company confirms deletion.

### The honest limit

Once a company has opened a bag, it has the data, and no technology we
can build stops it keeping a copy. Luggage does three things about that
and is plain about all three:

1. **Shrinks what is exposed:** fewer fields, shorter times, and where it
   can, an answer instead of the data ("is over 18" instead of a birth
   date).
2. **Binds the company in writing:** signed terms, tied to exactly what
   was handed over, that a person or a regulator can hold them to.
3. **Makes misuse traceable:** receipts for every opening, and
   per-company markers in the data where the field allows it, so a leak
   points back to who leaked it.

Every consent screen says which protections are technical and which are
contractual. The full list is the "can and can't" table in the
[technical plan](plans/2026-12-architecture.md#what-technology-can-and-cant-enforce).

## The long-term vision: own digital things again

Jim, 2026-12-08: "One final requirement that is more of a stretch or a
final stage is to allow people to own digital things again. So when you
buy a song it's yours forever. You get choice of music player back
instead of the music license and the music player being linked."

This is the last stage, later than everything above, and nothing before
it waits for it.

Today, "buying" a song, a book or a film mostly buys a line in one
store's database that only that store's player will honour, for as long
as the store and the account last. The purchase and the player are sold
as one thing. Luggage's fourth promise, when it gets there:

- **What you buy is yours for good.** The seller signs a **deed** saying
  you bought the work, and the deed and the work live in your closet,
  sealed and mirrored like everything else. If the seller closes, changes
  its terms or closes your account, you still have both.
- **Any player can play it.** The deed is in an open format any app can
  check without asking the seller or us. You pick the music player, the
  reader, the screen.
- **The terms are in the deed.** Whether you may give it away, lend it,
  sell it or leave it to someone is written in the deed in plain words,
  not left to a store's changing terms of service.

Copies are free and deeds are what count (Jim, 2026-12-08). By default
a work is one sealed file, the same for every buyer, and each deed holds
the key to it, wrapped for its owner. So the file can be copied and
passed around freely, and it plays for anyone who holds a valid deed for
it: if you lose your download, a friend who also bought it can give you
theirs and your own deed opens it. Without a deed the file is useless.

The key is double sealed. Your deed holds only half of it. The other
half is held by players, whose makers sign terms to get it, and any
maker may sign, so you still choose the player. You can copy your file
and your deed as much as you like, and neither opens the work for
someone who didn't buy it.

The limit is the same honest one. The two halves meet inside a player
on a device its owner controls, so an owner who digs the key out of a
player, or signs the player terms and breaks them, can still publish
it, and that opens the release for everyone. Each release has its own
key, so the damage stops there. Stopping that
would take keys locked in hardware the seller controls, which ends both
the choice of player and backups without the seller, so luggage doesn't
build it. A deed proves what you own and gates every service around it.
It does not make a leak impossible. Sellers choose whether to sell this way,
and many large ones won't, so this starts with our own products and
independent sellers who already sell files without locks. The sketch is
[section 12 of the plan](plans/2026-12-architecture.md#12-owned-things-deeds-final-stage-a-sketch),
and the thinking behind it, with the options weighed, is in
[Design thinking: owning digital things](plans/2026-12-digital-ownership.md).

## Words

Luggage keeps the names it already has
([README](../README.md#key-terms)) and adds five. Names people will see
are working names until they pass the
[name check](../../standards/docs/name-check.md)
([issue](../issues/name-check-luggage-words.md)).

| Word | Means |
| --- | --- |
| **Closet** | Everything one person keeps in luggage: their data, their keys' public halves, their list of lockers and their record of handovers. |
| **Cube** | One item of data in a known shape, such as a contact or a recipe. Its shape is a public **cube definition** (a schema). |
| **Tag** (new) | The label on a sealed cube: what it is, which definition and version, when it changed. Sealed too, under its own key, so the owner can read the tag without opening the cube. |
| **Locker** (new) | A place that stores sealed objects: a vendor's bucket, a consumer drive, a disk at home. It can't open anything. |
| **Bag** | What a person hands to someone else: chosen fields of chosen cubes, sealed for that one recipient, with the terms and the end date. |
| **Grant** (new) | The person's decision behind a bag: who, which fields, for what purpose, until when. It can be ended early. |
| **Receipt** (new) | A signed record of a step in a handover: terms accepted, bag opened, data deleted. |
| **Bellhop** | The small service that carries messages between a person's devices and a recipient, and checks a grant is still live before a bag can be opened. It never holds a key that opens data. |
| **Trolley** | The library an app uses to read and write cubes, on a person's device or in a recipient's service. |
| **Deed** (new, final stage) | A seller's signed statement that the holder bought a work for good, on stated terms. It lives in the closet and any player can check it. |

## What a person does

**Sets up.** Installs the app, which makes their keys on the device and
shows a recovery kit to print or store. Picks a first locker: a folder, a
drive they already pay for, or a bucket.

**Adds a second locker.** Picks it, signs in to it, and the app copies
everything across in the background. From then on both stay in step.

**Moves.** Picks "move to" on a locker. The app copies, checks every
object arrived, switches over and offers to empty the old one.

**Uses an app.** An app built on luggage asks for the cube definitions it
works with. The person approves, and the app reads and writes those cubes
in their closet, on their device. Its data is theirs from the first day.

**Hands a bag to a company.** The company's service asks for named
fields, for a purpose, for a time. The person sees who is asking
(verified), exactly which fields, what is technical and what is
contractual, and approves. This is the flow already sketched in
[architecture/README.md](architecture/README.md).

**Looks back.** A list of every grant: live, ended, what was opened and
when, and whether deletion was confirmed. One tap revokes a live one
and demands deletion, and another does it for all of them.

**Loses a phone.** Signs in on a new device with another device or the
recovery kit, and removes the lost one, which rotates the keys it knew.

## Principles

1. **User trust first** ([user-trust.md](../../standards/docs/user-trust.md)).
   When a feature and a person's privacy pull apart, privacy wins.
2. **Keys never leave the person.** No reset by us, no key held by a
   vendor, no "trusted" server that can read.
3. **Vendors are dumb and plural.** If a design needs a vendor to do more
   than store an object, the design is wrong.
4. **Luggage is one of the vendors.** Whatever we say about storage
   vendors holds for us: a person can run every part themselves or leave.
5. **Say what is enforced and how.** Technical, contractual or not at
   all, in those words, on every consent screen.
6. **Boring cryptography.** Standard, post-quantum where it exists, put
   together in a reviewed way. We invent no primitives
   ([decision 0003](decisions/0003-cryptographic-suite.md)).
7. **Less is the default.** Fewest fields, shortest time, and an answer
   instead of the data wherever that is enough.
8. **Works offline.** The closet lives on the device; lockers are copies.

## Not doing

- **Storage as the only way in.** People can always bring their own
  lockers at no cost to us or them. We also offer a paid locker of our
  own (Jim, 2026-12-08), sealed like any other so we can't read it, as
  one option among others and never the required one.
- **Guaranteeing deletion by technology.** See the limit above.
- **A marketplace for selling personal data.** Sharing here is for getting
  a service done, not for payment.
- **Hiding from a vendor that a person stores something there.** A vendor
  still sees an account, object counts, rough sizes and when they change.
  The threat model says exactly what.
- **Copy protection that fights the owner.** When luggage reaches owned
  things, a work is sealed to its owner and never locked to a player or
  to hardware the seller controls.
- **Team or company data.** One person, one closet, first. Families and
  shared closets are later work.
- **Recovering a closet for someone who lost every device and their
  recovery kit.** Nobody can, by design. The product's job is to make that
  very hard to do by accident.

## How we'd know it works

| Measure | Target |
| --- | --- |
| Move a 10 GB closet between two lockers | One click, no re-sealing, finishes unattended |
| Bytes a locker can read | None: a conformance test finds no known plaintext in any stored object or name |
| Open a closet without us | A stand-alone open tool does it from the objects and the recovery kit |
| Fields a recipient gets beyond the grant | None |
| Bag opened after its end date or after the grant ended | Refused, every time |
| A person can answer "who has my data right now?" | One screen, under ten seconds |
| First real users | Our own products' users, before any outside company |

## Stages

The plan's [phases](plans/2026-12-architecture.md#phases) build these in
order, and each stage is useful alone:

1. **A sealed closet on one locker**, opened by a stand-alone tool.
2. **Many lockers**: mirror, move, homelab first.
3. **Apps on the device**: our own products keep their users' data in
   closets.
4. **Bags**: field-level, time-boxed handovers with signed terms.
. **Owned things** (the long-term vision): purchases as signed deeds
   that any player can check.

No stage holds real people's data before a public review of the
cryptography and the format (Jim chose the free review on 2026-12-08)
([question 1](plans/2026-12-architecture.md#questions-for-jim)).

## Open product questions

They are listed with the technical ones under
[Questions for Jim](plans/2026-12-architecture.md#questions-for-jim).
