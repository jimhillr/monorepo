//! Signing and checking a delivery by the Standard Webhooks rules
//! (<https://www.standardwebhooks.com>): HMAC-SHA256 over
//! `<webhook-id>.<webhook-timestamp>.<body>`, with a secret of its own for
//! each subscription. With a 256-bit secret it stays safe against a quantum
//! computer (risk decision 0002).

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

pub const ID_HEADER: &str = "webhook-id";
pub const TIMESTAMP_HEADER: &str = "webhook-timestamp";
pub const SIGNATURE_HEADER: &str = "webhook-signature";
/// The body: a JSON array of events, oldest first.
pub const CONTENT_TYPE: &str = "application/cloudevents-batch+json";

/// How far a delivery's time may be from the subscriber's clock, in seconds.
pub const TOLERANCE_SECS: u64 = 300;

/// The fewest bytes a secret may have: 256 bits.
const MIN_KEY: usize = 32;
/// The most Standard Webhooks allows.
const MAX_KEY: usize = 64;

/// One subscription's signing secret. Never prints its value.
#[derive(Clone)]
pub struct Secret(Vec<u8>);

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(..)")
    }
}

impl Secret {
    /// Reads `whsec_<base64>`, the form Standard Webhooks gives secrets, of
    /// 32 to 64 bytes.
    ///
    /// # Errors
    ///
    /// Anything else; the message never holds the value.
    pub fn parse(text: &str) -> Result<Self, String> {
        let bytes = text
            .trim()
            .strip_prefix("whsec_")
            .and_then(|b| STANDARD.decode(b).ok())
            .ok_or("a signing secret is `whsec_` and base64")?;
        if (MIN_KEY..=MAX_KEY).contains(&bytes.len()) {
            Ok(Self(bytes))
        } else {
            Err(format!("a signing secret is {MIN_KEY} to {MAX_KEY} bytes"))
        }
    }

    fn mac(&self, id: &str, timestamp: u64, body: &str) -> Option<Hmac<Sha256>> {
        // HMAC takes a key of any length, so this is always `Some`.
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.0).ok()?;
        mac.update(format!("{id}.{timestamp}.").as_bytes());
        mac.update(body.as_bytes());
        Some(mac)
    }

    /// The `webhook-signature` header for a delivery.
    ///
    /// # Errors
    ///
    /// Never for a parsed secret.
    pub fn sign(&self, id: &str, timestamp: u64, body: &str) -> Result<String, String> {
        let mac = self.mac(id, timestamp, body).ok_or("no signing key")?;
        Ok(format!(
            "v1,{}",
            STANDARD.encode(mac.finalize().into_bytes())
        ))
    }

    /// Checks a delivery's three headers against its body, in constant time.
    /// `now` is the subscriber's clock. After this passes, drop a delivery
    /// whose `webhook-id` you have seen.
    ///
    /// # Errors
    ///
    /// Why the delivery must be refused.
    pub fn verify(
        &self,
        id: &str,
        timestamp: &str,
        signatures: &str,
        body: &str,
        now: u64,
    ) -> Result<(), Refused> {
        let at: u64 = timestamp.parse().map_err(|_| Refused::Time)?;
        if at.abs_diff(now) > TOLERANCE_SECS {
            return Err(Refused::Time);
        }
        // Several signatures, split by spaces, while a secret is changing.
        let good = signatures
            .split(' ')
            .filter_map(|s| STANDARD.decode(s.strip_prefix("v1,")?).ok())
            .any(|tag| {
                self.mac(id, at, body)
                    .is_some_and(|mac| mac.verify_slice(&tag).is_ok())
            });
        if good {
            Ok(())
        } else {
            Err(Refused::Signature)
        }
    }
}

/// Why a subscriber refuses a delivery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// No signature matches the secret.
    Signature,
    /// The time is missing, or over [`TOLERANCE_SECS`] from now.
    Time,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example every Standard Webhooks library tests against
    /// (its key is 24 bytes, so it is built without `parse`).
    #[test]
    fn signs_like_the_standard_webhooks_example() {
        let key = STANDARD
            .decode(["MfKQ9r8GKYqr", "TwjUPD8ILPZIo2LaLaSw"].concat())
            .unwrap();
        let secret = Secret(key);
        let sig = secret
            .sign(
                "msg_p5jXN8AQM9LWM0D4loKWxJek",
                1_614_265_330,
                r#"{"test": 2432232314}"#,
            )
            .unwrap();
        assert_eq!(sig, "v1,g0hM9SsE+OTPJTGt/tmIKtSyZlE3uFJELVlNIOLJ1OE=");
    }

    fn secret(byte: u8, len: usize) -> Result<Secret, String> {
        Secret::parse(&format!("whsec_{}", STANDARD.encode(vec![byte; len])))
    }

    #[test]
    fn a_subscriber_refuses_a_bad_signature_or_an_old_time() {
        let ours = secret(7, 32).unwrap();
        let sig = ours.sign("a:1-2", 1000, "[]").unwrap();
        assert_eq!(ours.verify("a:1-2", "1000", &sig, "[]", 1300), Ok(()));
        let both = format!("v1,AAAA {sig}");
        assert_eq!(ours.verify("a:1-2", "1000", &both, "[]", 900), Ok(()));
        for (id, body) in [("a:1-3", "[]"), ("a:1-2", "[1]")] {
            assert_eq!(
                ours.verify(id, "1000", &sig, body, 1000),
                Err(Refused::Signature)
            );
        }
        assert_eq!(
            ours.verify("a:1-2", "1001", &sig, "[]", 1000),
            Err(Refused::Signature)
        );
        assert_eq!(
            secret(8, 32)
                .unwrap()
                .verify("a:1-2", "1000", &sig, "[]", 1000),
            Err(Refused::Signature)
        );
        for (at, now) in [("1000", 1301), ("1000", 699), ("", 1000), ("-1", 0)] {
            assert_eq!(
                ours.verify("a:1-2", at, &sig, "[]", now),
                Err(Refused::Time)
            );
        }
        assert_eq!(
            ours.verify("a:1-2", "1000", "", "[]", 1000),
            Err(Refused::Signature)
        );
    }

    #[test]
    fn a_weak_or_odd_secret_is_refused_and_none_is_printed() {
        assert!(secret(7, 31).is_err());
        assert!(secret(7, 65).is_err());
        assert!(Secret::parse("plain").is_err());
        assert_eq!(format!("{:?}", secret(7, 32).unwrap()), "Secret(..)");
    }
}
