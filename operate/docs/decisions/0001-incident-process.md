# 0001. One incident process for everything we run or depend on, on any forge

- Status: Accepted (Jim, 2026-11-29 02:59 UTC, "Accept as written" on the decision card)
- Date: 2026-11-29
- Deciders: Jim
- Number: project-local, like forge/docs/decisions and deploy/docs/decisions
- Procedure: [incident response runbook](../runbooks/incident-response.md)
- First use: [2026-11-28 GitHub suspension](../incidents/2026-11-28-github-suspension.md)
- Amended by: [operate decision 0005](0005-three-alarm-levels.md) (proposed): SEV1 is a high page, SEV2 a low page, SEV3 a light on pane, and no page goes through a forge or by email (point 7)
- Builds on: repo-wide decision 0023 (observability: the watchdog Worker and GitHub Mobile paging; it landed later as [operate decision 0002](0002-observability.md)), forge decision 0001 (every git host is a dumb pipe), deploy decision 0001 (CD in one place, `chores deploy freeze`)

## Context

Jim, 2026-11-29:

> In our operate domain we should design and plan a process for dealing
> with incidents. Today was technically our first incident. Github was
> suspended and caused a big problem. We should have a procedure for an
> incident including open, identify root cause remediation, postmortem,
> and follow-up actions.

On 2026-11-28 at about 14:05 UTC GitHub suspended `jimhillr-agt`. No user-facing site went down, but every merge, review and deploy path stopped for about 12 hours. Recovery moved work to GitLab, rebuilt CI there, mirrored GitLab main to GitHub for deploys, and ran out of GitLab CI minutes. It worked, but nothing said who was in charge, where the record lived, or how to ask Jim for help. Several threads asked Jim for steps on their own, one at a time, and some steps changed after he was told he was done.

Decision 0023 covers the first minutes (a watchdog notices, GitHub Mobile pages Jim) but not what happens after the page. It also assumes GitHub: the page is a GitHub issue, and the watchdog's own heartbeat is a GitHub Actions job. Yesterday's incident was GitHub itself, so that pager would have gone down with the thing it was paging about.

## Decision

1. **An incident is any unplanned event that stops or degrades something jimhillr runs or depends on, for end users or for us.** That covers a product outage, a leak of end users' data, and the platforms we build with: a forge account suspended, CI minutes gone, deploys stopped, a vendor limit hit. Jim's word "technically" is the test: if it stopped work and needed a recovery, it was an incident.

2. **Three severities**, set when the incident opens and changed as we learn more:

   | Severity | Means | Example | Urgency (decision 0023) |
   | --- | --- | --- | --- |
   | SEV1 | End users can't use a product, or their data, privacy or accounts may be exposed (a risk-domain event) | A site down for 10 minutes, a leaked token that can read user data | High: pages Jim's phone now |
   | SEV2 | Delivery is stopped or a product is degraded, with no data exposure | No host can merge or deploy; the forge account is suspended | High in working hours, otherwise low |
   | SEV3 | Something internal is degraded and a workaround exists | One CI job flakes; a nightly run fails | Low: issue, no push |

   Any SEV1 that touches end users' data also follows the risk domain's rules (`risk/`), and is never discussed in a public issue before it is fixed.

3. **Seven stages, each with an exit check.** The step-by-step version is the [runbook](../runbooks/incident-response.md).

   | Stage | What happens | Done when |
   | --- | --- | --- |
   | 1. Open | Anyone (a watchdog alert, an agent, Jim) declares it. An incident record file is written, one thread becomes the incident commander, and work that would make it worse stops. | Record exists, commander named, Jim told once |
   | 2. Stabilize | Stop the damage: freeze deploys or writes, save unfinished work as bundles, keep live sites up. No root-cause work yet. | Nothing is getting worse |
   | 3. Identify root cause | Evidence first (errors, times, counts), then five whys and contributing factors. Say what is known and what is a guess. | A root cause the evidence supports, or "unknown" with what would prove it |
   | 4. Remediate | Restore service, with the full recovery planned and dry-run before Jim is asked for anything. All of Jim's steps go in one ordered playbook. | Service restored and verified by a check, not by an assumption |
   | 5. Resolve | The check passes, the page is closed, temporary workarounds are listed with when they come out. | Record status `resolved` (or `mitigated` while a workaround carries it) |
   | 6. Postmortem | Blameless write-up in the record: impact, timeline, root cause, what went well, what made it harder, and what it cost in money and in Jim's time. Within 2 days for SEV1 and SEV2, a short note for SEV3. | Postmortem merged |
   | 7. Follow-up | Every action becomes an issue file in the project that owns it, in the epic `Incident <date> <slug>`. The record lists them. | Every follow-up is done or consciously dropped, then the record is `closed` |

4. **One incident commander, one voice to Jim.** The thread that declares the incident is its commander until it hands over by name. Only the commander asks Jim for anything about the incident. Other threads send their findings and needs to the commander, never to Jim. This is the main lesson of the first incident: Jim had to follow several threads asking for overlapping steps.

