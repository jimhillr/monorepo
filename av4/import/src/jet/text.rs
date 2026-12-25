//! Text as Jet 4 stores it: two bytes a character, or a shorter form
//! that leaves out the high byte of plain characters.

/// The two bytes that start text in the shorter form.
const SHORT_FORM: [u8; 2] = [0xFF, 0xFE];

/// Text stored two bytes a character, low byte first.
pub fn utf16(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    String::from_utf16_lossy(&units)
}

/// The text of a Text or Memo value, in whichever form it was stored.
pub fn decode(bytes: &[u8]) -> String {
    let Some(short) = bytes.strip_prefix(&SHORT_FORM) else {
        return utf16(bytes);
    };
    // The shorter form starts with one byte a character. A zero byte
    // switches to two bytes a character, and the next one switches back.
    let mut units = Vec::with_capacity(short.len());
    let mut one_byte = true;
    let mut at = 0;
    while let Some(&byte) = short.get(at) {
        if byte == 0 {
            one_byte = !one_byte;
            at += 1;
        } else if one_byte {
            units.push(u16::from(byte));
            at += 1;
        } else {
            let Some(&high) = short.get(at + 1) else {
                break;
            };
            units.push(u16::from_le_bytes([byte, high]));
            at += 2;
        }
    }
    String::from_utf16_lossy(&units)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_bytes_a_character_reads_as_text() {
        assert_eq!(decode(&[b'A', 0, b'v', 0, 0xE9, 0]), "Avé");
    }

    #[test]
    fn the_shorter_form_reads_as_the_same_text() {
        assert_eq!(decode(&[0xFF, 0xFE, b'A', b'v', 0xE9]), "Avé");
    }

    #[test]
    fn the_shorter_form_can_switch_to_two_bytes_and_back() {
        // "a", then the euro sign as two bytes, then "b".
        let stored = [0xFF, 0xFE, b'a', 0, 0xAC, 0x20, 0, b'b'];
        assert_eq!(decode(&stored), "a\u{20AC}b");
    }

    #[test]
    fn text_cut_short_does_not_panic() {
        assert_eq!(decode(&[0xFF, 0xFE, b'a', 0, 0xAC]), "a");
        assert_eq!(decode(b"A"), "");
    }
}
