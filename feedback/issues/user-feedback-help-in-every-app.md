---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 3: in-app user guides"
order: 32
added: 2026-12-22
---

Add Help to every other web app, as Blue Eel has it (`/help`, in the left
bar, from `sparkhill/docs/user`): Bear Down, Cookbook, Cued and the rest
of the Dioxus apps each add `feedback_help` (build-dependency with the
`build` feature, `feedback_help::build::embed("../docs/user")` in
`build.rs`) and a page with `feedback_dioxus::HelpPanel`, prerendered,
its style sheet (`HELP_CSS`, or a tested copy as Blue Eel has), plus a `HelpLink` beside settings that have a section in the guide. One
PR per app; each must keep its guide's links whole, since a broken one
fails its build (FDBK-009). Perseus sites and Bevy games call
`feedback_help::build::compile` and draw the sections themselves.
