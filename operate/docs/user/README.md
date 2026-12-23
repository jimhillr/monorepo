# operate user guide

## Who it's for

Jim and any human collaborator.

## Getting started

There is nothing to install. When something breaks, an agent declares an incident, writes its record in [docs/incidents](../incidents/README.md) and tells you once. The [README](../../README.md) links the decision and the runbook.

## How to

### Know what's happening during an incident

Read the incident's record. Its status, severity, timeline and current plan are at the top. One thread, the commander, is the only one that asks you for anything about it.

### Do what's asked of you

The commander asks for one step at a time, with a link to where to tap and how you'll know it worked, and says how many steps are left. If a step doesn't work, reply with what you saw; don't try the next one.

### Change the severity

Tell the commander, for example "this is SEV1". SEV1 is end users affected or their data at risk, SEV2 is delivery stopped, SEV3 is internal and has a workaround.

### Declare an incident yourself

Tell Claude in the project chat what broke. The coordinator names a commander.

### Review a postmortem

Each SEV1 and SEV2 incident gets a postmortem in its record, as a docs MR, within 2 days. Approve it, or say what's missing. Its follow-ups are issue files you'll see in the normal list.

### See who is told what

When a service of ours sees something happen, such as a change landing, it tells the [event hub](../../events/README.md), and the hub tells everyone who asked. `chores subscriptions` lists who that is. To add or stop a listener, change its file ([format](../subscription-format.md)).

## Getting help

Open an issue in [operate/docs/issues](../issues), or ask Claude in the project chat.
