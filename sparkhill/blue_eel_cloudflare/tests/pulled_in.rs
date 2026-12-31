//! The check that stops a release whose split parts the wasm splitter would
//! put back into a first visit (`src/pulled_in.rs`).

use blue_eel_cloudflare::pulled_in::pulled_in;

const ENTRY: &str = "__wasm_split_00___grown_ups___00_export_90_draw";

fn sized(bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![u8::try_from(bytes.len()).unwrap_or(u8::MAX)];
    out.extend(bytes);
    out
}

fn custom(name: &str, body: &[u8]) -> Vec<u8> {
    let mut section = sized(name.as_bytes());
    section.extend(body);
    let mut out = vec![0];
    out.extend(sized(&section));
    out
}

/// A wasm file whose symbol 0 is `main` and symbol 1 is `entry`, with
/// `places` in its code that hold a number.
fn file(entry: &str, places: &[&[u8]]) -> Vec<u8> {
    let mut table = vec![2, 0, 0, 7];
    table.extend(sized(b"main"));
    table.extend([0, 0, 8]);
    table.extend(sized(entry.as_bytes()));
    let mut linking = vec![2, 8]; // version 2, a symbol table
    linking.extend(sized(&table));
    // About section 3.
    let mut reloc = vec![3, u8::try_from(places.len()).unwrap_or(u8::MAX)];
    reloc.extend(places.concat());
    let mut wasm = b"\0asm\x01\0\0\0".to_vec();
    wasm.extend(custom("linking", &linking));
    wasm.extend(custom("reloc.CODE", &reloc));
    wasm
}

#[test]
fn a_part_with_a_function_types_number_is_found() {
    // A call to function type 1, which the splitter reads as symbol 1.
    let found = pulled_in(&file(ENTRY, &[&[6, 40, 1]])).ok();
    assert_eq!(found, Some(vec![ENTRY.to_owned()]));
}

#[test]
fn other_numbers_are_fine() {
    let places: [&[u8]; 4] = [
        &[6, 40, 0],             // function type 0
        &[0, 44, 1],             // the function that is symbol 1
        &[5, 48, 1, 0x80, 0x01], // a text, and a distance into it
        &[6, 52, 2],             // function type 2
    ];
    assert_eq!(pulled_in(&file(ENTRY, &places)).ok(), Some(vec![]));
}

#[test]
fn what_cant_be_checked_is_an_error_not_a_pass() {
    for wasm in [
        b"not a wasm file".to_vec(),
        b"\0asm\x01\0\0\0".to_vec(),
        file("a_function", &[&[6, 40, 1]]),
        file(ENTRY, &[&[99, 40, 1]]),
        file(ENTRY, &[&[6]]),
    ] {
        assert!(pulled_in(&wasm).is_err(), "{wasm:?}");
    }
}
