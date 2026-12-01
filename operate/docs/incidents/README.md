# Incident records

One file per incident, named `<YYYY-MM-DD>-<slug>.md` after the day it opened. The file name is the incident's id. The process is [operate decision 0001](../decisions/0001-incident-process.md) and the steps are in the [incident response runbook](../runbooks/incident-response.md).

List the incidents with `ls operate/docs/incidents/`. This folder has no hand-written index, so parallel MRs don't conflict.

## Template

```markdown
# <Short title> (<YYYY-MM-DD>)

- Status: open | mitigated | resolved | closed
- Severity: SEV1 | SEV2 | SEV3
- Opened: <YYYY-MM-DD HH:MM> UTC, by <who or what noticed>
- Resolved: <YYYY-MM-DD HH:MM> UTC
- Commander: <thread title>
- Systems: <projects, hosts, vendors>

## Summary

Two or three sentences: what broke, who it hit, how it was fixed.

## Impact

- End users:
- Delivery (merges, CI, deploys):
- Money:
- Jim's time (steps he had to take):

## Timeline

All times UTC.

| Time | What happened |
| --- | --- |

## Root cause

Five whys, each marked measured or estimated.

## Contributing factors

## What went well

## What made it harder

## Playbook used

The ordered human steps, as they were finally run.

## Follow-ups

| Issue | Owner project | Status |
| --- | --- | --- |
```
