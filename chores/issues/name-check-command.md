---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Name check / Phase 1: chores name-check"
order: 10
added: 2026-12-06
---

Add a `chores name-check <name> --project <project>` command for [standards/docs/name-check.md](../../standards/docs/name-check.md) (NAM-102, NAM-103). It (1) scans the name offline against vendored multilingual word lists, starting with the CC BY 4.0 [LDNOOBW list](https://github.com/LDNOOBW/List-of-Dirty-Naughty-Obscene-and-Otherwise-Bad-Words) (about 28 languages; credit the owner beside the copy, as athenaeum does), matching whole words, substrings, the name run together, reversed, and common letter swaps (0/o, 1/l, 3/e); (2) prints the search link for each register in the standard with the name filled in, for an agent or Jim to open by hand (no automated register queries: WIPO forbids them, NAM-106); and (3) writes the `docs/names/<slug>.md` record skeleton with the scan result filled in. A hit is a finding for a person to judge, not an automatic fail: word lists have false positives. Register it in its own module per the small-files rule.
