//! Sealing and opening grant files
//! ([`auth_sdk` decision 0001](../../docs/decisions/0001-roles-in-the-repo-sealed-grants.md),
//! item 4). Behind the `seal` feature.
//!
//! A grant holds one subject (`auth0|abc`). Sealing it:
//!
//! 1. X-Wing (X25519 with ML-KEM-768, the IETF draft the RustCrypto
//!    `x-wing` crate implements) encapsulates a fresh 32-byte shared key to
//!    the product's public recipient. That key is used once, for this file
//!    only.
//! 2. AES-256-GCM, keyed with it and a random 96-bit nonce, seals the
//!    subject padded to [`PADDED_LEN`] bytes (a length byte, the subject,
//!    zeros), so every file is the same size and says nothing about whose
//!    it is. The associated data is the format version and the product
//!    name, so a file sealed for one product doesn't open as another's.
//!
//! Every text form starts with a header line naming its kind, the format
//! version and (for keys) the product, then base64 in 64-character lines.
//! Randomness is passed in, so this module builds for wasm32 without
//! `getrandom`.

use aes_gcm::aead::{Aead, KeyInit as _, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64ct::{Base64, Encoding as _};
use x_wing::{
    CIPHERTEXT_SIZE, CryptoRng, DECAPSULATION_KEY_SIZE, DecapsulationKeyRejectNonContrib,
    Decapsulator as _, ENCAPSULATION_KEY_SIZE, Encapsulate as _, EncapsulationKey, KeyExport as _,
    TryDecapsulate as _,
};
use zeroize::{Zeroize as _, Zeroizing};

use crate::Error;

/// Every subject is padded to this many bytes before sealing, so the
/// longest subject is one less.
pub const PADDED_LEN: usize = 256;

const VERSION: &str = "v1";
const SEALED: &str = "jimhillr-authz-sealed";
const RECIPIENT: &str = "jimhillr-authz-recipient";
const KEY: &str = "jimhillr-authz-key";
const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;
/// The bytes inside a sealed file: KEM ciphertext, nonce, sealed subject.
const SEALED_LEN: usize = CIPHERTEXT_SIZE + NONCE_LEN + PADDED_LEN + TAG_LEN;
const LINE: usize = 64;

/// A product's public recipient, committed at `<project>/authz/recipient.pub`.
/// Anyone may seal a grant with it; only the opening key opens one.
#[derive(Debug, Clone)]
pub struct Recipient {
    product: String,
    key: EncapsulationKey,
}

impl Recipient {
    /// Reads a recipient file.
    ///
    /// # Errors
    ///
    /// [`Error::Seal`] when it isn't a version 1 recipient or the key is
    /// invalid.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let (product, bytes) = read(text, RECIPIENT, true)?;
        if bytes.len() != ENCAPSULATION_KEY_SIZE {
            return Err(seal_err("the recipient key has the wrong length"));
        }
        let key = EncapsulationKey::try_from(bytes.as_slice())
            .map_err(|_| seal_err("the recipient key is not an X-Wing public key"))?;
        Ok(Self {
            product: product.unwrap_or_default(),
            key,
        })
    }

    /// The product this recipient seals for, such as `sparkhill`.
    #[must_use]
    pub fn product(&self) -> &str {
        &self.product
    }

    /// The recipient file's text.
    #[must_use]
    pub fn to_text(&self) -> String {
        write(
            &format!("{RECIPIENT} {VERSION} {}", self.product),
            &self.key.to_bytes(),
        )
    }

    /// Seals `subject` (an Auth0 `sub`, at most 255 bytes) into a grant
    /// file's text.
    ///
    /// # Errors
    ///
    /// [`Error::Seal`] when the subject is empty or too long.
    pub fn seal<R: CryptoRng + ?Sized>(&self, subject: &str, rng: &mut R) -> Result<String, Error> {
        let mut padded = pad(subject)?;
        let (kem_ciphertext, shared) = self.key.encapsulate_with_rng(rng);
        let mut nonce = [0u8; NONCE_LEN];
        rng.fill_bytes(&mut nonce);
        let aad = associated_data(&self.product);
        let sealed = Aes256Gcm::new(&shared)
            .encrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: padded.as_slice(),
                    aad: aad.as_bytes(),
                },
            )
            .map_err(|_| seal_err("AES-256-GCM refused to seal"));
        padded.zeroize();
        let sealed = sealed?;
        let mut bytes = Vec::with_capacity(SEALED_LEN);
        bytes.extend_from_slice(kem_ciphertext.as_slice());
        bytes.extend_from_slice(&nonce);
        bytes.extend_from_slice(&sealed);
        debug_assert_eq!(bytes.len(), SEALED_LEN);
        Ok(write(&format!("{SEALED} {VERSION}"), &bytes))
    }
}

