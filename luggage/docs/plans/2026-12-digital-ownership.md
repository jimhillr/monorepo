# Design thinking: owning digital things

Started 2026-12-08 from Jim's messages in the project thread, quoted in
order below. This is the record of the thinking so far on the final
stage of luggage, phase 8 of the
[architecture plan](2026-12-architecture.md#12-owned-things-deeds-final-stage-a-sketch).
Nothing here is built or decided, and no earlier phase waits for it. It
ends with an [open question](#the-open-question) and a recommendation;
phase 8's decision record settles it
([issue](../../issues/architecture-phase-8-deeds.md)).

Status: **design thinking, open**. The words (deed, work, player, holder
key, transfer log) are defined in plan section 12.

## Where the thinking stands

1. **Owning and transferring a digital thing is solved**, and has been
   for decades: a signed record in a ledger people trust. That is the
   deed and the transfer log.
2. **Copies of the file should be free** (Jim). One sealed file per
   release, the same for everyone, named by its hash. Any valid deed for
   that release opens any copy.
3. **A holder alone should not be able to release the key** (Jim). The
   work key is double sealed: half in the deed, half with players.
4. **The limit that is left:** the two halves meet in a player on a
   device the holder controls. Every known design releases a key to that
   device sooner or later, and none controls what happens after. Token
   gating and hardware locks included.
5. **Recommended:** double sealing with signed players and open
   enrolment (option B below). It keeps offline play, backups and the
   choice of player, makes a leak take real effort and a broken
   signature, and says plainly that it does not make a leak impossible.

## Requiring a deed to use the work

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

### Double sealing: keeping the work key from its holder

Jim, 2026-12-08: "the deed would be sealed from a deed holder, so a
dishonest deed holder can't release it. So some mechanism where a deed
is double sealed. like it can only be opened by the holder but also the
internals can only be opened by the owner of the song, so when you go
to play it in a player, the player would need your key and the songs
key".

Luggage already has this shape: a bag's key is in two halves, and the
second comes from a gatekeeper ([plan section 6](2026-12-architecture.md#6-sharing-grants-bags-and-the-gatekeeper)). Here the work key is split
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
  with a bag ([plan section 6](2026-12-architecture.md#6-sharing-grants-bags-and-the-gatekeeper)): the answer is the terms, not technology.
- **Sellers must choose this.** Many large rights holders won't.
  Independent music has sold plain files for years; that is where this
  starts.

## What ETFs and tokens show

Jim, 2026-12-08: "I am pretty sure this is possible since they do it for
ETFs." Two readings, and both teach the same thing.

### Exchange-traded funds, and securities in general

Nobody holds a share of a fund as a file. An ETF's shares are one global
certificate registered to a nominee of the central depository, and each
owner is a line in the books of the depository's members and their
brokers. A sale is a change to those books
([sources](#sources)).

- **What it proves:** a purely digital thing can have exactly one owner,
  change hands cleanly and be inherited, at very large scale, with no
  secret anywhere. It takes a ledger people trust and law that backs it.
  That is the deed and the transfer log, and it is why giving, selling
  and inheriting a deed are within reach.
- **Why it has no copying problem:** a share is a claim on someone else.
  Its worth is paid out by a party who looks at the ledger first, so a
  copied statement is worth nothing. A song's worth is in its bits, used
  on the owner's own device, where nobody looks anything up.
- **The lesson for us:** a deed binds fully wherever someone else has to
  act (updates, online play, a better format, transfer), and can only
  deter where the owner's own device does the work.

### Tokens on a ledger, and token-gated content

If "ETFs" meant NFTs: a token on a public ledger is the same ownership
record, kept by a network in place of a depository. Two well-known ways
of tying content to it:

| System | How it works | What it prevents | What it doesn't |
| --- | --- | --- | --- |
| **Unlock Protocol** | A "lock" contract issues membership tokens. An app or server asks the contract whether a wallet holds one before showing content. The lock knows nothing about what it gates | Someone with no token using an honest app or server | Anything once the content reaches a device. It is a membership check, not sealing |
| **Lit Protocol** | The content is sealed, and its key is held in shares by a network of nodes. A user signs with their wallet; each node checks the signature and the ledger condition (holds this token), and when two thirds agree the key is released to the user | Getting the key without the token, with no single operator able to refuse or leak it, and the seller can be gone | What the user does with the key or the opened content afterwards. This is our reading of the mechanism: the gate is at key release, and the sources we found describe nothing after it |

- **What they prove:** ownership records and key release can be run by
  a group so that no one operator, and no seller, has to survive. That
  is option C below with an escrow, and it is the same idea as luggage's
  gatekeeper with its seats.
- **What they don't change:** the key still arrives on the holder's
  device. A holder who wants to publish it can.
- **What they cost:** a public ledger shows what every wallet holds,
  which breaks LUGG-404, and asking a network on every play ends offline
  use. Luggage gets the same ownership record from a signed log with
  witnesses, without either.

So Jim is right that it is possible, for the part ETFs and tokens do:
one owner, portable, transferable, outliving the seller. Neither they
nor anything else we found stops a determined holder from releasing what
their own device can open.

## The open question

Which kind of sealing is the default for a deed?

| Option | In one line | Our view |
| --- | --- | --- |
| A. Single seal | The whole work key is in the deed | Simplest and most open; a holder can read the key out |
| **B. Double seal, signed players** | Half in the deed, half with players whose makers signed open terms | **Recommended.** Jim's sketch, with offline play and no tracking |
| C. Double seal, a network releases the other half on each play | As token gating does; an escrow of operators outlives the seller | Possible as an extra kind for works that are online anyway. Not the default: no offline play, and a service sees every play |
| D. Hardware-bound | Keys only in chips that prove which player runs | Not in this plan; it gives up player choice and backups |

Jim hasn't picked, and nothing needs it yet. Phase 8's decision record
takes the question up with whatever exists by then, including whether a
standard post-quantum threshold scheme makes C cheaper to run.

## Cost at scale

Phase 8 is not started, so these are for the options if built. "People"
are as in the architecture plan's table.

| Scale | Option B (recommended) | Option C (a release on every play) | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0: nothing is built | $0 | This note: part of 1 session |
| 5x (about 1,000 people) | $0: enrolment is a handful of requests per player maker, inside the bellhop's free plan | $0: about 50,000 requests a day at 50 plays a person, inside Workers' 100,000 a day | Phase 8: about 10 to 15 sessions for B; about 5 more for C |
| 100x (about 100,000 people) | $0 beyond the bellhop figure in the plan (about $20 to $30 a month) | About $45 to $50 a month more: 5 million requests a day is about 150 million a month on Workers Paid ($5 plus about $0.30 a million past 10 million), and it needs two more operators for the escrow | About 1 session a month of upkeep for either |

Tightest free limit: Workers requests a day, and only option C comes
near it.

## Downsides

- **None of the options makes a leak impossible**, and the product must
  never say otherwise.
- **B narrows "any player" to "any signed player".** Enrolment is open,
  but it is a step, and a player whose maker won't sign can't play
  double-sealed works.
- **A players' key is one secret shared by many players.** When one is
  dug out, later releases move to a new key and old ones stay exposed.
- **It all depends on sellers choosing it.** Large rights holders are
  used to option D.

## Sources

Looked up 2026-12-08, from search results:

- ETF shares as book entries: a
  [fund prospectus on the SEC's site](https://www.sec.gov/Archives/edgar/data/1424958/000119312519184551/d771982d497.htm),
  and a [depository letter of representations](https://contracts.justia.com/companies/aberdeen-standard-silver-etf-trust-3594/contract/759927).
- Lit Protocol: [how it works](https://developer.litprotocol.com/v2/resources/howItWorks),
  [introduction to decentralized access control](https://spark.litprotocol.com/introduction-to-decentralized-access-control/).
- Unlock Protocol: [documentation](https://unlock-protocol.gitbook.io/),
  [the protocol for memberships](https://forum.openzeppelin.com/t/unlock-the-protocol-for-memberships/2323).

The rest of the prior art is in
[prior-art.md, section 4](../prior-art.md#4-owning-digital-things).
