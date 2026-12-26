# operate: agent rules

Rules for agents working on incidents or in `operate/`. The root
[AGENTS.md](../AGENTS.md) still applies.

- **Declare early (operate decision 0001).** A suspension, a revoked token,
  a quota error or a rate-limit answer from any host, a site down, deploys
  or merges stopped everywhere, or any suspected exposure of end users'
  data is an incident. Stop writing to the broken system and follow the
  [incident response runbook](docs/runbooks/incident-response.md) from
  step 1. Don't wait to be sure.
- **One commander, one voice to Jim.** The thread that declares an incident
  commands it until it hands over by name. Only the commander asks Jim for
  anything about it; every other thread sends its findings to the
  commander.
- **One tested playbook, one step at a time (Jim, 2026-11-29).** Plan every
  human step first, dry-run what can be run without Jim, then ask for one
  step at a time and say how many are left. Never call a step the last
  unless the later ones have run. If the plan changes, say so and resend
  the full list.
- **The record is a file** in `docs/incidents/<YYYY-MM-DD>-<slug>.md`
  (format in [docs/incidents/README.md](docs/incidents/README.md)). If no
  forge takes writes, keep it in `/mnt/project-files/operate/incidents/`
  and land it on the first host that works.
- **Follow-ups are issue files** in the owning project, epic
  `Incident <date> <slug>`, linked from the record's follow-up table.
- **Never put user data, request bodies or secrets in a record or a page.**
  The repository is public.
- **Every deploy target is watched (operate decision 0002).** Monitoring,
  alert rules and paging live in `operate/` and follow
  [operate decision 0002](docs/decisions/0002-observability.md) as
  amended by decisions 0001 and 0005. A new production site or Worker adds
  its watchdog check in the same PR.
- **Three alarm levels, set beside the check (Jim, 2026-12-24).** High
  pages Jim at any hour, low pages him Monday to Friday 9:00 to 17:00, and
  a warning is only a light on pane. Every check starts as a warning,
  nothing is high today, and only Jim approves a change of level. A
  product's checks, words and levels live in the product, never here or in
  pane ([operate decision 0005](docs/decisions/0005-three-alarm-levels.md)).
  Never page through a forge or by email.
- **Deterministic scheduled work runs on the job engine (Jim,
  2026-12-14).** "I don't want this kind of thing running in agents or in
  forges. We need a job engine somewhere in our design standards." A
  scheduled check, sync, report or rebuild is a job file run by the job
  engine ([operate decision 0003](docs/decisions/0003-job-engine.md)),
  never a Claude scheduled task or a forge's scheduled pipeline. Agents
  only do judgment work on a schedule.
- **Services tell the event hub, never each other's listeners (Jim,
  2026-12-23).** "It means forge is sending things out directly to
  agents. That is code smelly. What if we have multiple agents?" A
  service that sees something happen publishes a typed event to the event
  hub and names no listener; whoever wants it adds a subscription file in
  its own project. Only `genai` knows how to wake an agent vendor
  ([operate decision 0004](docs/decisions/0004-event-hub.md)).