5. **Jim gets one clear step at a time, from a plan that is already tested.** Before the first ask, the commander writes the whole sequence of human steps into the incident's playbook, checks each one that can be checked without Jim (lint, dry run, a sandbox), and only then asks for step 1. Never call a step the last one unless the steps after it have been run. If the plan must change, say so plainly, say why, and give the new full list (Jim, 2026-11-29: "give Jim ONE clear next step at a time; plan the full sequence and test before asking").

6. **The record is a file, and it lives wherever writes still work.** Each incident is one Markdown file, `operate/docs/incidents/<YYYY-MM-DD>-<slug>.md`, in the format in [docs/incidents/README.md](../incidents/README.md). It lands on main like any doc. When no forge accepts merges (the first incident), the commander keeps it in project files (`/mnt/project-files/operate/incidents/`) and opens the MR on the first host that works. Its id is its file name, so two incidents on one day never clash, like issue files (decision 0006).

7. **Multi-forge paging.** This amends [operate decision 0002](0002-observability.md) (decided as repo-wide 0023):
   - **The incident record is the source of truth; a forge issue is only the page.** 0023's `incident` issue stays, but on whichever host is primary in forge's host list, through a sender per host: the `jimhillr-alerts` App on GitHub (GitHub Mobile push), an issue that mentions Jim's GitLab account on GitLab (email and a GitLab to-do), and a Forgejo issue later. The watchdog tries the primary host's sender, then the next host's, so a dead forge can't swallow its own page.
   - **A page that doesn't need a forge.** High-urgency pages also send an email from the watchdog through Cloudflare Email Workers (`send_email` to Jim's verified address, free on every plan). That needs Email Routing on a Cloudflare zone, so it waits for jimhillr.com (decision 0031). Until then, a forge page plus the agent-detected path below.
   - **The forges are watched too.** The watchdog checks each host's public status and our repository on it (no token, read only). An agent that gets a suspension, a revoked token, a quota error or a rate-limit answer from any host stops writing to it and declares an incident at once (stage 1). That is how the first incident was found, and it is now the rule rather than luck.
   - **The watchdog's watcher stays off the forges' paid minutes.** 0023's hourly heartbeat job runs on GitHub Actions, which is free on a public repo. It never moves to GitLab's scheduled pipelines, where 24 runs a day would use most of the 400 free minutes. If GitHub is down, the watchdog still pages; only its own heartbeat is lost.

8. **Agents run the process; Jim decides.** Agents declare, command, write the record, the postmortem and the follow-ups. Jim sets severity when he disagrees, approves anything that can't be undone, and approves the postmortem MR. Routine parts (writing a new record, adding a timeline line, listing open incidents and their follow-ups) become `chores incident` commands, so tokens go to the thinking.

9. **Incidents show up where Jim already looks.** The weekly human digest and pane's Health page list open incidents and overdue follow-ups. A quarterly drill rehearses one failure (a forge lost, a token revoked, a limit hit) so the runbook is tested before it is needed.

10. **Reviewer.** Changes to this process, to severities or to who is paged are `operate-reviewer` changes (Jim for now), like the rest of `operate/` under decision 0023.

## Options considered

- **No written process, fix each incident as it comes.** What we had. Rejected: the first incident shows the cost, mostly in Jim's time and patience.
- **A vendor incident tool (PagerDuty Free incidents, incident.io, FireHydrant, Rootly).** Rejected for now: new vendors, and their records live outside the repo. PagerDuty Free stays the first pager to revisit under 0023.
- **Incidents as forge issues** (0023 as written). Rejected as the record: tied to one host, and lost with it. Kept as the page.
- **Severity by blast radius only (users affected).** Rejected: the first incident affected no end users but stopped all delivery. Delivery stops are SEV2 on purpose.

## Cost at scale

| Scale | Money | What binds | Build effort |
| --- | --- | --- | --- |
| Now (about 30 projects) | $0. Records are files, pages are forge issues and free email. | Nothing. A few incidents a month. | About 3 MRs: this one, the `chores incident` commands, and the pager senders with 0023's phase 2 |
| 5x (about 150 projects) | $0. More incidents, same tools. | Cloudflare Email Workers send limits (well above a few pages a day); Jim's attention, which the one-voice rule protects | Same |
| 100x (about 3,000 projects) | $0 for the process. A paid pager (PagerDuty or similar, about $20 to $40 a user a month) only if Jim wants escalation to calls or a second person on call. | Jim alone can't be on call; this needs people, not money | A rota and handover rules, one more MR |

## Downsides

- **More writing per incident.** A SEV3 note is a few lines, but SEV1 and SEV2 postmortems take a thread an hour or two of credits.
- **One commander is a single point of failure.** If its thread stalls, the incident stalls. The runbook lets the coordinator name a new commander after 30 minutes of silence.
- **Email paging waits for a zone.** Until jimhillr.com is on Cloudflare, a total forge outage can only reach Jim through the agents noticing it.
- **GitLab pages are email, not push.** GitLab has no official mobile app, so a page while GitHub is down is slower to notice. Revisit 0023's pager choice if one is missed.

## Revisit

- After the third incident, or in the first quarterly drill: are the severities and exit checks right?
