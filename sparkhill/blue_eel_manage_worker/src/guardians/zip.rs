//! A zip file with every entry stored, not compressed: the guardian's
//! export (sparkhill decision 0006 item 7) is a few kilobytes of JSON and
//! SVG, so a compressor would buy nothing and cost a dependency. Any zip
//! tool opens it (APPNOTE 6.3.10, sections 4.3 and 4.4).

/// The CRC-32 (IEEE) table, made at compile time.
const CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut n = 0;
    while n < 256 {
        #[allow(clippy::cast_possible_truncation)] // n < 256
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 == 1 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[n] = c;
        n += 1;
    }
    table
};

/// The CRC-32 a zip entry carries.
#[must_use]
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFF_u32;
    for &b in bytes {
        c = CRC_TABLE[usize::try_from((c ^ u32::from(b)) & 0xFF).unwrap_or(0)] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

fn u16_le(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&u16::try_from(n).unwrap_or(u16::MAX).to_le_bytes());
}

fn u32_le(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&u32::try_from(n).unwrap_or(u32::MAX).to_le_bytes());
}

/// A zip of `files` (name, contents), each stored, dated 1 January 1980
/// (the export's own `exported_at` says when). Names are UTF-8.
#[must_use]
pub fn stored(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in files {
        let offset = out.len();
        let crc = crc32(data);
        let header = |out: &mut Vec<u8>| {
            u16_le(out, 20); // version needed: 2.0
            u16_le(out, 1 << 11); // flags: UTF-8 names
            u16_le(out, 0); // stored
            u16_le(out, 0); // time
            u16_le(out, 0x21); // date: 1980-01-01
            out.extend_from_slice(&crc.to_le_bytes());
            u32_le(out, data.len());
            u32_le(out, data.len());
            u16_le(out, name.len());
            u16_le(out, 0); // extra
        };
        out.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
        header(&mut out);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        central.extend_from_slice(&0x0201_4b50_u32.to_le_bytes());
        u16_le(&mut central, 20); // made by: 2.0
        header(&mut central);
        u16_le(&mut central, 0); // comment
        u16_le(&mut central, 0); // disk
        u16_le(&mut central, 0); // internal attributes
        u32_le(&mut central, 0); // external attributes
        u32_le(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let central_at = out.len();
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
    u16_le(&mut out, 0);
    u16_le(&mut out, 0);
    u16_le(&mut out, files.len());
    u16_le(&mut out, files.len());
    u32_le(&mut out, central.len());
    u32_le(&mut out, central_at);
    u16_le(&mut out, 0);
    out
}

/// `YYYY-MM-DD` for `seconds` since the Unix epoch (Howard Hinnant's
/// `civil_from_days`).
#[must_use]
pub fn date(seconds: u64) -> String {
    let days = i64::try_from(seconds / 86_400).unwrap_or(0) + 719_468;
    let era = days.div_euclid(146_097);
    let doe = days.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_matches_the_standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn a_zip_lists_each_file_once_with_its_bytes() {
        let files = vec![
            ("README.txt".to_owned(), b"hello".to_vec()),
            ("learners/robin.json".to_owned(), b"{}".to_vec()),
        ];
        let zip = stored(&files);
        assert_eq!(&zip[..4], b"PK\x03\x04");
        let end = &zip[zip.len() - 22..];
        assert_eq!(&end[..4], b"PK\x05\x06");
        assert_eq!(u16::from_le_bytes([end[10], end[11]]), 2);
        let text = String::from_utf8_lossy(&zip);
        assert_eq!(text.matches("learners/robin.json").count(), 2);
        assert!(text.contains("hello"));
    }

    #[test]
    fn dates_are_civil() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(1_797_033_600), "2026-12-12");
        assert_eq!(date(951_782_400), "2000-02-29");
    }
}
