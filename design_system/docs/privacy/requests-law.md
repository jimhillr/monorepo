# What people can ask of us, by law

The kinds of privacy request and inquiry the law makes us handle, as
checked on 2026-12-24 for
[risk decision 0005](../../../risk/docs/decisions/0005-privacy-requests-are-self-service.md).
Its sister page, [law.md](law.md), covers when storage needs consent.

**This is a working summary for engineers, not legal advice.** Nobody who
wrote it is a lawyer. The questions a lawyer must answer are listed at
the end and in
[the human task](../../../issues/human/review-privacy-request-handling-with-a-lawyer.md).

## How far to trust each row

The session that wrote this could not open any government or regulator
site (its network refused all of them), so no official text was read
directly on the day. Every row carries one of three marks:

| Mark | Meaning |
| --- | --- |
| **A** | A search on the day returned the official text or an official page saying this |
| **B** | Only secondary sources (law firms, vendors) say this; the official text was not seen |
| **C** | Written from the author's knowledge of the law's text; not checked on the day |

Re-reading every row against the official text is a to-do
([privacy-law-recheck](../../../risk/issues/privacy-law-recheck.md)), and
this page has a review date on pane so it can't go stale unseen.

## The short version

1. **Six things a person can ask about their own data**, under nearly
   every law: see it, get a copy, correct it, delete it, stop or limit a
   use (including taking back consent), and opt out of selling, sharing
   or targeted ads (which we never do).
2. **Three people can ask for someone else**: a child's parent, an
   agent the person appointed, and a school for its pupils.
3. **Four things arrive that are not requests**: a complaint, a letter
   from a regulator, a legal demand (subpoena, warrant, court order,
   preservation letter) and a report about safety or security.
4. **Doing it in the app is allowed everywhere, and the EU text
   encourages it.** No law we found requires a person in the loop when
   the app can do the thing.
5. **The app can't be the only door in the EU and UK.** A request is
   valid however it reaches us. California's rules let a business answer
   "use the form". So one standard answer is a fine first answer to
   everyone, as long as the request stays on the clock and a person
   picks it up when the app can't serve it.
6. **Size exempts us from most US state laws, but not from the ones
   about children and pupils**, and not from the EU or UK rules.
7. **Products are separate to a user, not to the law.** One operator is
   one controller, so a request sent to one product about another still
   counts and must be answered (C).

## Which laws reach us

