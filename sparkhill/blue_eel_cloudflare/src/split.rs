//! Whether the wasm splitter can take a build apart without losing text
//! (`../blue_eel/src/parts.rs`). It blanks, in the main file, every text
//! only a split part uses. When the linker has stored one text inside
//! another, blanking one also blanks part of the other, which the main file
//! may still use: on 2026-12-22 that emptied Auth0's sign-in address.

type Error = Box<dyn std::error::Error>;

/// One text or constant: its segment, where it starts, its size and name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Text {
    pub segment: u32,
    pub start: u32,
    pub size: u32,
    pub name: String,
}

/// Reads the parts of a wasm file, from the front.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], Error> {
        let (taken, rest) = self.0.split_at_checked(len).ok_or("it ends too soon")?;
        self.0 = rest;
        Ok(taken)
    }

    fn byte(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }

    /// An unsigned LEB128 number of up to 32 bits.
    fn number(&mut self) -> Result<u32, Error> {
        let mut number = 0u64;
        for shift in (0..35).step_by(7) {
            let byte = self.byte()?;
            number |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(u32::try_from(number)?);
            }
        }
        Err("a number is too long".into())
    }

    /// A number, then that many bytes.
    fn sized(&mut self) -> Result<&'a [u8], Error> {
        let len = self.number()?;
        self.take(usize::try_from(len)?)
    }
}

/// Every text and constant in `wasm`, as the linker wrote it with
/// `--emit-relocs`: its `linking` section's symbol table
/// (<https://github.com/WebAssembly/tool-conventions/blob/main/Linking.md>).
///
/// # Errors
///
/// `wasm` can't be read, or has no symbols (a build that wasn't split, or
/// one already stripped), so nothing can be checked.
pub fn texts(wasm: &[u8]) -> Result<Vec<Text>, Error> {
    const CUSTOM: u8 = 0;
    const SYMBOL_TABLE: u8 = 8;
    let mut file = Bytes(wasm);
    if file.take(8)? != b"\0asm\x01\0\0\0" {
        return Err("it isn't a wasm file".into());
    }
    let mut texts = Vec::new();
    while !file.0.is_empty() {
        let kind = file.byte()?;
        let mut section = Bytes(file.sized()?);
        if kind != CUSTOM || section.sized()? != b"linking" {
            continue;
        }
        let version = section.number()?;
        if version != 2 {
            return Err(format!("its symbols are version {version}, not 2").into());
        }
        while !section.0.is_empty() {
            let kind = section.byte()?;
            let part = Bytes(section.sized()?);
            if kind == SYMBOL_TABLE {
                texts.extend(symbols(part)?);
            }
        }
    }
    if texts.is_empty() {
        return Err("no symbols: is this the linker's own file, from a split build?".into());
    }
    Ok(texts)
}

/// The texts and constants of a symbol table.
fn symbols(mut table: Bytes) -> Result<Vec<Text>, Error> {
    const UNDEFINED: u32 = 0x10;
    const EXPLICIT_NAME: u32 = 0x40;
    let mut texts = Vec::new();
    for _ in 0..table.number()? {
        let kind = table.byte()?;
        let flags = table.number()?;
        let defined = flags & UNDEFINED == 0;
        match kind {
            // Data: a name and, if it is in this file, where.
            1 => {
                let name = String::from_utf8_lossy(table.sized()?).into_owned();
                if defined {
                    texts.push(Text {
                        segment: table.number()?,
                        start: table.number()?,
                        size: table.number()?,
                        name,
                    });
                }
            }
            // A function, global, tag or table: its index and maybe a name.
            0 | 2 | 4 | 5 => {
                table.number()?;
                if defined || flags & EXPLICIT_NAME != 0 {
                    table.sized()?;
                }
            }
            // A section: its index.
            3 => {
                table.number()?;
            }
            kind => return Err(format!("a symbol of unknown kind {kind}").into()),
        }
    }
    Ok(texts)
}

/// Each text that starts inside another, with that other one.
#[must_use]
pub fn overlaps(mut texts: Vec<Text>) -> Vec<(Text, Text)> {
    texts.retain(|t| t.size > 0);
    texts.sort();
    let mut found = Vec::new();
    // The text so far that reaches furthest.
    let mut last: Option<Text> = None;
    for text in texts {
        let end = |t: &Text| u64::from(t.start) + u64::from(t.size);
        match &last {
            Some(l) if l.segment == text.segment && u64::from(text.start) < end(l) => {
                found.push((text.clone(), l.clone()));
                if end(&text) > end(l) {
                    last = Some(text);
                }
            }
            _ => last = Some(text),
        }
    }
    found
}
