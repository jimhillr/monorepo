---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

An app with a custom theme states its name and label twice: in `design/theme.toml` (`name = "bears"`, `label = "Chicago Bears"`) and again by hand in Rust (`bears()` in `bear_down/web/src/main.rs`), passed to both `Stylesheets` and `ThemePicker`. A rename in one place leaves the picker offering a theme the CSS doesn't define. Have `design_system_cli render` write the pair into the app's generated output (as `rust = true` already does for games) so apps import it, and add a test that every `*/design/theme.toml` folder is on an `# affected-by:` line in `design_system/mise.toml`, which today lists only `../bear_down/web/design` by hand. Report: [libraries pattern-drift](../docs/audits/2026-11-29-libraries-pattern-drift.md).
