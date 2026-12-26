# Cahokia requirements

What Cahokia promises the people who use it to see their family's history.
The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-11-26 from `core/README.md`, the
`Family tree visualization` epic in `core/issues/`, the
[OIDC error plan](plans/2026-11-prod-oidc-error.md) and the existing tests.
Cahokia has no deep review yet, so these are a first guess at Jim's intent.
Its colors are left out: the design system migration
(phase 3 of the [design system plan](../../design_system/docs/plans/2026-11-design-system.md)) will replace
the current earthy palette.

## CAHO-001: A family tree is drawn so anyone can read it

- Priority: must
- Why: Seeing a family at a glance is the point of Cahokia.
- Accept: the family tree page draws every person as a box with their name
  and years; parents sit above their children and spouses side by side;
  lines join parents to children and spouses to each other; a long name is
  shortened with the full name on hover; a wide tree scrolls inside its own
  box instead of widening the page; until a user enters their own family,
  the made-up sample family is shown.

## CAHO-002: Odd or broken family data never breaks the tree

- Priority: should
- Why: Real family records have gaps, cycles and remarriages, and one bad
  record must not hide everyone else.
- Accept: a parent cycle, a person who is their own parent, a relationship
  to someone missing, and people with no relatives are all laid out without
  a crash; the layout is the same whatever order people were added in.

## CAHO-003: Anyone can sign in from any page

- Priority: must
- Why: A family's own tree will be private to the people signed in.
- Accept: every page shows a "Sign in with jimhillr" button and never a
  sign-in error;
  signing in from any page sends Auth0 the site root as the redirect URL,
  which is one of the Cahokia application's Allowed Callback URLs.

## CAHO-004: The site loads only what it needs

- Priority: should
- Why: Family data is personal, so the page must not run scripts from
  anywhere else.
- Accept: the Content Security Policy blocks every source by default and
  allows only the site itself, Auth0, WebAssembly and the fonts it uses.

## CAHO-005: It is easy to move around the site

- Priority: should
- Why: The tree, the history of Cahokia and the about page should be a
  click apart.
- Accept: a menu button opens and closes the sidebar, which is hidden by
  default, stays open while moving between pages, and links to the family
  tree.

## CAHO-006: The same family tree on web, desktop and mobile

- Priority: should
- Why: Jim wants the tree on his phone and his laptop, not only in a
  browser.
- Accept: the desktop and mobile apps have the same family tree page as the
  web app, drawn from the same shared component.

## CAHO-007: A person can explore the tree around one relative

- Priority: could
- Why: In a large family, people want to follow one line.
- Accept: the tree can be panned and zoomed, and picking a person
  highlights their ancestors and descendants.

## CAHO-008: The desktop app signs in through the browser

- Priority: should
- Why: A family's own tree will be private on desktop too, and a native
  app must never ask for a password itself (RFC 8252).
- Accept: Login opens the system browser at Auth0 and waits on a loopback
  port; while it waits the button is disabled and says to finish in the
  browser; afterwards the navbar shows the user's name (never their Auth0
  ID) and a Sign out button, or a short message and Login again when
  sign-in failed; the session lives only in memory.

## CAHO-009: The iOS app signs in through the browser

- Priority: should
- Why: A family's own tree will be private on phones too, and a native
  app must never ask for a password itself (RFC 8252).
- Accept: Login opens Auth0 in the system browser with PKCE and the
  redirect URI `com.jimhillr.cahokia://callback`, which the iOS app
  registers; while it waits the navbar says to finish in the browser and
  offers Cancel; a callback with the wrong `state` is refused; afterwards
  the navbar shows the user's name (never their Auth0 ID) and Sign out, or
  a short message and Login again; on Android, Login says sign-in isn't
  available yet; the session lives only in memory.

## CAHO-010: A family's tree is seen only by the people its owner invites

- Priority: must
- Why: A family tree is private family history, and relatives never
  agreed to be in someone else's tree, so nobody should stumble on it.
- Accept: a tree a family enters is private from the moment it is saved,
  with no public setting turned on by default; only its owner and the
  signed-in people the owner invited can open it, and the owner can take
  an invitation back; anyone else, signed in or not, gets the same "not
  found" answer as for a tree that doesn't exist, so a tree's existence
  never leaks; the made-up sample family stays the only tree anyone can
  see without an invitation.

## CAHO-011: Living relatives are protected

- Priority: must
- Why: Trees name living people, often children, with their birth dates,
  which are the answers to many identity checks.
- Accept: a person counts as living when they have no death date and
  were born under 100 years ago, or when neither date is known; a living
  person's name and years appear only to signed-in members of the tree,
  and anyone else sees "Living person" in their place; a living person's
  full birth date (day and month) is never shown, sent to the browser or
  put in an export, only the year, and only to members.

## CAHO-012: A family can take its tree away and delete everything

- Priority: must
- Why: The data is the family's, not Cahokia's, and they must be able to
  leave with it and leave nothing behind.
- Accept: the owner can download the whole tree as a GEDCOM file that
  other genealogy apps open; the owner can delete a tree, and anyone can
  delete their own account and every tree they own, from the app without
  asking anyone; deleting really removes the rows from the database at
  once (not a "deleted" flag), the user guide says when backups holding
  them expire, and after that no copy is left.

## CAHO-013: Family data never leaves Cahokia's own store

- Priority: must
- Why: Every copy of family data outside the store is one more place it
  can leak from or be sold from.
- Accept: family data lives only in Cahokia's own tenant-scoped tables
  ([decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md)),
  which one export can move out; no name, date, relationship or note from
  a tree is written to a log, an error report, web analytics or session
  replay, or put in a page address or a page title; any analytics or
  replay tool on the tree pages masks all text and the drawn tree, and
  starts only after the sign-in `code` and `state` are gone from the
  address.
