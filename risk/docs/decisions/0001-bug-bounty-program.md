# 0001. A self-run bug bounty that shares 1% of revenue with the people whose risk reports led to a fix

- Status: Accepted (Jim, 2026-11-28: self-run with a 1% revenue share,
  risk reports only; approved the record in MR !18)
- Date: 2026-11-28
- Asked by: Jim, 2026-11-28: "We also need to add a bug bounty program to
  our risk domain." Then: "Self-run with revenue sharing. We would allocate
  at most 1% of our annual revenue toward any identified bugs. So if you
  identify a bug and a change is made, then you get some of the pie. So if
  10 bugs are remediated, then 1/10 of 1% is awarded for each bug. That
  remains the case for 12 months. (ie each bug pays out for 12 months after
  fixed)" And: "For clarity, the bug bounty is only for risk related
  reports. Regular bug repots are unpaid."
- Plan: [2026-11-bug-bounty.md](../plans/2026-11-bug-bounty.md), which
  holds the draft policy text
- Builds on: forge decision 0003 (vulnerability reporting through
  `security@jimhillr.com` and `security.txt`, accepted),
  [0016](../../../standards/docs/decisions/0016-holding-and-handling-money.md) (the financial ledger),
  [0019](../../../standards/docs/decisions/0019-review-roles.md) (`risk-reviewer` (today still named `threat-reviewer`) is Jim),
  [0029](../../../standards/docs/decisions/0029-product-promotion-path.md) (promotion gates)
- Domain: risk (end-user privacy, data and security). Owner:
  `threat-reviewer`.
