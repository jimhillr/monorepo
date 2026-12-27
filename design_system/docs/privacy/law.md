# When storage needs consent

What the law says about storing or reading things on a visitor's device,
as checked on 2026-12-05 for
[design_system decision 0001](../decisions/0001-privacy-and-consent.md). It is a
working summary for engineers, not legal advice. Where a source was a
secondary summary rather than the law itself, the row says so. Re-check
the "Watch" rows before relying on them.

What people can ask of us (see, copy, correct, delete and the rest) is
on its own page, [requests-law.md](requests-law.md).

## The short version

We serve free sites to anyone, anywhere, so we take the strictest rule
that applies, the EU's, as the bar for every visitor:

1. **Storing or reading anything on the device needs consent**, whatever
   the technology (cookies, `localStorage`, `sessionStorage`, IndexedDB,
   a script that makes the browser send device details), **unless it is
   strictly necessary for something the visitor asked for.**
2. **Strictly necessary** covers sign-in, security, remembering what the
   visitor just did (a vote, a game's progress, items they entered) and a
   preference they set on purpose (theme, team, language).
3. **Analytics, experiments, session replay and anything a vendor stores
   for its own reasons are not strictly necessary.** They need consent in
   the EU, and an easy opt-out (and respect for Global Privacy Control)
   in the UK and US.
4. **Even exempt storage must be explained** in a plain list the visitor
   can find (GDPR article 13). The exemption is from consent, not from
   telling people. That list is each app's `/privacy` page, built from
   the [standard policy](policy.md).
5. **When nothing needs consent, no banner is required.** A banner that
   asks for nothing is noise.

## By jurisdiction

| Where | Law | What triggers consent | Exempt | Our take |
| --- | --- | --- | --- | --- |
| EU and EEA | ePrivacy Directive article 5(3), as each country enacted it | Storing or gaining access to information on the device, personal data or not | Carrying out the transmission, or strictly necessary for a service the user explicitly asked for | The bar for everyone |
| EU and EEA | EDPB [Guidelines 2/2023](https://edpb.europa.eu/system/files/2024-10/edpb_guidelines_202302_technical_scope_art_53_eprivacydirective_v2_en_0.pdf) (v2, October 2024) | Says 5(3) also reaches pixels, tracking links and scripts that make the browser send device information, so "cookieless" is not "consent-free" | Same as above | A cookieless beacon is still in scope |
| EU and EEA | Article 29 WP [Opinion 04/2012](https://ec.europa.eu/justice/article-29/documentation/opinion-recommendation/files/2012/wp194_en.pdf) on the consent exemption | Analytics is not strictly necessary | Input (session) state, authentication, user-centric security, load balancing, user-interface customization set by the user | Our list of what counts as necessary |
| EU and EEA | GDPR articles 4(11), 7 and 13; CJEU Planet49 (C-673/17) | When the stored data is personal: consent must be free, specific, informed, unambiguous and as easy to withdraw as to give; no pre-ticked boxes | Not a consent rule: transparency applies to everything | Equal Accept and Reject, no pre-ticks, withdraw from the footer |
| EU and EEA | GDPR article 3(2) | Applies to us outside the EU when we monitor the behaviour of people in the EU | | Assume it applies |
| EU (Watch) | Digital Omnibus proposal (November 2025) | Would exempt aggregate audience measurement and security from consent. Still in negotiation; vendor summaries from October 2026 disagree on whether the cookie rules move into GDPR (article 88a) or stay in ePrivacy 5(3) | Not in force | Revisit when it is adopted |
| UK | PECR regulation 6, amended by the Data (Use and Access) Act 2025, section 112 and schedule 12 | Same as the EU, with new exceptions. Secondary sources say they took effect on 5 February 2026, with ICO guidance in April 2026 | Strictly necessary, plus statistical purposes (first-party measurement to improve the service, with clear information and a simple way to object), appearance and functionality, security and emergency help | Aggregate first-party measurement is exempt with an opt-out; replay through a vendor still gets consent |
| Switzerland | Federal Act on Data Protection (revFADP) | No opt-in for cookies; information and an opt-out | | Covered by the EU bar |
| California | CCPA as amended by CPRA, regulation 7025 | No opt-in; an opt-out of "selling" or "sharing" (cross-context behavioural ads), and Global Privacy Control must be honoured as that opt-out | Applies above the revenue or data-volume thresholds, which we are under today | Honour GPC anyway |
| California | Invasion of Privacy Act (CIPA) section 631, the wiretap section | Private lawsuits over session replay and chat tools that record what visitors do without prior consent. SB 690 (signed 30 September 2026, effective 1 January 2027, per secondary sources) ends most pen-register (section 638.51) suits but leaves section 631 in place | | Session replay gets consent first, in the US too |
| Other US states | Colorado, Connecticut, Texas, Oregon, Montana, New Jersey, Delaware, Nebraska, New Hampshire, Minnesota, Maryland and others (lists differ by source) | Opt-out of targeted ads and sale; most must honour a universal opt-out signal such as GPC | Thresholds by number of residents, which we are under today | Honour GPC anyway |
| United States | COPPA | Collecting personal information online from children under 13 needs verifiable parental consent | Data that stays on the device (Blue Eel keeps a learner's name only in `localStorage`) is not collected | Keep learner apps collecting nothing; the policy says so |
| Quebec | Law 25, section 8.1 | Technology that identifies, locates or profiles someone must be off by default | | Covered by the EU bar |
| Brazil | LGPD and the ANPD cookie guide (2022) | Consent for non-necessary cookies in most cases | Strictly necessary | Covered by the EU bar |
| India | DPDP Act 2023 and its 2025 rules | Consent-based processing of personal data, with notice | | Covered by the EU bar |
| Japan | APPI, 2022 amendments | A site passing cookie-linked data to a vendor that can tie it to a person needs that person's consent | | Covered by the EU bar |

## What this means for each kind of storage

| Kind of storage | Example | Needs consent? |
| --- | --- | --- |
| Sign-in and security state | `auth_sdk`'s `auth_app_state` in `sessionStorage`, Auth0's own cookies on its domain, Cloudflare's `__cf_bm` or `cf_clearance` | No |
| What the visitor did and expects to find again | Blue Eel's learner progress, a Bear Down vote | No |
| A preference the visitor set on purpose | The design system's `ds-theme`, Bear Down's team | No, but say for how long it is kept |
| Aggregate first-party measurement with no identifier and no storage | The Cloudflare Web Analytics beacon | EU: in scope (EDPB 2/2023), commonly treated as low exposure, not yet exempt by law. UK: exempt with an opt-out. Our stance is in the decision |
| A random id that buckets a browser into an experiment | Bear Down's `bear_down.ab_id` | Yes in the EU |
| Analytics events deduped in storage | Bear Down's `bear_down.seen.*` in `sessionStorage` | Yes in the EU |
| Session replay and product analytics by a vendor | PostHog on cookbook | Yes everywhere we serve |
| Advertising or cross-site tracking | None | Never used |

## Sources

- EDPB, [Guidelines 2/2023 on the technical scope of article 5(3)](https://edpb.europa.eu/system/files/2024-10/edpb_guidelines_202302_technical_scope_art_53_eprivacydirective_v2_en_0.pdf), version 2.0, 7 October 2024.
- Article 29 Working Party, [Opinion 04/2012 on the cookie consent exemption](https://ec.europa.eu/justice/article-29/documentation/opinion-recommendation/files/2012/wp194_en.pdf).
- Digital Omnibus status (secondary): [cookiecrumbs.eu, October 2026](https://cookiecrumbs.eu/blog/digital-omnibus-cookies.html), [continentalbrief.org](https://continentalbrief.org/digital-omnibus-gdpr-cookies-data-act-explained), [simplytics.dev](https://simplytics.dev/blog/digital-omnibus-cookie-consent-exemption).
- UK changes (secondary): [kukie.io](https://kukie.io/blog/uk-data-use-access-act-cookie-exemptions), [policypros.co.uk](https://www.policypros.co.uk/cookie-consent-changes-duaa-guide/), [bratby.law on commencement](https://bratby.law/data-use-and-access-act-2025-commencement/). The statute is on [legislation.gov.uk](https://www.legislation.gov.uk/ukpga/2025/18).
- CIPA and SB 690 (secondary): [Enzuzo](https://www.enzuzo.com/blog/sb-690-and-cipa), [OneTrust](https://www.onetrust.com/blog/cipa-litigation-is-accelerating-what-website-tracking-practices-are-getting-wrong/).
- Universal opt-out signals (secondary): [CookieScript's list by state](https://cookie-script.com/privacy-laws/universal-opt-out-mechanisms-in-us-privacy-laws-gpc-requirements-by-state), [Nelson Mullins](https://www.nelsonmullins.com/insights/alerts/privacy_and_data_security_alert/all/get-to-know-the-global-privacy-control-gpc-state-attorneys-general-remind-consumers-of-their-right-to-opt-out-of-the-sale-or-sharing-of-personal-information).
