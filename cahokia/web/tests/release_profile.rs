//! Guards the workspace's release profile, which keeps the deployed wasm
//! inside WEB-304's budget (README.md "Release size"). `dx bundle --release`
//! builds with it.

const MANIFEST: &str = include_str!("../../Cargo.toml");

/// The value of `key` in `[profile.release]`.
fn release(key: &str) -> Option<&'static str> {
    MANIFEST
        .lines()
        .skip_while(|line| *line != "[profile.release]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once(" = "))
        .find_map(|(name, value)| (name == key).then_some(value))
}

#[test]
fn the_release_build_is_made_small() {
    for (key, value) in [
        ("opt-level", "\"z\""),
        ("lto", "true"),
        ("codegen-units", "1"),
        ("panic", "\"abort\""),
    ] {
        assert_eq!(release(key), Some(value), "{key}");
    }
}

/// `strip = true` drops the `target_features` section wasm-bindgen needs, so
/// the release build fails. Only the deploy makes one, so this is what
/// catches it on a pull request.
#[test]
fn the_release_build_keeps_what_wasm_bindgen_needs() {
    assert_eq!(release("strip"), Some("\"debuginfo\""));
}