/// A product's private opening key: a credential, held only as a secret in
/// the product's deploy environment (decision 0001 item 5). Its text form
/// is wiped from memory when dropped.
pub struct OpeningKey {
    product: String,
    key: DecapsulationKeyRejectNonContrib,
}

impl std::fmt::Debug for OpeningKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpeningKey")
            .field("product", &self.product)
            .finish_non_exhaustive()
    }
}

impl OpeningKey {
    /// A new key pair for `product` (the folder holding its `authz/`,
    /// such as `sparkhill`).
    ///
    /// # Errors
    ///
    /// [`Error::Seal`] when `product` isn't lowercase letters, digits, `_`
    /// and `/`.
    pub fn generate<R: CryptoRng + ?Sized>(product: &str, rng: &mut R) -> Result<Self, Error> {
        check_product(product)?;
        let mut seed = Zeroizing::new([0u8; DECAPSULATION_KEY_SIZE]);
        rng.fill_bytes(seed.as_mut_slice());
        Ok(Self {
            product: product.to_owned(),
            key: DecapsulationKeyRejectNonContrib::from(*seed),
        })
    }

    /// Reads an opening key's text.
    ///
    /// # Errors
    ///
    /// [`Error::Seal`] when it isn't a version 1 key.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let (product, bytes) = read(text, KEY, true)?;
        let bytes = Zeroizing::new(bytes);
        let seed: [u8; DECAPSULATION_KEY_SIZE] = bytes
            .as_slice()
            .try_into()
            .map_err(|_| seal_err("the opening key has the wrong length"))?;
        let seed = Zeroizing::new(seed);
        Ok(Self {
            product: product.unwrap_or_default(),
            key: DecapsulationKeyRejectNonContrib::from(*seed),
        })
    }

    /// The product this key opens grants for.
    #[must_use]
    pub fn product(&self) -> &str {
        &self.product
    }

    /// The key's text, to store as a secret. Never print or commit it.
    #[must_use]
    pub fn to_text(&self) -> Zeroizing<String> {
        let seed = Zeroizing::new(self.key.to_bytes());
        Zeroizing::new(write(
            &format!("{KEY} {VERSION} {}", self.product),
            seed.as_slice(),
        ))
    }

    /// The public recipient that seals grants this key opens.
    #[must_use]
    pub fn recipient(&self) -> Recipient {
        Recipient {
            product: self.product.clone(),
            key: self.key.encapsulation_key().clone(),
        }
    }

    /// Opens a grant file's text and returns the subject.
    ///
    /// # Errors
    ///
    /// [`Error::Seal`] when the file is malformed, was sealed for another
    /// product or key, or was changed.
    pub fn open(&self, sealed: &str) -> Result<String, Error> {
        let (_, bytes) = read(sealed, SEALED, false)?;
        if bytes.len() != SEALED_LEN {
            return Err(seal_err("the sealed grant has the wrong length"));
        }
        let (kem_ciphertext, rest) = bytes.split_at(CIPHERTEXT_SIZE);
        let (nonce, sealed) = rest.split_at(NONCE_LEN);
        let kem_ciphertext = x_wing::Ciphertext::try_from(kem_ciphertext)
            .map_err(|_| seal_err("the sealed grant has the wrong length"))?;
        let nonce: [u8; NONCE_LEN] = nonce
            .try_into()
            .map_err(|_| seal_err("the sealed grant has the wrong length"))?;
        let shared = self
            .key
            .try_decapsulate(&kem_ciphertext)
            .map_err(|_| seal_err("the X-Wing ciphertext was refused"))?;
        let aad = associated_data(&self.product);
        let padded = Zeroizing::new(
            Aes256Gcm::new(&shared)
                .decrypt(
                    &Nonce::from(nonce),
                    Payload {
                        msg: sealed,
                        aad: aad.as_bytes(),
                    },
                )
                .map_err(|_| {
                    seal_err(&format!(
                        "it doesn't open with {}'s key (another product's or key's grant, \
                         or changed)",
                        self.product
                    ))
                })?,
        );
        unpad(&padded)
    }
}

