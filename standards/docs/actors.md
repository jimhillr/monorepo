# Agent actors

An agent actor is a standing role for an agent with one lens: a domain
(risk, cost, requirements, quality, docs, web, performance, operate, secrets,
decisions), a plane, a kind (libraries, services, tooling) or a product.
Each actor keeps coming back to the projects in its scope, checks their
state through its lens, and files what would improve them, so every
project keeps getting better without a person asking (Jim, 2026-11-29:
"can we setup a set of agent actors that are focused on specific things.
Like agents who are hyper focused on each of the domains, kinds, etc.. so
they are constantly checking the state of our projects and ensuring they
are continuously improving.").

Actors spend credits, not merge requests. A run reads and audits but makes
no forge writes; its findings land through the one harvest MR a day
([audits.md](audits.md)). That is why they exist: the forge write budgets
cap PR work below what the credits allow (decision
[0036](decisions/0036-audits-for-spare-credits.md)).

## The roster

The actors are listed in [`standards/actors.toml`](../actors.toml), each
with its lens, scope, the audits it runs (from the
[catalog](audits.md#catalog)), its charter and the standards it holds
projects to. Today there are 22: seven product actors (one per active
product, the smaller products sharing one), ten domain actors, one plane
actor, three kind actors and one visitor actor. The visitor actor,
`anonymous_visitor`, walks every app as someone who has never signed in
(Jim, 2026-12-20: "Every app should have a good user experience for an
anonymous visitor"); it holds apps to the landing page rule
([security.md](security.md#rules) rule 11). Add, merge or retire an actor by MR to that
file.

## A run

A run is one thread running the
[`run-an-actor`](../../.agents/skills/run-an-actor/SKILL.md) skill for one
actor. It:

1. Reads the actor's charter, its rules and its last reports (the
   actor's memory: every report names its actor), so it follows up on
   what it found before instead of starting over.
2. Picks the target in its scope that has gone longest without this
   actor's look, and the audit from its list that target needs most.
3. Runs the audit deeply and leaves up to ten issue files and a report in
   the audit inbox ([audits.md](audits.md), AUD-001 to AUD-007).
4. Says in the report how the target moved since the actor's last look
   (better, same or worse, and why), so the reports show the trend.

There is no standing thread per actor (Jim, 2026-11-28: "We shouldn't
have a thread running this process"). An actor's continuity is its
committed reports, not a session.

## Who starts runs

The coordinator starts actor runs whenever the weekly credit pacer
([genai decision 0001](../../genai/docs/decisions/0001-weekly-credit-pacing.md))
asks for threads that PR work can't take: the day's MR budget is spent,
five threads already touch a forge, or no issue is workable. Runs need
weekly headroom (Jim, 2026-11-29: "don't overdo audits unless there is
both hourly window and weekly window headroom"): the week is behind its
pace line. Then at most 4 start per check. It picks
actors in this order:

1. While product work is under half of the working threads, a product
   actor (decision 0013, "Product share").
2. Otherwise the actor that has gone longest without a run, never-run
   first.
3. One run per actor at a time, and never two runs on the same target.

The run's thread is named after the actor, such as "Risk actor: cookbook".
