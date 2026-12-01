//! Signing in as the `jimhillr-gate` GitHub App (forge decision 0005).
//!
//! GitHub wants a short JWT signed with the App's RSA key (RS256), which it
//! swaps for a one-hour installation token. The Worker signs with WebCrypto
//! (`crypto.subtle`, in `glue`), so the gate needs no RSA crate. This module
//! is the pure part: base64url, the JWT's signing input, and turning the
//! PKCS#1 key GitHub hands out into the PKCS#8 form WebCrypto imports.

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// base64url with no padding, as JWTs use.
pub fn b64url(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..=chunk.len() {
            let c = B64[((n >> (18 - 6 * i)) & 63) as usize];
            out.push(match c {
                b'+' => '-',
                b'/' => '_',
                c => char::from(c),
            });
        }
    }
    out
}

pub fn b64_decode(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text
        .bytes()
        .filter(|c| !c.is_ascii_whitespace() && *c != b'=')
    {
        let v = B64
            .iter()
            .position(|x| *x == c)
            .ok_or_else(|| "the key is not base64".to_string())?;
        acc = (acc << 6) | u32::try_from(v).unwrap_or(0);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((acc >> bits) & 0xff).unwrap_or(0));
        }
    }
    Ok(out)
}

/// `header.payload` for the App's JWT: issued a minute back for clock
/// drift, and valid for nine minutes (GitHub allows ten).
pub fn jwt_signing_input(app_id: u64, now_s: i64) -> String {
    let header = r#"{"alg":"RS256","typ":"JWT"}"#;
    let payload = format!(
        r#"{{"iat":{},"exp":{},"iss":"{app_id}"}}"#,
        now_s - 60,
        now_s + 540
    );
    format!(
        "{}.{}",
        b64url(header.as_bytes()),
        b64url(payload.as_bytes())
    )
}

/// The key's DER in PKCS#8, from the PEM text GitHub's download holds
/// (`BEGIN RSA PRIVATE KEY`, PKCS#1) or a PKCS#8 one (`BEGIN PRIVATE KEY`).
pub fn pkcs8_der(pem: &str) -> Result<Vec<u8>, String> {
    let body = |label: &str| -> Option<&str> {
        let start = format!("-----BEGIN {label}-----");
        let end = format!("-----END {label}-----");
        let from = pem.find(&start)? + start.len();
        let to = pem[from..].find(&end)? + from;
        Some(&pem[from..to])
    };
    if let Some(b) = body("PRIVATE KEY") {
        return b64_decode(b);
    }
    let Some(b) = body("RSA PRIVATE KEY") else {
        return Err("GITHUB_GATE_APP_KEY is not a PEM private key".into());
    };
    Ok(wrap_pkcs1(&b64_decode(b)?))
}

/// PrivateKeyInfo { version 0, AlgorithmIdentifier rsaEncryption NULL,
/// OCTET STRING pkcs1 } (RFC 5208).
fn wrap_pkcs1(pkcs1: &[u8]) -> Vec<u8> {
    const VERSION: [u8; 3] = [0x02, 0x01, 0x00];
    const RSA_ALG: [u8; 15] = [
        0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00,
    ];
    let octets = tlv(0x04, pkcs1);
    let mut inner = Vec::with_capacity(VERSION.len() + RSA_ALG.len() + octets.len());
    inner.extend_from_slice(&VERSION);
    inner.extend_from_slice(&RSA_ALG);
    inner.extend_from_slice(&octets);
    tlv(0x30, &inner)
}

fn tlv(tag: u8, value: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    let len = value.len();
    if len < 0x80 {
        out.push(u8::try_from(len).unwrap_or(0));
    } else {
        let bytes: Vec<u8> = len
            .to_be_bytes()
            .into_iter()
            .skip_while(|b| *b == 0)
            .collect();
        out.push(0x80 | u8::try_from(bytes.len()).unwrap_or(0));
        out.extend(bytes);
    }
    out.extend_from_slice(value);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64url_matches_rfc_4648_vectors() {
        assert_eq!(b64url(b""), "");
        assert_eq!(b64url(b"f"), "Zg");
        assert_eq!(b64url(b"fo"), "Zm8");
        assert_eq!(b64url(b"foo"), "Zm9v");
        assert_eq!(b64url(b"foob"), "Zm9vYg");
        assert_eq!(b64url(&[0xfb, 0xff]), "-_8");
        assert_eq!(b64_decode("Zm9v\nYmFy").as_deref(), Ok(&b"foobar"[..]));
        assert!(b64_decode("not*base64").is_err());
    }

    #[test]
    fn the_jwt_names_the_app_and_lives_nine_minutes() {
        let input = jwt_signing_input(12345, 1_000_000);
        let (h, p) = input.split_once('.').expect("two parts");
        assert_eq!(h, b64url(br#"{"alg":"RS256","typ":"JWT"}"#));
        assert_eq!(p, b64url(br#"{"iat":999940,"exp":1000540,"iss":"12345"}"#));
    }

    /// A PEM block around a stand-in body. Built at run time, so the
    /// source never holds a key-shaped block for secret scanners to flag.
    fn pem_text(label: &str, body: &str) -> String {
        let dashes = "-".repeat(5);
        format!("{dashes}BEGIN {label}{dashes}\n{body}\n{dashes}END {label}{dashes}\n")
    }

    #[test]
    fn wraps_a_pkcs1_key_as_pkcs8() {
        // A 300-byte stand-in body: long enough to need two length bytes.
        let pkcs1 = vec![7u8; 300];
        let pem = pem_text(
            "RSA PRIVATE KEY",
            &b64url(&pkcs1).replace('-', "+").replace('_', "/"),
        );
        let der = pkcs8_der(&pem).expect("wraps");
        // SEQUENCE, long form long-form length 0x82 0x01 0x42 (3 + 15 + 4 + 300 = 322).
        assert_eq!(&der[..4], &[0x30, 0x82, 0x01, 0x42]);
        assert_eq!(&der[4..7], &[0x02, 0x01, 0x00]);
        assert_eq!(
            der[7..22][4..13],
            [0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01]
        );
        assert_eq!(&der[22..26], &[0x04, 0x82, 0x01, 0x2c]);
        assert_eq!(&der[26..], &pkcs1[..]);
        assert_eq!(der.len(), 326);
    }

    #[test]
    fn passes_pkcs8_through_and_refuses_anything_else() {
        let pem = pem_text("PRIVATE KEY", "Zm9v");
        assert_eq!(pkcs8_der(&pem).as_deref(), Ok(&b"foo"[..]));
        assert!(pkcs8_der("ssh-rsa AAAA").is_err());
    }
}
