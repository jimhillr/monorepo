//! Whether the wasm splitter would put a part back into the main file
//! (`../blue_eel/src/parts.rs`). To learn what each function uses, the
//! splitter in dioxus-cli 0.7.10 reads the linker's list of places that
//! hold a number (the `reloc.` sections). Most entries number a symbol, but
//! a call through a pointer numbers a function type, and the splitter takes
//! that for a symbol too. When it is the number of a part's entry, the
//! first function making such a call seems to use the whole part, so a
//! first visit downloads it: about 900 KB instead of 600 KB (SPRK-013).
//! `../blue_eel/src/low_numbers.rs` keeps the two sets of numbers apart.

use crate::split::{Bytes, Symbol, custom_sections, symbols};
use std::collections::BTreeSet;

type Error = Box<dyn std::error::Error>;

/// How the splitter's macro starts the name of a part's entry, and the word
/// that tells it from the main file's call to it.
const PART: &str = "__wasm_split_00";
const ENTRY: &str = "00_export_";

/// The name of each part's entry the splitter would take a function type
/// for, in the file as the linker wrote it.
///
/// # Errors
///
/// `wasm` can't be read, or has no parts or no `reloc.` sections, so nothing
/// can be checked.
pub fn pulled_in(wasm: &[u8]) -> Result<Vec<String>, Error> {
    let entries: Vec<(usize, String)> = symbols(wasm)?
        .into_iter()
        .enumerate()
        .filter_map(|(number, symbol)| match symbol {
            Symbol::Function(name) if name.starts_with(PART) && name.contains(ENTRY) => {
                Some((number, name))
            }
            _ => None,
        })
        .collect();
    if entries.is_empty() {
        return Err("no split parts: is this the linker's own file, from a split build?".into());
    }
    let types = types_called(wasm)?;
    Ok(entries
        .into_iter()
        .filter(|(number, _)| u32::try_from(*number).is_ok_and(|n| types.contains(&n)))
        .map(|(_, name)| name)
        .collect())
}

/// The number of every function type a call through a pointer names.
fn types_called(wasm: &[u8]) -> Result<BTreeSet<u32>, Error> {
    let mut types = BTreeSet::new();
    let mut read = false;
    for (name, mut section) in custom_sections(wasm)? {
        if !name.starts_with(b"reloc.") {
            continue;
        }
        read = true;
        section.number()?; // the section it is about
        for _ in 0..section.number()? {
            types.extend(type_of(&mut section)?);
        }
    }
    if !read {
        return Err("no reloc sections: was it linked with --emit-relocs?".into());
    }
    Ok(types)
}

/// Reads one entry, and gives its number if that is a function type's
/// (<https://github.com/WebAssembly/tool-conventions/blob/main/Linking.md>).
fn type_of(section: &mut Bytes) -> Result<Option<u32>, Error> {
    const TYPE: u8 = 6;
    let kind = section.byte()?;
    section.number()?; // where it is
    let number = section.number()?;
    match kind {
        TYPE => return Ok(Some(number)),
        // Functions, globals, tables and tags: nothing more.
        0..=2 | 7 | 10 | 12 | 13 | 18..=20 | 24 | 26 => {}
        // Places in memory, functions and sections: a signed distance.
        3..=5 | 8 | 9 | 11 | 14..=17 | 21..=23 | 25 => while section.byte()? & 0x80 != 0 {},
        kind => return Err(format!("a place of unknown kind {kind}").into()),
    }
    Ok(None)
}
