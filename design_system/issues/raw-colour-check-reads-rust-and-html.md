---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The raw-colour check (DS-001 in `standards/scripts/design-check.sh`) reads only `.css` files, and DS-002 only Bevy colour constructors. Colours written in Rust `style:` strings (`style: "background-color: #178CA4"`) or in an `index.html` pass it. Today every adopted app keeps its CSS in files, so nothing slips through, but phase 5's Dioxus 0.6 apps keep nearly all their colours in inline `style:` strings (`sparkhill/blue_eel/src/components/practice.rs`, `settings_panel.rs`, `blueeel/src/main.rs`), so adopting them would turn the check green without moving a colour. Extend DS-001 to string literals in `.rs` files that hold a CSS declaration, and to `.html` files, in adopted projects, with a test case for each, and port the check into a `chores` command while you are there (QUAL-404). Done when an inline `style:` colour in an adopted project fails `//:audit`. Report: [libraries pattern-drift](../docs/audits/2026-11-29-libraries-pattern-drift.md).
