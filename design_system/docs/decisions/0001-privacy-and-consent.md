# 0001. Privacy: one standard policy, store only what we must, and ask only when we have to

- Status: Proposed
- Date: 2026-12-05
- Deciders: Jim
- Asked by: Jim, 2026-12-05: "We should probably design a reusable cookie
  consent feature into our design system. I know we don't use cookies and
  should try hard not to, but we need to comply by the law in in the EU
  and other regulations.", then: "I think we should just have a standard
  privacy and data usage policy in our design system and link to that."
- Number: project-local, the first in design_system.
- Related: [policy.md](../privacy/policy.md) (the standard policy text),
  [law.md](../privacy/law.md) (when consent is needed),
  [inventory.md](../privacy/inventory.md) (what we store today), repo
  decision [0001](../../../standards/docs/decisions/0001-deploy-feedback-loop.md)
  (PostHog replay for real-user review), repo decision
  [0020](../../../standards/docs/decisions/0020-user-feedback-and-support.md)
  (feedback as libraries, each product its own data), repo decision
  [0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  and "Products are separate companies" in AGENTS.md.

## Context

None of our sites sets a cookie. That does not settle it: the EU rule
(ePrivacy article 5(3)) covers any storage on the device, `localStorage`
and `sessionStorage` included, and since EDPB Guidelines 2/2023 also
scripts that make the browser send device details. What decides is the
purpose, not the technology. Strictly necessary storage (sign-in, what the
visitor just did, a preference they set) needs no consent and no banner;
analytics, experiments and session replay do. The details by country are
in [law.md](../privacy/law.md).

The [inventory](../privacy/inventory.md) found three things that need
consent in the EU today:

1. **PostHog on cookbook**: an anonymous visitor id in `localStorage` and
   session replay sent to PostHog's US region. It skips Do Not Track and
   Global Privacy Control visitors, but asks nobody else first. Replay is
   also what California wiretap (CIPA section 631) suits target.
2. **Bear Down's A/B id** (`bear_down.ab_id`), a random id kept all season
   to hold a browser in one arm.
3. **Bear Down's exposure marks** (`bear_down.seen.*` in
   `sessionStorage`), which dedupe measurement events.

A fourth is a judgment call: the **Cloudflare Web Analytics beacon** on
five sites stores nothing and carries no id, but it is a script that
makes the browser send page and timing details.

Everything else we store is strictly necessary or a preference the
visitor set. An issue already plans to copy PostHog replay to pane,
cahokia and bear_down, which would put a banner on each.

