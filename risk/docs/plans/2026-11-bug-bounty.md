# Plan: a bug bounty program in the risk domain

- Decision: [risk 0001](../decisions/0001-bug-bounty-program.md) (accepted)
- Asked by: Jim, 2026-11-28
- Domain: risk (end users' privacy, data and security). Owner:
  `threat-reviewer` (Jim, decision 0019).

## Phases

| Phase | What | Needs | Money |
| --- | --- | --- | --- |
| 0 | Jim reviews decision risk 0001 (he chose self-run with a 1% revenue share, risk reports only) | Jim | $0 |
| 1 | `SECURITY.md` becomes the policy below; hall of fame page; `security.md` section | A docs merge (GitLab is fine) | $0 |
| 2 | `security.txt` gets `Policy:` and `Acknowledgments:`; SEC check that both are there | Code merges, and the jimhillr.com zone (decision 0031) for `security@` | $0 |
| 3 | `standards/money/bounty-shares.toml` and the monthly accrual in `cost money`; triage runbook in `standards/docs/runbooks/` | Code merges | $0 |
| 4 | Program opens: the policy says shares are live | Phases 1 to 3 | At most 1% of revenue |

Until `security@jimhillr.com` works (it waits on the zone move), the policy
sends reporters to GitHub private vulnerability reporting on
`jimhillr/monorepo`, as decision 0003 says. The rewards are the same
whichever channel a report comes in on.

## Triage runbook (short form)

1. **Acknowledge** within 5 business days with the template "Thanks, we've
   received report YYYY-NN and will reply with a severity call within 10
   business days."
2. **Reproduce** against the deployed site. No working proof: send the
   "needs a proof" template and close it.
3. **Sort.** Is it a risk report (harm to end users' privacy, data,
   accounts, sign-in or identity)? If not, thank them, say regular bugs are
   unpaid, and file it as a normal issue. If it is, score it with CVSS 4.0
   adjusted for end-user impact to order the fix, and tell the reporter it
   will earn a share once fixed.
4. **Fix.** Start a thread with only what it needs. The PR or MR describes
   the bug in general terms.
5. **Disclose** when the fix ships or at 90 days: an advisory in
   `standards/docs/security/advisories/YYYY-NN.md`, a CVE if the code is
   used by others, a hall of fame line if the reporter wants one.
6. **Record the share** after the advisory: a `[[share]]` entry in
   `standards/money/bounty-shares.toml` with the advisory, the researcher's
   handle (or `anonymous-N`) and the fix month. `cost money` accrues it for
   12 months.
7. **Pay** each quarter once a researcher is owed $10 or more: GitHub
   Sponsors one-time payment (or another method Jim signs off). Ask for a
   W-9 or W-8BEN first if this pushes them to $600 or more in the year.
   Record the `[[payment]]` with the
   [record-actual-spend runbook](../../../standards/docs/runbooks/record-actual-spend.md).

## Draft policy

This is the text `SECURITY.md` would carry once decision risk 0001 is accepted.
The safe harbor wording is adapted from the
[disclose.io core terms](https://github.com/disclose/dioterms) (CC0).

> # Security policy and bug bounty
>
> We want to hear about anything that could hurt the people who use our
> sites: their privacy, their data, their accounts or their identity. We
> share our revenue with people whose reports of those problems lead to a
> fix.
>
> ## How to report
>
> Email **security@jimhillr.com** (an age public key for encrypted reports
> is below). Until that address is live, use **Report a vulnerability** on
> the Security tab of `jimhillr/monorepo` on GitHub. Don't open a public
> issue, pull request or merge request.
>
> Include what is affected, steps to reproduce against the live site, and
> what an attacker could do to a user with it. If you found a leaked secret,
> say where it is, but don't paste it.
>
> ## Scope
>
> In scope:
>
> - Every site and Worker we deploy: `*.jimhillr.com`,
>   `jimhillr-*.pages.dev`, `*.jim-hill-r.workers.dev`.
> - Sign-in, sessions and access control on those sites.
> - User data we store or send on (our D1 and R2 data, our PostHog
>   configuration).
> - Secrets leaked in the repository on any of its hosts.
> - Published packages built from this repository.
>
> Out of scope:
>
> - Third-party services themselves (Auth0, Cloudflare, PostHog, RapidAPI,
>   GitHub, GitLab). Report those to their own programs.
> - Denial of service, load testing, or anything that degrades a site.
> - Social engineering, phishing, or physical attacks.
> - Missing headers, cookie flags or best practices with no shown impact on
>   a user.
> - Self-XSS, clickjacking on pages with no sensitive action, rate limits
>   with no shown impact, and version banners.
> - Scanner or AI tool output without a working proof against our deployed
>   code.
>
> ## Rules
>
> - Test only with accounts you own. Never access, change or keep another
>   person's data. If you reach someone else's data by accident, stop, don't
>   keep a copy, and tell us.
> - Use the smallest proof that shows the problem.
> - Give us time to fix it before you tell anyone (see Disclosure).
> - One problem per report.
>
> ## Rewards: a share of our revenue
>
> Rewards are only for risk reports: problems that could harm the people
> who use our sites (their privacy, data, accounts, sign-in or identity, or
> a security hole that leads there). Regular bug reports, like a broken
> feature or layout, are welcome and thanked, but unpaid; open an issue for
> those.
>
> We set aside 1% of our revenue each month for the people whose risk
> reports led to a fix. Each fixed report earns a share for the 12 months
> starting the month its fix ships. Each month, that month's 1% is split
> equally across every share that is active: if ten reports are earning,
> each gets a tenth of 1%. The first valid report of a problem gets the
> share; duplicates get credit. Our revenue is public in the financial
> ledger, and today it is small, so a share may be worth little or nothing
> for now. Credit in the advisory and the hall of fame comes right away.
>
> We pay each quarter once you're owed $10 or more, by GitHub Sponsors
> one-time payment or another method we agree on. US researchers paid $600
> or more in a year need to send a W-9 first, and others a W-8BEN. We can't
> pay people in countries under US sanctions, or members of the
> maintainer's family.
>
> ## What to expect
>
> - A first answer within 5 business days.
> - A valid-or-not call within 10 business days.
> - A fix within 30 days for critical and 60 days for high, where we can.
> - Credit, if you want it, in the advisory and the hall of fame.
>
> ## Disclosure
>
> We publish an advisory when the fix ships, or 90 days after your report,
> whichever is first. Please wait for that before you publish. If we need
> longer, we'll tell you why and agree a date with you.
>
> ## Safe harbor
>
> If you make a good faith effort to follow this policy, we consider your
> research authorized. We won't take legal action against you or support
> one, and we waive our terms of service and acceptable use rules for that
> research. If a third party takes legal action against you over research
> that followed this policy, we will make it known that your work was
> authorized. If you're unsure whether something is allowed, ask us first
> at the address above.
