# 0002. Internationalization: Fluent strings, per-locale pages, and native reviewers before a language ships

- Status: Proposed
- Date: 2026-12-08
- Deciders: Jim
- Asked by: Jim, 2026-12-08: "On the top of spell check, we should
  probably do a technical design for how we can support
  internationalization (i8n). I would love to have native translations
  in our apps rather than count on google translate or something like
  that to do it."
- Number: project-local, the second in design_system.
- Related: [design_system 0001](0001-privacy-and-consent.md) (what we may
  store on the device, and the standard privacy policy),
  [repo decision 0018](../../../standards/docs/decisions/0018-feature-flags.md)
  (per-user feature flags in the management app),
  [repo decision 0028](../../../standards/docs/decisions/0028-web-checks.md)
  (web checks), [web.md](../../../standards/docs/web.md),
  [name-check.md](../../../standards/docs/name-check.md),
  [user-trust.md](../../../standards/docs/user-trust.md), and the `en-US`
  spell check standard (typos-cli) that the "Add a spell check standard
  for all apps" thread is adding in parallel.

## Context

Every app we ship is `en-US` only, and that text is in the code:
`rsx!` text nodes, `<title>` and meta tags in `index.html`, and footer
labels in `design_system_dioxus`. Nothing marks a string as user-facing,
so nothing can find it, count it or translate it. A visitor who doesn't
read English (`en`) today gets the browser's machine translation, which garbles
product terms ("Bear Down"), mistranslates short UI labels that have no
context, and can't fix grammar we build from pieces in code
(`format!("{n} games")`).

What we have to work with:

- **Two kinds of web app.** Prerendered sites built by a Rust binary with
  `dioxus-ssr` (`jimhillr/www`, `me`, `sponsor`), and client-side Dioxus
  0.7 web apps served as a single `index.html` plus WebAssembly on
  Cloudflare Pages (`bear_down/web`, `cookbook/web`, `cookbook/manage`,
  `sparkhill/blue_eel`, `pane/web`, `cahokia/web`). `cahokia` is pinned to
  an older Dioxus (AGENTS.md), so anything we build must not need a
  newer one.
- **One shared UI library**, `design_system_dioxus`, whose components
  (`SiteFooter`, `ThemePicker`, the consent banner, the standard privacy
  page) appear in every app. Their strings should be translated once.
- **Rules that shape the answer:** Rust only, files before databases,
  free tiers, apps never link to GitHub, the privacy rules in design_system
  0001, products are separate companies (each owns its strings), and user
  trust first. A wrong translation of a privacy policy or a payment page
  is a user-trust problem, not a cosmetic one.
- **Size of the job now:** the user guides alone hold about 11,500 words
  across 12 projects (`wc -w` on `docs/user/`, 2026-12-08: Bear Down
  2,705, Blue Eel 2,447, Controlled Chaos 1,359, cookbook 1,126 and so
  on). UI strings are not counted yet because they aren't marked; a fair
  guess is 1,000 to 3,000 words a web app, so about 20,000 to 40,000
  words for one more language across today's apps.

## Options

### Message format and library

| Option | What it is | For | Against |
| --- | --- | --- | --- |
| **A. Fluent** (`fluent-bundle` 0.16, `fluent-syntax`) | Mozilla's format, used in Firefox; `.ftl` files, pure Rust | Translators add plural, gender and case variants in their own file without a code change ("asymmetric localization"); CLDR plurals built in; readable diffs; a parser we can run in `chores` | Smaller tool ecosystem than gettext; dates and numbers need help from elsewhere |
| B. gettext (`.po` files, `gettext-rs`) | The classic Unix format | Every translation tool and agency reads `.po` | Binds to the C library (not pure Rust, awkward in WebAssembly); English string as key breaks when copy is edited; weaker plurals |
| C. `rust-i18n` (YAML key-value) | Simple macro over YAML | Tiny, easy | No grammar features; plurals and variants go back into code, which is where machine-translation-quality grammar comes from |
| D. ICU MessageFormat 2 | Unicode's new standard | The future standard | No stable Rust implementation we could find on 2026-12-08; revisit when ICU4X ships one |

