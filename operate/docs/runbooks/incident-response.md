# Incident response

The step-by-step procedure from [operate decision 0001](../decisions/0001-incident-process.md). Agents follow it; Jim reads the record and answers one question at a time.

Who it's for: any agent thread that notices an incident, the coordinator, and Jim.
Cost: $0. Permissions: none beyond what the commander already has. Secrets: none, and never paste one into a record.

## 1. Open

Declare an incident as soon as any of these is true. Don't wait to be sure.

- The watchdog sends a high or low page ([operate decision 0005](../decisions/0005-three-alarm-levels.md)).
- A forge answers with a suspension, a revoked token, a quota error (`ci_quota_exceeded`) or a rate-limit response.
- Deploys, merges or CI stop on every host, or a product site is down.
- Anyone suspects end users' data, accounts or privacy are exposed (also follow `risk/`).

Then, in this order:

1. **Stop making it worse.** Stop every write to the broken system. A rate-limited or suspended host gets no retries. The forge write budgets still apply on every other host.
2. **Name the commander.** The thread that declares it is the incident commander. It tells the coordinator in one message: what broke, when, severity, "I'm commander". The coordinator tells other threads to route anything about it to the commander, and starts no new threads that touch the broken system.
3. **Write the record** from the template in [docs/incidents/README.md](../incidents/README.md): `operate/docs/incidents/<YYYY-MM-DD>-<slug>.md`, status `open`, the first timeline lines, and severity. If no forge accepts writes, write it to `/mnt/project-files/operate/incidents/` and land it later.
4. **Page.** SEV1 and SEV2: the watchdog has paged, or the commander tells Jim in one short message: what broke, what still works, what the commander is doing, and whether anything is needed from him yet (usually not).

## 2. Stabilize

- Freeze what could spread the damage: `chores deploy freeze` once deploy phase 2 is live, or no merges to main, or no pushes to the broken host.
- Save unfinished work: each stalled thread bundles its branch into project files and records it in one manifest (as `resume-after-git/manifest.md` did), so nothing is lost and threads can stop.
- Check that live sites are still up. Say so in the record, with the check you ran.
- Add a timeline line for each action, with UTC time.

## 3. Identify root cause

1. Collect evidence before theories: exact error text, first and last time seen, counts, what changed just before (deploys, bursts of threads, new rules).
2. Ask "why" until the answer is something we control (five whys). Record each step.
3. List contributing factors separately: what made it more likely, and what made recovery harder.
4. Mark every statement as measured or estimated. When a vendor doesn't say why (a suspension), say "likely" and what would confirm it.

## 4. Remediate

1. **Plan the whole recovery first.** Write every step, yours and Jim's, into one ordered playbook in the record (or a file next to it in project files). Mark which steps only Jim can do and why.
2. **Test before asking.** Dry-run, lint, or try each step in a sandbox (`jim.hill.r/forge-sandbox`, `wrangler dev`) wherever it can be tried without Jim.
3. **Ask Jim for one step at a time,** each with a link to exactly where to tap, what to paste (as a file, never a secret), and how he'll know it worked. Tell him how many steps are left. Never call one "the last" unless every later step has been run.
4. **If the plan changes,** stop, say so, say why, and send the new full list. Never add steps silently.
5. **Money.** Any fix that costs money goes to Jim as a decision card with the amount, a capped option and a free option (AGENTS.md "Cost in every decision question"). Anything he pays is booked in `standards/money/actuals.toml` as owed back to him.
6. Verify with a check (a pipeline run, a live URL, `/version.json`), not by assuming.

## 5. Resolve

- `resolved` when the check passes and nothing temporary carries the service.
- `mitigated` when a workaround carries it (a mirror, a second host). List each workaround and what removes it.
- The commander closes the page and tells Jim in one line.
- Unfreeze, then resume parked work in the order the record gives.

## 6. Postmortem

Write it in the record within 2 days for SEV1 and SEV2. Blameless: describe what the system and the rules made likely, not who slipped. Sections are in the template: summary, impact (users, delivery, money, Jim's time), timeline, root cause, contributing factors, what went well, what made it harder, follow-ups. Open it as a docs MR and ask Jim to approve it.

## 7. Follow-up

1. Each action is an issue file in the project that owns it, written with `chores new-issue`, epic `Incident <date> <slug>`, and a link back to the record in its text.
2. Human steps follow the human-task rule: a file in `issues/human/` or the project's `docs/issues/human/`, with a runbook.
3. The record's follow-up table lists every issue path. The digest lists open incidents and their open follow-ups.
4. When every follow-up is done or dropped with a reason, set the record to `closed`.

## Handover

- If the commander's thread is silent for 30 minutes during stages 1 to 4, the coordinator names a new commander, who reads the record and carries on.
- A commander that has to stop hands over by name, in one message to the coordinator.

## Verify this runbook

Run a drill each quarter (`operate/docs/issues/operate-quarterly-incident-drill.md`): pick one failure, follow this page from step 1 in a sandbox, and fix any step that turned out different.
