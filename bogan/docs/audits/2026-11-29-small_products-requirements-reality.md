# Bogan: requirements against reality

- Actor: small_products
- Audit: requirements-reality
- Target: bogan
- Date: 2026-11-29
- Commit: `a363c79` (GitHub mirror of `main`)

## Since last look

First look at bogan. This actor skipped it this morning (its my_lang
report says a requirements audit of bogan "would find nothing new",
because bogan has no code and no `docs/requirements.md` yet). This run
audits what bogan does have in place of requirements: the product brief
Jim approved on 2026-11-28, his answers to the executive review that day,
and the phase issue files that are meant to turn them into requirements,
code and evals. The question is whether the planned requirements and work
would deliver what was decided, and whether the plan matches the repo's
rules today.

## Scope

- Every file in `bogan/` (README, CONTRIBUTING, `mise.toml`,
  `royalty.toml`, `docs/cost.toml`, `docs/threat.toml`, the brief and all
  eight issue files).
- The executive review in `docs/reviews/2026-11-28-bogan/` and Jim's
  answers in it.
- The standards the brief and issues depend on: `evals.md` (requirements,
  evals, checks), `product-lifecycle.md` (stages, gate G2), decisions
  0020, 0021, 0029 and 0031, the jimhillr.com plan, `web.md`,
  `security.md` (surfaces), `free-tiers.md` and `radar/limits.toml`,
  `standards/docs/decisions/README.md`, and every other file in the repo
  that names bogan.
- The `evals-results` branch: `badges/bogan.svg` says "0%, no
  requirements", which is true.

## Findings

1. **Listing photos would publish makers' locations for good (privacy,
   priority).** The brief says Bogan publishes a seller's name and town on
   purpose and nothing more, and that the public repo keeps everything in
   history. But nothing strips photo metadata: a phone photo of a workshop
   carries its GPS position in EXIF. The brief and
   `first-version-phase-2-photo-checks.md` resize photos *at build time*,
   which is after the commit, so originals and their metadata would be in
   history, and the brief's 45 MB repo estimate (150 KB a photo) assumes
   resized photos are what is committed. No photo is committed yet, so no
   end user is at risk today.
   [first-version-photo-metadata.md](../../issues/first-version-photo-metadata.md)
2. **The planned requirements miss journeys and Jim's own answers.**
   `first-version-phase-1-requirements.md` lists seven promises, all about
   listing content. Gate G2 in `product-lifecycle.md` wants a `must` per
   main journey, and the brief has journeys it leaves out: browse and
   filter by evidence, report a listing, apply to sell. Jim's 2026-11-28
   decisions (curation before publishing, a documented making hop on a
   seller's first listing, invite-only) and the brief's personal-data
   promises (consent, removal, names staying in history) have no
   requirement either, so nothing would ever eval them. The issue now
   lists them (edited in this patch).
   [first-version-phase-1-requirements.md](../../issues/first-version-phase-1-requirements.md)
3. **The evidence levels can't be enforced as specified.** The trust model
   is that only a curator sets `documented` or `verified`, but the brief's
   schema lets any hop claim `evidence = "verified"` with no record behind
   it, and its example names the checker two ways (`by = "jim"`,
   `by = "curator"`). Jim's rule that a seller's first listing needs a
   documented making hop can't be checked either, because a listing has no
   date to tell which is first. `buy_url` has no validation.
   [first-version-evidence-records.md](../../issues/first-version-evidence-records.md)
4. **The seller form contradicts Jim's answer.** Answering the executive
   review on 2026-11-28, Jim said "reports and the seller form wait for
   the support library". The brief ("until then by a link to contact
   Jim") and `first-version-phase-3-first-sellers.md` ("a contact link
   before that") still plan a contact link first. Both are corrected in
   this patch.
   [first-version-phase-3-first-sellers.md](../../issues/first-version-phase-3-first-sellers.md)
5. **The catalog site plan misses the web rules and the subdomain rule.**
   `first-version-phase-2-catalog-site.md` predates or skips `web.md`: a
   new site starts with no baseline, so it needs prerendered content,
   `robots.txt`, `sitemap.xml`, `llms.txt` and JSON-LD from its first
   deploy. It also fixes the address as `jimhillr-bogan.pages.dev`, which
   the brief's question 4 chose on the same day decision 0029 (accepted)
   started every project on `<name>.jimhillr.com`; the jimhillr.com plan
   doesn't list bogan. The review's outbound-link recommendation is in no
   issue.
   [first-version-site-web-rules.md](../../issues/first-version-site-web-rules.md)

## Smaller notes

- `propose-payments-decision.md` put Bogan's payments decision in
  `standards/docs/decisions/`; decisions that belong to one project live
  in its own `docs/decisions/` (the decisions README). Corrected in this
  patch.
- Hops name third parties (the brief's example names a sawmill and a
  maker by name). Consent in the brief covers sellers only; a supplier who
  is a person, such as a farmer, didn't agree to be published. Folded into
  finding 2.
- The phase 1 requirements issue asks for an eval on every `must` "to be
  written in later phases". Until then each `cargo` eval matches no test,
  so `evals check` warns EVL-003 for each one; expected, and only a
  warning until the evals plan's phase 4.
- `docs/cost.toml` (reviewed 2026-11-26) predates the brief. It is right
  for today ($0, nothing runs) and phase 2 already says to update it.
- `docs/threat.toml` is still the placeholder; phase 1 adds the
  seller-data surface. Photo metadata (finding 1) belongs in it too.
- The brief's "1 of 25 budgeted" Pages projects reads as if the budget
  were empty. The repo has seven Pages sites today, and the jimhillr.com
  plan counts 27 projects against that budget of 25 once every project
  has a site. Not a bogan problem, but worth the cost actor's look.
- The phase 1 issues are `priority`, as Jim answered on 2026-11-28; the
  rest are `backlog`, as planned.

## Already tracked

- No requirements or evals: `first-version-phase-1-requirements.md`.
- No user guide: `write-user-guide.md` (baseline in
  `standards/user-docs.toml`).
- Docs-only `ci` checks nothing: `deploy/issues/docs-only-ci-checks-nothing.md`.
- No `docs/project.toml` with plane, kind and stage:
  `issues/planes-rename.md`, `issues/product-promotion-phase-1-stage-field.md`.
- Reports wait on the support library: decision 0020's phases 1 to 5 are
  all open (`issues/user-feedback-phase-*.md`), as the review said.

## Not checked

- The live site: nothing is deployed, and this sandbox's proxy refuses
  `*.pages.dev`, so even a 404 couldn't be confirmed.
- `mise` isn't installed in this sandbox, so the issue check ran as
  `bash standards/scripts/issues.sh --check` (passed), and
  `mise run //:audit` didn't run.
- The name question (Bristlecone Market) and seller supply, which are
  Jim's.