**Choose A.** It is the only option where a native speaker can make the
grammar right without asking an engineer, which is the point of Jim's
ask. Fluent's syntax is close enough to MessageFormat 2 that a later
move, if ever needed, is mechanical.

### Dioxus integration

`dioxus-i18n` wraps Fluent for Dioxus and the Dioxus 0.7 guide points to
it, but its releases we could find target Dioxus 0.6, and cahokia is
pinned older still. **Choose a thin crate of our own**,
`design_system_i18n` in `design_system/i18n/`, of a few hundred lines
over `fluent-bundle`, that works with any Dioxus we pin and with plain
`dioxus-ssr` rendering. Re-evaluate `dioxus-i18n` if it covers every
Dioxus version we use.

### Who translates

| Option | Quality | Cost now (one language, ~30,000 words) | Speed |
| --- | --- | --- | --- |
| Browser machine translation (today) | Poor for UI, no context | $0 | Instant |
| E. Agent drafts only | Good, not native-checked | $0 beyond Claude Code | Hours |
| **F. Agent drafts, a native speaker reviews every string before it ships** | Native | $0 with volunteer reviewers, about $600 to $3,000 with a paid proofreader at $0.02 to $0.10 a word | Days |
| G. Professional translation from scratch | Native | About $3,000 to $9,000 at $0.10 to $0.30 a word | Weeks |

Rates are from published rate surveys and agency pages checked
2026-12-08 (translation $0.07 to $0.30 a word, proofreading from $0.02
and often about half the translation rate); they vary a lot by language.

**Choose F.** The agent draft carries the context a translator would
otherwise ask for (where the string shows, its screenshot, the product
glossary), so review is the expensive human step and the cheapest one.
Nothing reaches users in a language until a native speaker has signed off
on it; drafts are visible only to reviewers. Whether reviewers are paid
or volunteers is Jim's call (open question 2); a paid one is a new vendor
and money, so it needs his sign-off under the vendor rule either way.

## Decision

1. **Fluent, one source locale.** Every user-visible string lives in a
   Fluent file. `en-US` is the source locale and the only one engineers
   and agents write by hand. Locale codes are BCP 47 (`es`, `pl`,
   `pt-BR`, `ar`).

2. **Where the files live.** Each app owns its strings, beside its code:
   `<app>/locales/<locale>/<feature>.ftl` (for example
   `bear_down/web/locales/es/schedule.ftl`). Shared component strings
   live in `design_system/i18n/locales/` and are translated once for all
   apps. One file per feature or page keeps files small so parallel PRs
   don't collide ("Small files" in AGENTS.md). Each app also has
   `locales/glossary.toml`: names never translated (Bear Down, Blue Eel,
   jimhillr) and the agreed translation of recurring terms per locale.
   Product names follow the name check, not translation.

3. **`design_system_i18n` crate.** It loads bundles, falls back along a
   chain (`es-MX` to `es` to `en-US`), and gives Dioxus a `use_i18n()`
   hook and a `tr!(id, args)` macro, plus a plain function for
   `dioxus-ssr` builds. A build script reads the `en-US` files and
   generates one Rust constant per message id with its argument names,
   so a misspelt id or a missing argument fails to compile instead of
   showing a raw key. `en-US` is compiled into the binary; other locales
   are separate static files (see 5).

4. **URLs: one URL per language, `en-US` unchanged.** `en-US` stays at
   the root, so no existing URL changes. Each other shipped locale is a
   path prefix on the app's own origin: `/es/`, `/pl/`, `/pt-br/`
   (lowercase; region only where a language ships more than one
   variant). Every page carries `<html lang dir>`, `hreflang` alternates
   for each shipped locale plus `x-default` pointing to `en-US`, and
   each locale appears in the sitemap (WEB-1xx). No query strings, no
   cookies, no subdomains per language.

