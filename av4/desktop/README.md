# av4_desktop

The AV4 desktop app, built with Dioxus desktop. So far it is the main
window of release 5.12.8
([the numbers](../docs/legacy/main-window.md)).

```bash
mise run dev    # cargo run -p av4_desktop --features desktop
```

## How it is split

Everything the window decides is plain Rust that tests can call with no
window open. Only `main.rs` needs the webview, and it sits behind the
`desktop` feature so the tests build anywhere.

| File | What it holds |
| --- | --- |
| `src/layout.rs` | The original form's numbers: where each control sits, its caption, tip, colors and tab order |
| `src/menus.rs` | The File, Misc, Help and Register menus, and which entries show and can be used |
| `src/window.rs` | What the window shows: title, strip, status bar, which buttons can be used |
| `src/app.rs` | What each command does: New, Open, Close, Backup, Restore, Next and Previous campaign, shut-down |
| `src/files.rs` | Database files: names that are refused, telling a database from a backup or a product file, backup and restore |
| `src/upgrade.rs` | Opening a database of the original: the questions, the new database beside the old one, the report |
| `src/start_up.rs` | Starting with a double-clicked database, and refusing a second copy |
| `src/settings.rs`, `src/recent.rs` | The `AV4.INI` settings file and the last-ten list |
| `src/keys.rs` | Alt-key letters and tab order |
| `src/disk.rs` | The only file that touches the file system or the environment (`../clippy.toml`) |
| `src/ui/` | The Dioxus components, drawn from the above |
| `assets/classic.css` | The classic Windows look |
| `src/main.rs` | The program: the window, file windows, message boxes, the clock |

## Tests

`tests/` checks each requirement (`avf_100_...` for AVF-100) on the rules
and on the page the components draw (`dioxus-ssr`), with made-up
databases in a temporary folder. Never use a real customer's file.

## Adding a screen

Put the original form's numbers in a module like `layout.rs`, its rules
beside `window.rs`, and its components in `src/ui/`. A button whose
screen is not built answers "... is not in this version of AV4 yet." in
`main.rs`; take the screen out of that answer when it is.
