---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-22
---

Take `style-src-attr 'unsafe-inline'` out of Blue Eel's Content Security Policy ([_headers](../blue_eel_cloudflare/_headers), threat SPK-T15 in [threat.toml](../docs/threat.toml)), now that `'unsafe-eval'` is gone (Blue Eel's JavaScript is module files, `blue_eel/src/device.rs`).

Done: the grown-ups' screens (My learners, Data, Sharing, My class and its schools), the invitation page (`/join`), Start a session, the class's pictures on a handed-over tablet, and the pages anyone can open except privacy (home, money, What an account adds, welcome, sign in, help, congratulations and the wrong page), and the header's who-is-using chip. Their parts are the `.eel-` classes in [app.css](../blue_eel/public/assets/app.css), and [tests/styles.rs](../blue_eel/tests/styles.rs) lists the files that must stay free of `style:`.

Left: the `style:` attributes in the other files under `blue_eel/src` (`grep -rn " style:" blue_eel/src` finds them; 143 in 15 files on 2026-12-24). Move them to classes in `app.css`, a few components per PR, reusing the `.eel-` parts where the values match, and add each finished file to the list in `tests/styles.rs`:

1. The learner's session: `components/learner_session.rs` (its picture's size is a number: a class per size).
2. The privacy page (`pages/privacy.rs`), the last of the pages anyone can open.
3. The header, the left bar, the settings drawer and the practice page (`main.rs`, `left_bar.rs`, `settings_form.rs`, `practice.rs`). [look.css](../blue_eel/public/assets/look.css) restyles these with `!important`, which can go with their inline styles.
4. What is left around them: `setup_prompt.rs`, `share_panel.rs`, `forget_learner.rs`, `your_account.rs` (component and page), `pages/practice_settings.rs`, `pages/personas.rs`, `parts.rs` and `experts/learners/held.rs`.

Then set `style-src-attr 'none'` and let [e2e/csp.ts](../blue_eel/e2e/csp.ts) prove nothing breaks, the shared libraries' components on the pages included. Styles set from JavaScript (`el.style.x = ...` in `canvas.js` and `bevy.js`) are CSSOM, which the policy allows, so they can stay. Values that change at run time (a width from a number) need a class per value or a CSS custom property set from a module file.