5. **Prerendered per locale.**
   - *Prerendered sites* (`dioxus-ssr` builds) loop over the shipped
     locales and write `dist/<prefix>/...` for each, translated in the
     HTML itself, so search engines and agents read it without
     JavaScript (WEB-2xx).
   - *Client-side apps* get one `index.html` per locale
     (`dist/es/index.html`) with the translated `<title>`, description,
     `lang` and `dir` and a `_redirects` rule (`/es/* /es/index.html
     200`), so first paint, link previews and search results are in the
     right language before the WebAssembly loads. The app fetches
     `/locales/<locale>/<hash>.ftl` from its own origin, cached as
     immutable. `en-US` pays nothing extra.

6. **Locale detection: offer, never redirect.** The URL decides the
   language, always. A first visit to an `en-US` page from a browser
   whose `navigator.languages` matches a shipped locale shows a small
   dismissible offer in that language ("Ver en español"); choosing it or
   dismissing it is saved under `jimhillr.locale.v1` in `localStorage`, a
   preference the visitor set, so strictly necessary under design_system
   0001 and listed in each app's `docs/privacy.toml`. A language picker
   in `SiteFooter` switches at any time. No server-side
   `Accept-Language` redirect: it would need a Worker in front of every
   Pages site, it confuses crawlers and shared links, and it takes the
   choice away from the visitor.

7. **Plurals, dates, numbers, money, time zones.** Plurals and
   variants are Fluent selectors with CLDR categories, so `one`, `few`
   and `many` are the translator's to fill in. Dates, times, numbers and
   currency go through one `design_system_i18n::format` module with two
   backends behind one API: in the browser it calls the browser's own
   `Intl` through `js-sys` (no locale data shipped), and in prerender
   builds it uses ICU4X 2.x with compiled data for the shipped locales
   only. Times are shown in the visitor's time zone with the zone named
   (Bear Down kickoffs). Code never builds a sentence from pieces or
   formats a number with `format!`.

8. **Right-to-left and scripts.** `dir="rtl"` comes from the locale.
   design_system CSS moves to logical properties (`margin-inline-start`,
   `inset-inline-end`, `text-align: start`); `base.css` has five
   physical ones today. Directional icons mirror in RTL. Fonts: our
   self-hosted fonts are Latin subsets only, so each locale names the
   subsets it needs (`latin-ext` for Polish, a Noto face for Arabic or
   CJK) and the build ships only those. No locale ships until its script
   renders in every theme.

9. **Pseudo-locales from day one.** `chores i18n pseudo` generates two
   locales that are never shipped: `en-XA` (accented and 40% longer,
   bracketed, to find hard-coded strings and clipped layouts) and
   `ar-XB` (mirrored, RTL, to find layout that assumes left-to-right).
   Playwright screenshots of each app in both run in CI, so most i18n
   bugs are caught before any translator is involved.

