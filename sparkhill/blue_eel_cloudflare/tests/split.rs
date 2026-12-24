//! The check that stops a release the wasm splitter would break
//! (`src/split.rs`).

use blue_eel_cloudflare::split::{Text, overlaps, texts};

fn text(segment: u32, start: u32, size: u32, name: &str) -> Text {
    Text {
        segment,
        start,
        size,
        name: name.into(),
    }
}

#[test]
fn a_text_stored_in_anothers_tail_is_found() {
    // As on 2026-12-22: `{}={}` was the end of a longer text.
    let found = overlaps(vec![
        text(0, 0, 10, "before"),
        text(0, 16, 5, "tail"),
        text(0, 10, 11, "longer"),
        text(0, 21, 4, "after"),
    ]);
    let names: Vec<_> = found
        .iter()
        .map(|(t, inside)| (t.name.as_str(), inside.name.as_str()))
        .collect();
    assert_eq!(names, [("tail", "longer")]);
}

#[test]
fn every_text_inside_one_long_text_is_found() {
    let found = overlaps(vec![
        text(0, 0, 100, "long"),
        text(0, 10, 5, "a"),
        text(0, 50, 5, "b"),
    ]);
    assert_eq!(found.len(), 2);
}

#[test]
fn texts_side_by_side_empty_or_in_other_segments_are_fine() {
    let found = overlaps(vec![
        text(0, 0, 10, "a"),
        text(0, 10, 10, "b"),
        text(0, 5, 0, "empty"),
        text(1, 5, 10, "c"),
    ]);
    assert_eq!(found, []);
}

/// A wasm file whose only section is `linking`, holding `table`.
fn with_symbols(table: &[u8]) -> Vec<u8> {
    let sized = |bytes: &[u8]| {
        let mut out = vec![u8::try_from(bytes.len()).unwrap_or(u8::MAX)];
        out.extend(bytes);
        out
    };
    let mut linking = sized(b"linking");
    linking.push(2); // the version
    linking.push(8); // a symbol table
    linking.extend(sized(table));
    let mut wasm = b"\0asm\x01\0\0\0".to_vec();
    wasm.push(0); // a custom section
    wasm.extend(sized(&linking));
    wasm
}

#[test]
fn the_linkers_symbols_are_read() {
    let mut table = vec![5];
    table.extend(b"\x00\x00\x07\x01f"); // a function named f
    table.extend(b"\x00\x10\x08"); // a function from elsewhere
    table.extend(b"\x03\x02\x01"); // a section
    table.extend(b"\x01\x10\x01u"); // a text from elsewhere
    table.extend(b"\x01\x02\x01t\x00\x80\x01\x05"); // t, 5 long at 128
    let read = texts(&with_symbols(&table)).ok();
    assert_eq!(read, Some(vec![text(0, 128, 5, "t")]));
}

#[test]
fn what_cant_be_checked_is_an_error_not_a_pass() {
    for wasm in [
        b"not a wasm file".to_vec(),
        b"\0asm\x01\0\0\0".to_vec(),
        with_symbols(&[0]),
        with_symbols(&[1, 9, 0, 0]),
        with_symbols(&[1, 1, 0, 1]),
    ] {
        assert!(texts(&wasm).is_err(), "{wasm:?}");
    }
}