- Where: the risk domain's own folder, `risk/`. The `threat/` project (the
  threat check) is one part of this domain. First drafted as
  repo-wide 0035 in `standards/`; moved here so the domain owns it (Jim,
  2026-11-28: "We should have things stored in their domains and standards
  should just reference them.").

## Context

The risk domain protects end users: their privacy, their data, their
accounts and their identity. Forge decision 0003 already gives outsiders a
private way to report a hole (`security@jimhillr.com`, routed by Cloudflare
to Jim, plus `/.well-known/security.txt` on every site and GitHub private
vulnerability reporting while GitHub is a host). What it doesn't give them
is a reason to look, a promise that looking is allowed, or a clear answer
about rewards. Today's `SECURITY.md` says "there is no bounty".

A bug bounty adds three things on top of 0003:

1. **A policy**: what is in scope, what testing is allowed, how fast we
   answer, and when a finding is disclosed.
2. **Safe harbor**: a written promise not to take legal action against good
   faith research that follows the policy.
3. **Rewards**: a share of revenue for valid reports that lead to a fix,
   booked in the financial ledger.

What a program must do here:

- **Reports reach Jim only** (0003), never an agent token or a public issue.
- **Cost little and predictably.** Free tiers only (AGENTS.md), and the
  ledger counts only actual spend, so a reward is booked when paid.
- **Work on any git host** (forge decision 0001).
- **Stand up to AI-generated report spam**, which has pushed some open
  source projects to drop their paid bounties.
- **Add no new vendor** unless it is clearly cheaper.

Facts checked on 2026-11-28:

- HackerOne Community Edition is a free Enterprise subscription for open
  source projects, with a 5% processing fee on cash bounties. It requires an
  OSI license, a non-commercial project, a `SECURITY.md`, a HackerOne link in
  the site navigation and a first answer within a week. **We don't
  qualify**: `LICENSE.md` grants no license yet, and the revenue plan
  ([decision 0012](../../../standards/docs/decisions/0012-revenue-and-http-402.md)) makes the products commercial.
- HackerOne paid editions, Intigriti and YesWeHack publish no prices
  ("talk to sales"). Third-party estimates put a small managed program in
  the tens of thousands of dollars a year before any bounty, and HackerOne
  adds a rewards service fee on top.
- disclose.io publishes standard safe harbor and policy text under CC0, so
  we can copy it without a license question.

## Options

| Option | Money a year (now) | New vendor | Triage | Reaches Jim only | Host-neutral | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| **A. Self-run program**: policy in `SECURITY.md`, disclose.io safe harbor, intake from 0003, rewards from a revenue share | At most 1% of revenue. $0 while revenue is $0. | No | Jim, helped by agents on the details he passes in | Yes | Yes | Same channel as 0003. Researchers have no platform reputation to earn, so fewer will look. |
| B. HackerOne Community Edition | $0 platform, 5% on bounties | Yes | HackerOne basic plus Jim | No, the vendor sees every report | Yes | **Not eligible**: no OSI license, and commercial. Would need a license decision and dropping revenue. |
| C. Managed platform: HackerOne paid, Intigriti, YesWeHack, Bugcrowd | Quote only; estimated $15,000 to $50,000+ before bounties | Yes | Vendor triage team | No | Yes | Breaks the free-tier rule. Worth it only at a size where triage alone would take Jim days a month. |
| D. Forge-native reporting only (GitHub PVR, no rewards) | $0 | No | Jim | Yes | No, GitHub only, and the agent account is suspended | Already on through 0003. Not a bounty. |
| E. Thanks-only disclosure program (A without cash) | $0 | No | Jim | Yes | Yes | A hall of fame and an advisory credit. Attracts fewer researchers than cash. |

## Decision

**A: run our own program, built on 0003's intake, and pay researchers from
a revenue share instead of a fixed reward table.**

1. **Policy.** `SECURITY.md` becomes the program policy, the same file on
   every host: scope, rules of engagement, how the revenue share works,
   response targets, disclosure and safe harbor. The draft is in the
   [plan](../plans/2026-11-bug-bounty.md#draft-policy). `security.txt` gets
   `Policy:` pointing at it and `Acknowledgments:` pointing at the hall of
   fame.
2. **Safe harbor.** The disclose.io core terms (CC0), adapted: research that
   follows the policy is authorized, we waive our terms of service for it,
   and we won't take or support legal action over it.
3. **Scope.** Anything that can harm an end user: every deployed site and
   Worker (`*.jimhillr.com`, `jimhillr-*.pages.dev`,
   `*.jim-hill-r.workers.dev`), sign-in and session handling, user data in
   D1, R2 and PostHog as we configure it, and leaked secrets in the repo.
   Third-party services, denial of service, social engineering and scanner
   output without a working proof are out.
4. **The revenue share (Jim, 2026-11-28).**
   - **The pool** is 1% of revenue, the same gross revenue (`income:`
     lines) that sets Jim's salary and the 1% for the Planet in
     [money.md](../../../standards/docs/money.md). It is accrued each month from that month's
     revenue, so it is never more than 1% of a year's revenue.
   - **A share** is earned by each valid report that leads to a merged fix.
     It starts the month the fix ships and lasts 12 months, so a bug fixed
     in March 2027 earns from March 2027 through February 2028.
   - **Each month**, the pool is split equally across every share that is
     active that month. Ten active shares get one tenth of 1% each; one
     active share gets the whole 1%. A month with no active share accrues
     nothing, and the unused 1% stays with the project.
   - **Only risk reports earn a share (Jim, 2026-11-28: "the bug bounty
     is only for risk related reports. Regular bug reports are unpaid.").**
     A risk report shows harm to end users: their privacy, their data,
     their accounts or sign-in, their identity, or a security hole or CVE
     that leads to one. A bug that only breaks a feature, a layout or
     performance is a regular bug report: welcome, thanked, and unpaid, and
     it goes through the normal issue process.
   - **One share per bug.** Duplicates and reports that lead to no change
     get credit only. A report that covers several bugs with one root cause
     is one share.
   - **Rounding.** Shares round down to the cent, and the leftover cents
     stay with the project, so the pool is never more than 1%.
   - Only Jim changes the percentage, the 12 months or the split.
5. **Triage.** Reports reach Jim only. Targets: a first answer within 5
   business days, a valid-or-not call within 10, a fix for critical within
   30 days and high within 60, and disclosure within 90 days or when the fix
   ships, whichever is first. Jim starts a thread with only the details it
   needs; the fix PR describes the bug in general terms (0003). Severity is
   still scored (CVSS 4.0, adjusted for end-user impact) to order the fixes,
   but it doesn't change the share.
6. **CVEs.** A finding in code other people use (a published library, the
   `royalty` crate) gets a CVE: through a GitHub security advisory while
   GitHub is a host (GitHub is a CNA), otherwise the MITRE request form.
   Our own sites get an advisory in
   `standards/docs/security/advisories/YYYY-NN.md`, no CVE.
7. **Ledger.** The share is accrued each month like the salary and the
   Planet's share: `expense:bug-bounty` against
   `liability:bug-bounty:<researcher>`, split across projects by each
   project's revenue that month. It is booked from actual revenue, so it
   stays within the "only actual money" rule. The share list lives in
   `standards/money/bounty-shares.toml`, one entry per fixed bug, naming the
   advisory, never the bug, and added only after the advisory is out:

   ```toml
   [[share]]
   advisory = "2027-03"
   researcher = "anonymous-1"   # or a handle the researcher chose
   fixed = "2027-03"            # first month of the 12
   ```

   `cost money` reads it and writes the accruals. A researcher who asks not
   to be named appears as `anonymous-N`.
8. **Payouts.** The liability is paid from the project's account each
   quarter once a researcher is owed $10 or more (smaller amounts carry
   over), by GitHub Sponsors one-time payment first, because GitHub is an
   approved vendor; any other method is a vendor sign-off. Until the
   separate account exists (0016), Jim pays it, and that payment is booked
   as `liability:owed-to-jim:expenses`, so it is owed back to him.
9. **Guards against spam.** A report needs a working proof against our
   deployed code, and only a merged fix earns a share. Reports that are
   clearly generated without a proof get a short template answer, and
   repeat senders are blocked by an Email Routing rule.
10. **Taxes.** A US researcher paid $600 or more in a year means a
    1099-NEC, so the policy asks for a W-9 (or W-8BEN outside the US) before
    a payment that would cross it. Jim checks this with whoever does his
    taxes. Researchers in sanctioned countries, and Jim's family, can't
    receive shares.

## Cost at scale

The bounty never costs more than 1% of revenue, so it can't push the
project into the red. Report volumes are guesses: we have no numbers for
reports yet, and a public bounty draws more than a disclosure page.

| Scale | Fixed bugs a year (guess) | Money a year | What a share pays | Jim's triage time | Claude effort |
| --- | --- | --- | --- | --- | --- |
| Now (27 projects) | 0 to 3 | 1% of revenue, which is $0 today | Nothing until revenue arrives | 1 to 2 hours a month, mostly invalid reports | About a day: `SECURITY.md`, `security.txt` fields, the hall of fame page, the share file and its accrual in `cost money`, a SEC check |
| 5x (135) | 5 to 15 | At most 1% of revenue | 1% of revenue split 5 to 15 ways | Half a day a month | Nothing extra |
| 100x (2,700) | 50+ | At most 1% of revenue, plus $15,000 to $50,000 for a managed platform (C) if triage moves there | 1% split 50+ ways, so small unless revenue is large | Days a month self-run; near zero with a platform | 1 to 2 days to move intake to a platform |

The trigger to revisit: Jim spends more than a day a month on triage.

## Downsides

- **No cash while revenue is $0.** Researchers who want money now will look
  elsewhere. The policy says so plainly, and credit still comes right away.
- **Equal shares.** A critical account takeover earns the same as a medium
  bug, and many small reports dilute everyone. Weighting shares by severity
  is a later change Jim can make.

- **Spam.** Cash attracts low-quality and AI-generated reports. Mitigation:
  proof required, template answers, blocking repeat senders.
- **Jim is the only triager** (decision 0003 keeps reports from agents).
  Mitigation: the response targets are generous, and the plan's triage
  runbook is short.
- **The ledger is public.** A share could hint at an unfixed bug.
  Mitigation: add it only after the advisory is out.
- **Legal wording.** Safe harbor is a promise from Jim personally until
  there is a company. disclose.io text is widely used, but it isn't legal
  advice.

## Work if accepted

- Issue: rewrite `SECURITY.md` as the policy (draft in the plan), and add
  `standards/docs/security/hall-of-fame.md`.
- Issue: a "Bug bounty" section and rule in `standards/docs/security.md`,
  and the program as a surface in `standards/docs/threat.toml`.
- Issue: `security.txt` template gets `Policy:` and `Acknowledgments:`.
- Issue: `standards/money/bounty-shares.toml` and the monthly accrual and
  payout in `cost money` (code, needs code merges back), plus a "Bounty"
  line in [money.md](../../../standards/docs/money.md)'s rules.
- Human task for Jim: a mail filter and label for `security@`.