10. **The translation workflow.**
    1. An engineer or agent adds or edits an `en-US` message. The
       spell check covers it (see 13).
    2. `chores i18n check` (in every app's CI) marks the message's other
       locales stale: each locale has a small review file per Fluent file
       (`schedule.review.toml`) holding, per message, the hash of the
       `en-US` text it was translated from, its state (`draft` or
       `reviewed`), the reviewer's handle and the date.
    3. The `translate` agent skill drafts the stale messages for every
       locale being worked on, with the glossary, the comment beside the
       `en-US` message and a screenshot of where it shows, and marks them
       `draft`.
    4. A native reviewer reviews in context: drafts show to reviewers
       only, behind a per-user feature flag (repo decision 0018). At
       first the reviewer gets a review sheet (`chores i18n export`,
       one row per message with the `en-US` text, draft, context and a screenshot
       link) and an agent applies the answers (`chores i18n import`).
       Later a review page in pane lets them approve or edit each string
       in place and writes signed data commits, the same path as other
       pane data.
    5. Only `reviewed` messages reach users. In a shipped locale an
       unreviewed message falls back to `en-US` and `chores i18n status`
       lists it, so a new feature never waits on a translator and never
       shows an unreviewed draft.
    6. A locale ships (is listed in the app's `docs/i18n.toml`
       `shipped`) only when every message and page in the app is
       reviewed, its script renders in every theme, and Jim approves the
       PR that adds it. Reviewers are credited by handle on the app's
       credits page if they want to be.

11. **Long-form content.** User guides, the privacy policy and other
    prerendered pages are translated as whole Markdown files
    (`docs/user/es/README.md`) whose front matter holds the hash of the
    `en-US` text they came from, so the same stale check applies. Until a
    lawyer reviews a translated privacy policy or payment terms, the
    page says that the `en-US` version governs, and links it.

12. **Checks.** `chores i18n check` fails CI when a Fluent file doesn't
    parse, a message in another locale uses an argument the `en-US` message
    lacks, a locale misses a plural category its language needs, a
    shipped locale has a message or page that isn't reviewed and isn't
    allowed to fall back, or a review file names a message that no
    longer exists. `chores i18n strings` counts text literals left in
    `rsx!` and HTML per project and ratchets the count down to zero the
    way the quality ratchet does, from a baseline in `docs/i18n.toml`.
    `chores site-check` checks `lang`, `dir` and `hreflang` on every
    prerendered page.

13. **Spell check fits around this.** The spell check standard (typos-cli,
    from the parallel thread) checks `en-US`: Rust code and the
    `en-US` Fluent files. The repo's typos config excludes every
    `locales/<locale>/` folder except `locales/en-US/`, and translated
    Markdown under `docs/user/<locale>/`. Translated text is checked by a
    per-language spell check later (phase 8): `spellbook`, a pure-Rust
    Hunspell reader, with each language's Hunspell dictionary, run by
    `chores i18n spell`. The native reviewer is the real check; the
    spell check only catches slips.

14. **Which languages, and when.** No language is added by default.
    Jim picks each language for each product (open question 1), from
    who the product serves and what Cloudflare Web Analytics shows of
    visitor countries (we don't log `Accept-Language`). A language added
    to a product is one of its promotion-gate facts, not a repo-wide
    switch.

## Phase 1 as built (2026-12-24)

The [design_system_i18n](../../i18n/README.md) crate follows points 1 to 3,
with these details settled while building it:

- **`en-US` needs no Fluent code.** The build script writes a message of
  plain words and arguments out as Rust. Fluent is linked only by an app
  that has a plural or a function in its `en-US` text, or loads another
  locale. Release wasm of Bear Down web with the four shared components
  moved, Brotli at quality 4 (which matches what Cloudflare serves):

  | Build | Raw | Compressed | Added |
  | --- | --- | --- | --- |
  | Before | 1,301,330 B | 492,186 B | |
  | `en-US` written out as Rust | 1,317,696 B | 499,086 B | 7 KB |
  | Fluent linked | 1,381,019 B | 522,176 B | 30 KB |

  WEB-304 allows 600 KB of JavaScript and wasm. Blue Eel's first visit is
  about 576 KB on 2026-12-24, so it can take the 7 KB but not the 30 KB:
  it needs room, or Fluent in a split file, before it uses a plural or
  ships a language. Cookbook (about 807 KB) and Cahokia (about 1,005 KB)
  are over the budget already.
- **Each message carries its own `en-US` text**, so a shared component works
  in an app that sets nothing up, and nobody registers catalogs.
- **`tr!(msg::ID, name = value)`** takes a generated constant and named
  arguments, all checked at compile time. `tr_in!` is the same for code
  with no Dioxus page.
- **Direction marks only in right-to-left text.** Fluent can wrap each
  argument in invisible isolation marks; `en-US` text has none.
- **The privacy policy stays Markdown** (point 11). The page around it, its
  title and tables, is in Fluent.
- The words of the other shared components are still in code:
  [to-do](../../issues/i18n-shared-components-remaining-words.md).

## Consequences

- Every app's strings move into Fluent files over time. The first apps
  converted run only `en-US` plus the pseudo-locales, which already pays
  off: a full inventory of what users read, one place for the spell
  check to look, and layout tests for long and RTL text.
- `en-US` users see nothing different and download nothing more.
- Adding a language to an app becomes a reviewer's work, not an
  engineer's: no code change, one `docs/i18n.toml` line, and Jim's
  approval.
- Each shipped language multiplies prerendered pages and review work for
  that app, so languages are added per product, deliberately.
- `design_system` grows one crate; `chores` grows an `i18n` command with
  its subcommands in their own modules.

## Phases

Each phase is an issue file, epic "Internationalization".

1. `design_system_i18n` crate: Fluent loading, fallback, `use_i18n`,
   `tr!`, generated message ids, SSR helper; the design_system
   components' own strings in `en-US`.
2. `chores i18n check`, `status`, `pseudo` and `strings`, with the
   pseudo-locales.
3. Logical CSS properties in design_system, the font subsets per
   locale, and the RTL pseudo-locale screenshots in every theme.
4. Pilot: move Bear Down web's and `jimhillr/www`'s strings into
   Fluent (`en-US` and pseudo-locales only), with per-locale
   `index.html`, `hreflang` and the footer language picker.
5. The `format` module: dates, numbers, money and time zones (browser
   `Intl` and ICU4X).
6. The translation workflow: review files, `translate` skill,
   `chores i18n export` and `import`, the reviewer feature flag.
7. First real language, once Jim picks it and how reviewers are found:
   a human task with its runbook to engage the reviewer.
8. Per-language spell check with `spellbook`.
9. The in-context review page in pane.

## Open questions for Jim

1. **Which language first, and for which product?** Recommendation:
   Spanish (`es-US`) for Bear Down first (Chicago's largest language after
   English), with Polish (`pl`) as a strong second for the same audience. Blue
   Eel's lessons are English (`en`) letters and words, so a new language there
   is new lesson content (letters, words, stroke order), a product
   decision beyond translating its buttons.
2. **Where do native reviewers come from?** Volunteers we credit ($0,
   slower and less reliable), a paid freelance proofreader (about $600 to
   $3,000 a language now, a new vendor needing your sign-off), or people
   you know. Recommendation: start with someone you know or a volunteer
   for the pilot language, and decide on paid review once a product has
   revenue.
3. **Should an unreviewed string in a shipped language show the agent's
   draft or `en-US`?** Recommendation: `en-US` (as written above),
   because the point is that nothing unreviewed reaches users.

## Cost at scale

Words per language are about 30,000 now (12 user guides plus about 10
web apps' UI). "Paid" assumes a proofreader at $0.02 to $0.10 a word for
the first pass, then about 5% of words changing each month.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 27 (10 web apps), en-US only | $0 with volunteer reviewers; with one paid language about $600 to $3,000 once, then $30 to $150 a month | Cloudflare Pages 20,000 files a deployment: each language adds one copy of an app's pages, still far below it | About 9 sessions for the phases, then about 1 session a language a product to draft |
| 5x | 135 (50 web apps) | $0 volunteer; about $3,000 to $15,000 once and $150 to $750 a month for each paid language across all apps | Pages builds and CI minutes grow with pages per language; a few minutes a build | Drafting is per changed string, so a fraction of a session inside each feature's work |
| 100x | 2,700 (1,000 web apps) | $0 volunteer; about $60,000 to $300,000 once and $3,000 to $15,000 a month for each paid language across all apps, so paid review only for products whose revenue covers it | Pages file limit per app still fine; review throughput, not hosting, is the limit | Same per string; reviewer coordination becomes the work |

Hosting stays $0: translated pages and `.ftl` files are static files on
the same Pages projects. The crates (`fluent-bundle`, `fluent-syntax`,
ICU4X, `spellbook`) are free and open source.

## Downsides

- **Reviewers are the bottleneck.** A language with no reliable reviewer
  falls behind `en-US` and drifts to pages mostly in `en-US`; the status
  command makes that visible, and the fix is fewer languages, not
  unreviewed ones.
- **Two formatting backends** (browser `Intl` and ICU4X) can disagree
  in small ways between a prerendered page and the same page after the
  app loads. Tests compare both for each shipped locale.
- **WebAssembly size.** `fluent-bundle` and its plural rules add to
  every client app's download; phase 1 measures it against the
  WEB-3xx budgets before any app adopts the crate.
- **Our own Dioxus glue** is code to keep. It is small, and it avoids
  being stuck on one Dioxus version.
- **Agent drafts can be confidently wrong**, especially in idioms and
  sports slang. The native review exists for exactly this, and the
  draft is never shown to users.