| Law | Reaches us today? | Why | Mark |
| --- | --- | --- | --- |
| COPPA Rule, 16 CFR part 312, amended 2025 ([90 FR 16918](https://www.federalregister.gov/documents/2025/04/22/2025-05904/childrens-online-privacy-protection-rule): in force 23 June 2025, full compliance due 22 April 2026) | **Yes, Blue Eel.** No size limit | It covers any operator of a service directed to children under 13 or that knows it collects from one. Blue Eel treats every learner as a child | A |
| FERPA, 34 CFR part 99 | **Probably not since 2026-12-30.** Blue Eel has no school accounts: a parent shares their own learner with a teacher | It binds schools that take federal money, not us. A school may hand pupils' records to a vendor only as a "school official" under its direct control (section 99.31(a)(1)(i)(B)), so the school's contract passes its duties to us | A for the 45 days; C for the rest |
| California SOPIPA, Business and Professions Code [22584](https://law.justia.com/codes/california/code-bpc/division-8/chapter-22-2/section-22584/), and about 40 states' pupil privacy laws like it | **Maybe, Blue Eel's educators.** No size limit | They cover operators of services used and marketed for K-12 school purposes | A for 22584's delete rule; B for the other states. Lawyer |
| CCPA as amended by CPRA, Civil Code 1798.100 on, and its regulations (11 CCR 7000 on) | **No.** We follow it as the US bar anyway | A "business" has gross revenue over $26,625,000 ([$28,488,750 from 1 January 2027](https://www.cppa.ca.gov/regulations/cpi_adjustment.html)), or handles 100,000 Californians' data a year, or earns half its revenue selling data. We do none | A for the threshold; B for the 2027 figure |
| Other US state privacy laws (about 20 in force, 24 passed) | **No, with two to check** | Most need 100,000 residents' data (35,000 in Maryland, Delaware, New Hampshire and Rhode Island). Texas and Nebraska exempt small businesses. Check: Connecticut's 2026 amendments are reported to drop the threshold for anyone handling sensitive data, which includes a known child's; and New York's Child Data Protection Act (in force 20 June 2025) covers services directed to minors with no size test that we found | B. Lawyer |
| GDPR (EU and EEA) | **Assume yes** ([law.md](law.md) already does) | Article 3(2): it reaches a controller outside the EU that offers services to people there or monitors them. Blue Eel's guardian sign-up is open only in the United States, which narrows this for children's data; the free sites serve anyone. No exemption for small controllers from any right | C |
| UK GDPR and Data Protection Act 2018, amended by the Data (Use and Access) Act 2025 | **Assume yes** | Same test as the EU | C |
| CAN-SPAM, 15 U.S.C. 7704 | **Not today** | It covers commercial email. We send only sign-in, account and notice mail. It applies the day we send a newsletter or sponsor appeal | C |

## What a person can ask about their own data

"Our bar" is the strictest rule in the row, which every product meets for
every person wherever they live.

| Ask | EU and UK | California (the US bar) | Other US states | Our bar |
| --- | --- | --- | --- | --- |
| See what we hold and why | GDPR article 15: the data, why, who gets it, how long, where it came from | 1798.110, 1798.130: categories and the specific pieces | Access, in all of them | Show everything we hold, with the reason for each kind |
| Get a copy to take away | Article 20: a common machine-readable format, for data they gave us by consent or contract | Portable and readily usable format | Portability, in nearly all | One export button: JSON, with files as they are |
| Correct it | Article 16 | 1798.106 | In nearly all | Edit in place |
| Delete it | Article 17 | 1798.105. From 1 January 2027 SB 923 widens it to data collected "about" a person, and online-only businesses must offer a web form, not only an email address | In all | **Delete my account**, **Delete my data here**, and the device button ([PRIV-201 to 204](../../../standards/docs/privacy-promises.md)) |
| Take back consent | Article 7(3): as easy as giving it | Opt-in consents can be withdrawn | Same | **Privacy choices**, on every page |
| Object to a use, or pause it | Articles 21 and 18 | Limit use of sensitive data (1798.121) | Opt out of profiling with legal effects | Privacy choices; pause in Blue Eel; nothing we do rests on "legitimate interest" except counts with no identifier |
| Opt out of selling, sharing, targeted ads | Not applicable (needs consent first) | 1798.120, 1798.135; Global Privacy Control must be honored | Same, with universal opt-out signals | We never do any of it; GPC and Do Not Track are honored anyway |
| Not be decided about by a machine alone | Article 22 | New rules on automated decisions, phasing in from 2027 | Profiling opt-outs | We make no such decisions; the policy says so |
| Be treated the same after asking | Implied | 1798.125 | In all | A promise, not a request |
| Appeal a refusal | Complain to a data protection authority (article 77); we must say so when we refuse (article 12(4)) | No appeal step | Most require an appeal inside the company, answered in 45 to 60 days, with a pointer to the attorney general | A refusal says why, how to ask a person to look again, and where to complain |
| Stop marketing email | Article 21(2) | | CAN-SPAM: within 10 business days | An unsubscribe link in any mail that isn't about the account |

Marks: the EU column is C (GDPR's text has not changed since 2016). The
California column is A for sections 7020(a) and 7021 and for the statute
sections named, B for SB 923 ([TrustArc](https://trustarc.com/resource/california-sb-923-ccpa-deletion-webform-requirements/),
signed 27 September 2026). The other states are B.

## Who can ask for someone else

| Who | Law | What they can ask | How we must check them | Mark |
| --- | --- | --- | --- | --- |
| A parent of a child under 13 | COPPA section 312.6 | A description of what kinds of data we collected; to review the child's data; to refuse further collection or use; to have it deleted. We may then end the child's service | For review: "ensure that the requestor is a parent of that child, taking into account available technology", without undue burden on the parent. An operator who follows reasonable procedures in good faith is not liable for a wrong disclosure (312.6(b)). The rule sets no deadline | A |
| A parent, in the EU and UK | GDPR article 8 and the child's own rights | The parent acts for a child too young to act alone. Consent ages run from 13 to 16 by country; 13 in the UK | "Reasonable efforts" to check parental responsibility (article 8(2)) | C |
| An agent the person appointed | CCPA regulations section 7063; some states for opt-outs only; GDPR allows it in practice | Whatever the person could | Signed permission, and we may make the person confirm it with us directly | C |
| A school, for its pupils | FERPA 99.10 (the school must give a parent access within 45 days); SOPIPA 22584(d) (we delete a pupil's data when the school asks); the FTC's school guidance (a school may consent for parents for school use only, and we must give the school the review and delete rights) | See, correct, delete, for its own pupils | The school is the customer with an account. A parent who asks us directly is sent to the school, which owns the record | A for 99.10 and 22584(d). B for the FTC guidance: the 2025 amendments left school consent out of the rule, and the guidance dates from 2014-15. Lawyer |

## Not requests, but we must handle them

| What arrives | Rule | What it needs | Mark |
| --- | --- | --- | --- |
| A complaint about how we handled data (UK) | Data Protection Act 2018 section 164A, added by the Data (Use and Access) Act 2025 section 103, in force 19 June 2026 | Every controller, no exemptions: an easy way to complain, an acknowledgment within 30 days, action without undue delay, and the outcome told to the person | B ([CMS](https://cms.law/en/gbr/legal-updates/data-use-and-access-act-2025-new-statutory-rules-on-handling-data-protection-complaints-from-19th-june-2026)) |
| A complaint, anywhere else | No fixed rule. A person can go to a regulator at any time | Answer it. An ignored complaint is how a regulator's letter starts | C |
| A regulator's letter | GDPR article 31 (cooperate) and 58; FTC and state attorney general demands | A person, at once. Each letter states its own deadline | C |
| A legal demand: subpoena, warrant, court order, preservation letter | Stored Communications Act, 18 U.S.C. 2702 and 2703, among others | A person and usually a lawyer. Never hand data over on an email's say-so; preserve what is named; check the document is real | C. Lawyer |
| A report of abuse or danger to a child | 18 U.S.C. 2258A: a provider that learns of apparent child sexual abuse material must report it to NCMEC | A person, at once | C. Lawyer |
| A security report | Our own [security.txt](../../../risk/docs/security.txt) | Goes to `security@`, not here ([security-inbox](../../issues/security-inbox.md)) | |

## Deadlines

| Law | Acknowledge | Answer | Extension | Mark |
| --- | --- | --- | --- | --- |
| GDPR and UK GDPR, article 12(3) | | One month from receipt, counted in calendar months | Two more months for complex or many requests, told within the first month | C |
| CCPA regulations section 7021 | 10 business days, saying how we verify and when to expect an answer | 45 calendar days from receipt, "regardless of time required to verify" | 45 more, with notice and a reason | A |
| Other US states | | 45 days | 45 more | B |
| COPPA 312.6 | | None stated | | A |
| FERPA 99.10 (the school's duty) | | 45 days | | A |
| UK complaints | 30 days | "Without undue delay" | | B |

**Our bar: acknowledged at once by the automatic answer, done at once in
the app, and anything a person must do is done within 28 days.** Twenty
eight, not thirty, because a calendar month can be 28 days: a request
received on 31 January is due on 28 February.

## Checking who is asking

| Situation | Rule | Our bar | Mark |
| --- | --- | --- | --- |
| Signed in to the account the request is about | CCPA regulations sections 7060 and 7061: a password-protected account's own sign-in may verify a request, and the business should make the person sign in again before disclosing or deleting. GDPR article 12(6) allows asking for more only where there are "reasonable doubts" | Signing in is the check. A sign-in older than an hour signs in again before export or delete (PRIV-201) | C |
| An email that says "this is my account" | An email proves nothing about who sent it. GDPR article 12(6): we may ask for what we need to confirm identity. EDPB Guidelines 01/2022 (version 2.1) are reported to say the clock pauses while we wait for it, if we ask without delay | The automatic answer **is** the identity step: sign in and press the button, or reply and a person finds another way. Mail from the account's verified address that passes DMARC shows control of that mailbox, which is worth exactly as much as a verified email in the app, and no more | B. Lawyer |
| We can't tell whose data it is | GDPR article 11: rights to see, correct, delete and port don't apply to data we can't tie to a person, unless they give us what we need to find it | Say so plainly. Bear Down's feedback carries no ID, so nobody's can be found | C |
| Parent of a child | COPPA 312.6(a)(3), above | In the app, the guardian who gave verified consent is the parent. Outside it, a signed parent form, as Blue Eel's consent already uses | A |
| Identity documents | GDPR's data minimization; EDPB guidance discourages copies of ID | Never ask for ID by email. The automatic answer already tells people not to send it | B |

## Can the app be the only way?

| Where | The rule | Mark |
| --- | --- | --- |
| EU | Recital 63 encourages "remote access to a secure system" giving people their data directly, and article 12(2) says we must "facilitate" rights. But EDPB Guidelines 01/2022 are reported to say a person need not use the channel we choose: a request sent to any official contact point counts, and only one sent to a random or plainly wrong address may be ignored | C for the GDPR text; B for the guidelines ([EDPB page](https://www.edpb.europa.eu/our-work-tools/our-documents/guidelines/guidelines-012022-data-subject-rights-right-access_en)) |
| UK | Same. The ICO's guidance has long said a request is valid however it is made, and a form can be offered but not required | C |
| California | Regulations section 7020(a): a business that operates only online and deals with people directly need offer only an email address (a web form too from 2027, SB 923). Section 7020(e) is reported to say that when a request arrives another way, the business either treats it as properly made or tells the person how to make it properly. A 2026 version adds that an inbox nobody reads may break the rule | A for 7020(a); B for 7020(e) and the rest |
| COPPA | The operator must provide "a means" of review. It names no channel | A |

So: pointing people to the app first is fine everywhere. In the EU and UK
the request has still been made, the clock is running, and we must act if
the person can't or won't use the app.

## Watch

Re-check these before relying on this page.

- **EU Digital Omnibus.** Would change how abusive access requests are
  treated, among much else. Not law: the Council agreed its position on
  21 October 2026 and the Parliament has not (B).
- **California SB 923**, in force 1 January 2027 (B).
- **California automated-decision, risk-assessment and audit
  regulations**, phasing in from 2026 to 2028. They bind "businesses"
  only.
- **California AB 1043**, the Digital Age Assurance Act, from 1 January
  2027: app developers must take age signals from operating systems and
  app stores. Whether a web app is in scope is a lawyer's question (C).
- **Connecticut's 2026 amendments and New York's Child Data Protection
  Act**, for Blue Eel (B).
- **The FTC and school consent.** The 2025 rule set the question aside
  pending changes to FERPA's regulations (B).
- **State app-store and age-verification laws** (Utah, Texas, Louisiana
  and others), several in court.

## Questions for a lawyer

1. Is an automatic answer that says "sign in and press the button, or
   reply and a person will help" a sound identity step under GDPR
   article 12(6), so that a request nobody follows up may be closed?
2. Do we need an EU or UK representative (article 27), given the
   "occasional processing" exemption?
3. Which US state children's and pupil laws bind Blue Eel at our size
   (Connecticut, New York, SOPIPA and its copies)?
4. For a parent whose child is in another adult's account: what proof is
   enough, and may or must we tell the account's holder?
5. What must a school's terms say so that FERPA and COPPA requests from
   parents can be sent to the school?
6. Who is the "controller" while there is no company, only Jim?
7. What is our procedure for subpoenas, warrants and child-safety
   reports, and where can legal papers be served?

## Sources

Official texts named above, none opened on the day:
[16 CFR 312.6](https://www.ecfr.gov/current/title-16/chapter-I/subchapter-C/part-312/section-312.6),
[34 CFR part 99](https://www.ecfr.gov/current/title-34/subtitle-A/part-99),
[CCPA regulations](https://cppa.ca.gov/regulations/),
[GDPR](https://eur-lex.europa.eu/eli/reg/2016/679/oj),
[Data (Use and Access) Act 2025](https://www.legislation.gov.uk/ukpga/2025/18),
[EDPB Guidelines 01/2022](https://www.edpb.europa.eu/our-work-tools/our-documents/guidelines/guidelines-012022-data-subject-rights-right-access_en).

Secondary sources used for B rows:
[CMS on UK complaints](https://cms.law/en/gbr/legal-updates/data-use-and-access-act-2025-new-statutory-rules-on-handling-data-protection-complaints-from-19th-june-2026),
[TrustArc on SB 923](https://trustarc.com/resource/california-sb-923-ccpa-deletion-webform-requirements/),
[Pillsbury on the 2027 CCPA threshold](https://consumer-protection-dispatch.pillsburylaw.com/calprivacy-ccpa-fines-revenue-threshold-2027/),
[Jones Day on the COPPA amendments](https://www.jonesday.com/en/insights/2025/05/ftc-finalizes-amendments-to-coppa--rule),
[Mintz on the FTC's school guidance](https://www.mintz.com/2014/04/ftc-updates-coppa-faqs-to-address-education-space/),
[Arthur Cox on the EDPB draft guidelines](https://www.arthurcox.com/knowledge/edpb-draft-guidelines-on-data-subject-access-requests-dsars-key-points/),
[Osborne Clarke on the ICO's stop-the-clock rule](https://www.osborneclarke.com/insights/ico-introduces-stop-clock-measure-data-subject-access-request-deadlines),
[Morgan Lewis on new state laws](https://www.morganlewis.com/pubs/2026/07/new-us-state-consumer-privacy-laws-what-businesses-should-know),
[cybertide.eu on the Digital Omnibus](https://www.cybertide.eu/library/blog/gdpr-digital-omnibus-status-one-year-on).
