---
kind: todo
priority: backlog
tags: [agent-generated]
epic: No Python
order: 20
added: 2026-11-29
---

Inline Python runs in .github/workflows/mise-projects.yml, standards/scripts/downloads.sh, standards/scripts/resources.sh and standards/tests/feedback.test.sh (QUAL-408, Jim 2026-11-29). Move each into a chores command. The file check can't see inline Python, so also add a QUAL-408 audit line that fails python3 in tracked YAML and shell outside the files still listed here.
