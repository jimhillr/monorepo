# design_system_pretend_device

A pretend device for Rust tests of a Dioxus 0.7 screen. The screen's
components run in a `VirtualDom` with no browser; each script they run
with `document::eval` is answered from a table, as if the device had saved
it, and kept so the test can check what was saved. The test presses
buttons and fills fields by their words and reads the screen by role and
name, so it reads like the Playwright test it replaces
([decision 0053](../../standards/docs/decisions/0053-e2e-ui-testing.md)
point 2). How to write one:
[Rust tests of a screen](../../standards/docs/testing.md#rust-tests-of-a-screen).

Tests only: add it under `[dev-dependencies]`, never `[dependencies]`.

```toml
[dev-dependencies]
design_system_pretend_device = { path = "../../design_system/pretend_device" }
```

## What it gives a test

| Call | What it does |
| --- | --- |
| `Screen::new(Root, props, &answers)` | Renders `Root` and runs its tasks and effects until they settle. `answers` pairs each script with what the device answers it. |
| `click(words)`, `submit(words)` | Presses (or submits) the first element listening for it whose `aria-label`, `name` or text holds `words`. |
| `press_key(words, key)` | Sends a key, such as `Escape`, to the element that listens for keys and holds `words`. |
| `type_in(name, value)`, `pick(name, value)` | Fills a field, or picks in a select, found the same way. |
| `choose(name, value)`, `tick(name, value, ticked)` | Picks the radio button, or ticks the checkbox, with that name and value. |
| `roles()`, `has_role(role, name)`, `assert_role(role, name)` | The screen by role and accessible name, like `getByRole`. Names match ignoring case and spacing. |
| `html()` | The screen as HTML, from `dioxus-ssr`. |
| `ran(js)`, `ran_containing(part)`, `scripts()` | What the app asked the device to run, which is what it saved. |
| `assert_has(html, &parts)` | Every part is in the HTML. |

Roles are a simplified reading of the HTML-to-ARIA mapping: an explicit
`role`, else the tag's own (`button`, `a href` link, `h1` to `h6` heading,
`input` by type, `select` combobox, `nav`, `main`, lists, `img` with
`alt`, `p` paragraph and more, in [src/roles.rs](src/roles.rs)). The name
comes from `aria-label`, a `<label>` (by `for` or around the field), the
text inside, then `alt`, `title` or `placeholder`. Elements that are
`hidden` or `aria-hidden="true"`, or inside one, are left out. It does not
read CSS, so it can't tell what is visible on screen: that, layout,
focus and real input stay in a browser test.

## Dioxus versions

It builds against Dioxus 0.7: every app that uses Dioxus asks for 0.7
(0.7.2 or later) and locks 0.7.10, and so does this crate. Its own tests
and Blue Eel's screen tests run on each change, so a version it can't
build against fails CI before it lands.

## The Dioxus internals it leans on

These are not Dioxus's stable app API. When a Dioxus upgrade breaks this
crate, look here first:

- **The event converter.** `dioxus_html::set_event_converter` with
  `SerializedHtmlEventConverter` (the `serialize` feature of
  `dioxus-html`), and `PlatformEventData` wrapping `SerializedMouseData`
  and `SerializedFormData`, are how a press or a typed value reaches a
  handler ([src/screen.rs](src/screen.rs)).
- **Sending an event.** `Runtime::handle_event(name, Event, ElementId)`,
  then `VirtualDom::process_events` and `render_immediate_to_vec` until no
  edits are left.
- **The `Document` trait.** The screen provides its own `Document` as a
  root context; its `eval` returns an `Eval` over a custom `Evaluator`
  kept alive by a signals `Owner` ([src/device.rs](src/device.rs)).
- **Walking the templates.** `VNode::template` with `TemplateNode`,
  `TemplateAttribute`, `DynamicNode` and `AttributeValue`, plus
  `VNode::mounted_dynamic_attribute` and `VComponent::mounted_scope`, to
  find each element, its listeners and its words
  ([src/elements.rs](src/elements.rs)).