Each app also explains its data in its own words, if at all. Bear Down
has a paragraph in its footer and its user guide (PR
[#1143](https://github.com/jimhillr/monorepo/pull/1143)); cookbook has a
privacy note for replay; the rest have nothing. Those notes drift from
the code (#1143 was a fix for exactly that), and none says who runs the
site, the legal basis, the vendors or how to exercise your rights, which
GDPR article 13 asks for even when no consent is needed.

## Options

| Option | What it is | Money a month (10 sites now) | Downsides |
| --- | --- | --- | --- |
| **A. Our own Rust consent feature in the design system** (chosen) | A manifest of what each app stores, a check that keeps it true, and a Dioxus component that asks only for what needs consent and shows nothing otherwise | $0 now, at 5x and 100x | We maintain it; consent is recorded only in the browser |
| B. A consent SaaS (CookieYes, Cookiebot, Usercentrics) | A hosted banner and scanner, loaded as a third-party script | Free tiers cover one domain each (Cookiebot: 50 subpages; CookieYes: 5,000 page views a month); paid plans are about $8 to $10 per domain a month, so roughly $80 to $100 now and $400 to $500 at 5x | A new vendor Jim has not approved, a third-party script on every page that itself stores things, a banner even where nothing needs consent, and JavaScript we don't write |
| C. Remove everything that needs consent and build nothing | Drop PostHog and Bear Down's A/B storage | $0 | Loses real-user replay (repo decision 0001) and Bear Down's experiment; nothing stops the next tracker from slipping in |

A keeps C's spirit as the default (the component renders nothing when
nothing needs consent) while making the exceptions lawful and checked.

## Decision

1. **Store only what the visitor needs, by default.** Every key, cookie
   or third-party script an app uses has one purpose from a closed list:
   - `necessary`: sign-in, security, or what the visitor did and expects
     to find again (a vote, progress).
   - `preference`: a setting the visitor chose on purpose (theme, team).
   - `measurement`: counting or timing visits and events.
   - `experiment`: assigning the browser to an A/B arm.
   - `replay`: product analytics or session recording by a vendor.

   `necessary` and `preference` never need consent. `measurement`,
   `experiment` and `replay` do, with the one exception in point 6.
   Advertising, cross-site tracking and selling data are not on the list
   and are never allowed.
2. **One global bar: the EU's.** We don't detect where a visitor is.
   Detection is itself processing, is wrong for travellers and VPNs, and
   would make each site behave differently by country. Everyone gets the
   same choices.
3. **Each app describes its data in `<project>/docs/privacy.toml`**,
   the one place an app says anything about privacy:
   - `[[stored]]`, one per key or script: the key or host, where it lives
     (`local_storage`, `session_storage`, `cookie`, `indexed_db`,
     `script`), who sets it (us or a named vendor), its purpose, how long
     it is kept, and why, in words a visitor reads.
   - `[[sent]]`, one per kind of data the browser sends: what, to which
     service, why, how long it is kept, and whether it is published only
     as counts (Bear Down's votes and notes, for example).
   - `[[vendor]]`, one per service that processes it: name, role and
     where it keeps data.
   - A short children's note for an app made for learners.

   It lives in the project that owns it (no central list). The consent
   component and the app's privacy page are both built from it.
4. **`chores consent check` keeps the manifest true.** It runs in the
   audit and fails when a web app's Rust or HTML calls a storage API with
   a key, or its Content Security Policy allows a third-party host, that
   its manifest doesn't list. Each app with a `measurement`, `experiment`
   or `replay` entry also gets a Playwright test: a first visit with no
   choice made stores no consent-needing key and requests no
   consent-needing host.
5. **One consent component in `design_system_dioxus`.** The flow is below.
   - `ConsentProvider` reads the manifest at build time. If no entry needs
     consent, it renders nothing and `use_consent(purpose)` is `true` for
     `necessary` and `preference` only. This is the case for most of our
     sites today.
   - Otherwise a non-blocking banner, styled with the design tokens and
     meeting WCAG 2.2 in every theme, offers **Accept**, **Reject** and
     **Choose**, equally prominent, nothing pre-ticked, one toggle per
     purpose the app uses, and plain words from the manifest. The page
     works fully before and after any answer (no cookie wall).
   - **Global Privacy Control or Do Not Track counts as Reject**, and no
     banner is shown.
   - The answer is kept in `localStorage` under `jimhillr.consent.v1`
     (itself `necessary`), with a hash of the app's consent-needing
     entries. Adding one re-asks. Consent lasts 12 months and a refusal 6,
     then the banner asks again.
   - The **Privacy** link in every app's footer (point 8) has the same
     choices under **Privacy choices**. Withdrawing is as easy as
     accepting, and removes the storage keys of the purposes withdrawn.
   - Vendor scripts are loaded by the component, from Rust, only after
     consent for their purpose. No `index.html` or loose JavaScript loads a
     consent-needing script on its own.
6. **Cookieless, first-party, aggregate measurement stays on without a
   banner, with an opt-out.** The Cloudflare Web Analytics beacon and the
   `telemetry` Worker's beacons keep no storage, carry no visitor id, are
   used only by us to improve the site, and are reported only in
   aggregate. That matches the UK's statistical-purposes exception and
   the exemption the EU's Digital Omnibus proposes, though not yet EU law.
   They are listed as `measurement` with `exempt = "aggregate"` in the
   manifest, don't load under Global Privacy Control or Do Not Track, and
   are switched off by the same "Privacy choices" toggle. If the Omnibus
   fails or a regulator says otherwise, they move behind consent by
   changing one field.
7. **No new vendor.** The feature is ours, in Rust, on the design system
   that every app already uses. The vendor register needs no new row.
8. **One standard privacy and data use policy, in the design system.**
   The text is [policy.md](../privacy/policy.md), written once in plain
   words. Each app serves it at `/privacy` on its own origin, with its
   name, its operator and its `privacy.toml` tables filled in at build
   time by `design_system_dioxus` (a `PrivacyPage` route). It is served on
   each app's origin, not linked to one shared page, because products are
   separate companies: each answers its own users for its own data, and a
   product that is promoted or sold keeps its policy. The shared text
   changes in one PR for every app.
9. **Apps link to it instead of explaining.** Every app's footer has one
   **Privacy** link to `/privacy`, from the design system's footer
   component. An app may keep one short line where data is collected
   (beside Bear Down's vote buttons: "Votes are anonymous. Privacy"),
   but no paragraph of its own. User guides link to the page the same
   way. `chores consent check` warns on a web app without a `/privacy`
   route or the footer link.

How the component decides what a visitor sees:

```mermaid
flowchart TD
    accTitle: What the consent component shows
    accDescr: Apps with nothing needing consent show nothing. Otherwise a privacy signal counts as reject, a saved current answer is used, and only then is the banner shown.
    start["Page loads"] --> needs{"Manifest has an entry that needs consent?"}
    needs -- "No" --> none["Show nothing; footer link lists what is stored"]
    needs -- "Yes" --> signal{"GPC or Do Not Track on?"}
    signal -- "Yes" --> reject["Treat as Reject; show no banner"]
    signal -- "No" --> saved{"Saved answer matches the manifest and has not expired?"}
    saved -- "Yes" --> apply["Apply the saved answer"]
    saved -- "No" --> banner["Show the banner: Accept, Reject, Choose"]
    banner --> apply
```

What happens on a first visit to an app that uses session replay:

```mermaid
sequenceDiagram
    accTitle: First visit to an app with session replay
    accDescr: The page works at once; the vendor script loads only after the visitor accepts replay, and the choice is kept in the browser.
    participant V as "Visitor"
    participant A as "App"
    participant S as "Browser storage"
    participant P as "Replay vendor"
    V->>A: "Opens the page"
    A->>S: "Read jimhillr.consent.v1"
    S-->>A: "No answer yet"
    A-->>V: "Page plus banner"
    V->>A: "Accept replay"
    A->>S: "Save the answer and manifest hash"
    A->>P: "Load the vendor script"
    V->>A: "Later: Privacy choices, turn replay off"
    A->>S: "Save the answer and remove the vendor's keys"
```

## Consequences

- **cookbook**: PostHog moves behind consent for `replay`, loaded by the
  component instead of `index.html`. Fewer visitors are recorded, which
  also keeps us further inside PostHog's free 5,000 recordings a month.
  Jim chose to keep it behind consent (open question 1).
- **bear_down**: the A/B id and exposure marks move behind `experiment`
  and `measurement` consent. A browser without consent gets an arm chosen
  per page load, without storage, and sends no exposure events, so the
  experiment counts only fans who agreed. Its footer privacy paragraph and
  the privacy lines in its user guide become a link to `/privacy`, whose
  "What your browser sends us" table comes from `bear_down/docs/privacy.toml`
  with the same facts (votes and notes to the `telemetry` Worker, IP used
  only for rate limits and never stored, notes kept about 90 days, only
  counts published). The vote buttons keep one line: "Votes are
  anonymous. Privacy".
- **The PostHog-everywhere issue** must add the manifest entries and the
  banner to each app it touches; pane is Jim's own tool and needs no
  banner.
- **Sites with only necessary and preference storage** (Blue Eel,
  cahokia, controlled_chaos, pane, the sparkhill site, the preview) show
  no banner, only the footer link to their policy.
- **cookbook's replay note** and any other per-app privacy text are
  replaced by the same link.
- **Consent is recorded only in the visitor's browser.** We can show how
  consent is collected (the component and manifest at each commit in
  git) but not each person's answer. That keeps us free of a consent
  database and its personal data.

## Phases

1. Manifest format and `chores consent check`, with a `docs/privacy.toml`
   for every web app filled from the [inventory](../privacy/inventory.md).
2. The Dioxus consent component and Playwright check, shown on the
   preview site.
3. The standard policy: the `PrivacyPage` route and footer link in
   `design_system_dioxus`, built from [policy.md](../privacy/policy.md)
   and the app's `privacy.toml`, shown on the preview site.
4. bear_down: its privacy paragraph and user-guide lines become the link,
   and the A/B id and exposure marks move behind consent.
5. cookbook: PostHog behind consent, and its
   privacy note becomes the link.
6. The other web apps get the footer link and their `/privacy` page.
7. GPC and Do Not Track skip the Cloudflare beacon on all five sites.

Each phase is an issue file in design_system, cookbook or bear_down.

## Open questions for Jim

1. Keep session replay on cookbook behind a consent banner, or drop it so
   no site needs a banner? **Answered** (Jim, decision card, 2026-12-05
   15:13 UTC): "Keep it, ask consent first".
2. Is the point 6 stance (aggregate cookieless measurement on without a
   banner, with an opt-out) acceptable, or should it wait for consent
   too until the Omnibus is law? **Answered** (Jim, decision card, 2026-12-05
   15:19 UTC): "Keep on, with opt-out".
3. Who is named as the operator in the policy, and which contact address
   it gives for privacy requests? A role address on a jimhillr.com domain
   (such as privacy@) would keep a personal address off every page; it
   needs Email Routing, which is free on Cloudflare. **Answered** (Jim, 2026-12-05
   15:26 UTC: "The privacy email plan seems okay."): the operator is
   "jimhillr" and the contact is privacy@jimhillr.com, forwarded by
   Cloudflare Email Routing.

## Cost at scale

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 27 (10 web apps) | $0 | None used: consent stays in the browser, and `/privacy` is a static route with no Worker requests | About 7 sessions for the seven phases |
| 5x | 135 (50 web apps) | $0 | None used; PostHog's 5,000 recordings a month lasts longer behind consent | A manifest per new app, a fraction of a session each, inside its own work |
| 100x | 2,700 (1,000 web apps) | $0 | None used | Same per app; the check is automatic |

Option B for comparison: about $80 to $100 a month now, $400 to $500 at 5x
and $8,000 to $10,000 at 100x (Cookiebot Premium Lite $8 and CookieYes
Basic $10 per domain, from vendor pages checked 2026-12-05).

## Downsides

- **Legal reading, not legal advice.** The law summary was checked
  against secondary sources on 2026-12-05; the Omnibus and the UK
  guidance are still moving. law.md lists what to re-check.
- **Point 6 is a judgment.** EU regulators could say a cookieless beacon
  needs consent; the fallback is one manifest field per site.
- **A banner costs data.** Replay and the Bear Down experiment will see
  fewer visitors, mostly those who accept.
- **The check reads code, not behaviour.** A storage key built at
  runtime from a format string, or a script injected by a vendor's
  script, can slip past `chores consent check`; the Playwright test is
  the backstop.
