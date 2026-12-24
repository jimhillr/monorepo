# design_system_i18n

Translated text for Dioxus apps and plain Rust builds: Fluent messages
that fall back along the locale chain to `en-US`, with ids and arguments
checked when the app compiles
([decision 0002](../docs/decisions/0002-internationalization.md)).

- How an app uses it: [Using it in an app](../docs/i18n.md#using-it-in-an-app).
- The files, review states and checks: [docs/i18n.md](../docs/i18n.md).
- The shared components' own words: [locales/en-US/](locales/en-US).
- The build script half, which writes the constants:
  [design_system_i18n_build](../i18n_build/src/lib.rs).