/// Checks that `text` is a well-formed version 1 sealed grant, without
/// opening it, so the audit can check grants with no key.
///
/// # Errors
///
/// [`Error::Seal`] when the header or length is wrong.
pub fn check_sealed(text: &str) -> Result<(), Error> {
    let (_, bytes) = read(text, SEALED, false)?;
    if bytes.len() == SEALED_LEN {
        Ok(())
    } else {
        Err(seal_err("the sealed grant has the wrong length"))
    }
}

fn associated_data(product: &str) -> String {
    format!("{SEALED} {VERSION}\n{product}")
}

fn pad(subject: &str) -> Result<Zeroizing<Vec<u8>>, Error> {
    let len = u8::try_from(subject.len())
        .map_err(|_| seal_err(&format!("a subject is at most {} bytes", PADDED_LEN - 1)))?;
    if len == 0 {
        return Err(seal_err("the subject is empty"));
    }
    let mut padded = Zeroizing::new(vec![0u8; PADDED_LEN]);
    padded[0] = len;
    padded[1..=subject.len()].copy_from_slice(subject.as_bytes());
    Ok(padded)
}

fn unpad(padded: &[u8]) -> Result<String, Error> {
    let bad = || seal_err("the opened grant isn't a padded subject");
    let (&len, rest) = padded.split_first().ok_or_else(bad)?;
    let len = usize::from(len);
    if len == 0 || padded.len() != PADDED_LEN || rest[len..].iter().any(|&b| b != 0) {
        return Err(bad());
    }
    String::from_utf8(rest[..len].to_vec()).map_err(|_| bad())
}

fn check_product(product: &str) -> Result<(), Error> {
    let ok = !product.is_empty()
        && !product.starts_with('/')
        && !product.ends_with('/')
        && product
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'/');
    if ok {
        Ok(())
    } else {
        Err(seal_err(&format!(
            "`{product}` isn't a product folder (lowercase letters, digits, `_` and `/`)"
        )))
    }
}

/// Header line, then base64 in 64-character lines.
fn write(header: &str, bytes: &[u8]) -> String {
    let encoded = Zeroizing::new(Base64::encode_string(bytes));
    let mut text = String::with_capacity(header.len() + encoded.len() * 65 / 64 + 3);
    text.push_str(header);
    text.push('\n');
    for chunk in encoded.as_bytes().chunks(LINE) {
        // Base64 is ASCII, so every chunk is a str.
        text.push_str(std::str::from_utf8(chunk).unwrap_or_default());
        text.push('\n');
    }
    text
}

/// Reads a header `<kind> v1[ <product>]` and the base64 after it.
fn read(text: &str, kind: &str, with_product: bool) -> Result<(Option<String>, Vec<u8>), Error> {
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default();
    let mut words = header.split(' ');
    if words.next() != Some(kind) {
        return Err(seal_err(&format!("expected a `{kind}` file")));
    }
    if words.next() != Some(VERSION) {
        return Err(seal_err(&format!("only `{kind} {VERSION}` is supported")));
    }
    let product = if with_product {
        let product = words
            .next()
            .ok_or_else(|| seal_err(&format!("the `{kind}` header names no product")))?;
        check_product(product)?;
        Some(product.to_owned())
    } else {
        None
    };
    if words.next().is_some() {
        return Err(seal_err(&format!("the `{kind}` header has extra words")));
    }
    let body = Zeroizing::new(lines.map(str::trim).collect::<String>());
    let bytes = Base64::decode_vec(&body).map_err(|_| seal_err("the body isn't base64"))?;
    Ok((product, bytes))
}

fn seal_err(message: &str) -> Error {
    Error::Seal {
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests;
