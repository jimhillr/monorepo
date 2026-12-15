//! What a learner's key, an expert's email and a tracing must be before
//! the Worker uses them. Each check answers the sentence Blue Eel shows
//! when it fails.

use sha2::{Digest, Sha256};

use super::wire::{MAX_POINTS, Recording, Tracing};

/// The scheme of the `Authorization` header Blue Eel sends.
pub const SCHEME: &str = "Learner ";

/// The learner's ID from the `Authorization` header: the SHA-256 of their
/// key, in hex. The key is 64 hex digits (32 random bytes made on the
/// device); the Worker never keeps it, so a copy of the database can't
/// act for a learner.
#[must_use]
pub fn learner_id(authorization: Option<&str>) -> Option<String> {
    let key = authorization?.strip_prefix(SCHEME)?.trim();
    let well_formed = key.len() == 64
        && key
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !well_formed {
        return None;
    }
    Some(hex(&Sha256::digest(key.as_bytes())))
}

/// The short code the expert and the adult both see: the ID's first eight
/// hex digits, as `ab12-cd34`.
#[must_use]
pub fn code(learner_id: &str) -> String {
    let head: String = learner_id.chars().take(8).collect();
    let (a, b) = head.split_at(head.len().min(4));
    format!("{a}-{b}")
}

/// `bytes` in lowercase hex.
pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// An email as typed, trimmed and lower case, if it looks like one.
///
/// # Errors
///
/// The sentence Blue Eel shows when it doesn't.
pub fn email(typed: &str) -> Result<String, &'static str> {
    let email = typed.trim().to_lowercase();
    let mut parts = email.split('@');
    let ok = matches!(
        (parts.next(), parts.next(), parts.next()),
        (Some(user), Some(host), None)
            if !user.is_empty() && host.contains('.') && !host.starts_with('.') && !host.ends_with('.')
    ) && email.len() <= 254
        && !email.chars().any(|c| c.is_whitespace() || c.is_control());
    if ok {
        Ok(email)
    } else {
        Err("that doesn't look like an email address")
    }
}

/// A tracing Blue Eel may send: a known level, a letter or word of up to
/// twelve letters, a short technique and lettering version, and a
/// drawing of at most [`MAX_POINTS`] finite points. Anything a person
/// could type freely is refused.
///
/// # Errors
///
/// The sentence Blue Eel shows for the first thing that is wrong.
pub fn tracing(tracing: &Tracing) -> Result<(), &'static str> {
    if !matches!(tracing.level.as_str(), "letter" | "word" | "capital") {
        return Err("that isn't one of Blue Eel's levels");
    }
    let expression = &tracing.expression;
    if expression.is_empty()
        || expression.len() > 12
        || !expression.chars().all(|c| c.is_ascii_alphabetic())
    {
        return Err("a tracing is of one letter or word, up to twelve letters");
    }
    for short in [&tracing.technique, &tracing.lettering] {
        if short.is_empty()
            || short.len() > 32
            || !short
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '-' | '(' | ')'))
        {
            return Err("that tracing's technique or lettering isn't one Blue Eel uses");
        }
    }
    recording(&tracing.recording)
}

fn recording(recording: &Recording) -> Result<(), &'static str> {
    let b = recording.boundary;
    let lines = [b.cap_line, b.mean_line, b.base_line, b.beard_line, b.bottom];
    let points = &recording.path;
    if points.is_empty() || points.len() > MAX_POINTS {
        return Err("a drawing has between 1 and 4,000 points");
    }
    let finite = lines.iter().all(|v| v.is_finite() && v.abs() < 100_000.0)
        && points.iter().all(|p| {
            p.x.is_finite() && p.y.is_finite() && p.x.abs() < 100_000.0 && p.y.abs() < 100_000.0
        });
    let kinds = points
        .iter()
        .all(|p| matches!(p.kind.as_deref(), None | Some("start" | "end")));
    if finite && kinds {
        Ok(())
    } else {
        Err("that drawing isn't one Blue Eel made")
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::wire::{Boundary, Point};
    use super::*;

    pub const KEY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn a_key_is_64_hex_digits_and_only_its_hash_is_kept() {
        let id = learner_id(Some(&format!("Learner {KEY}"))).unwrap();
        assert_eq!(id.len(), 64);
        assert!(!id.contains(KEY));
        assert_eq!(code(&id).len(), 9);
        assert_eq!(&code(&id)[4..5], "-");
        for bad in [
            None,
            Some(KEY),
            Some("Bearer 0123"),
            Some("Learner 0123"),
            Some(&format!("Learner {}", KEY.to_uppercase())),
            Some(&format!("Learner {KEY}0")),
        ] {
            assert!(learner_id(bad.map(|s| s as &str)).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn emails_are_trimmed_lower_case_and_plausible() {
        assert_eq!(email(" Ana@Example.COM "), Ok("ana@example.com".into()));
        for bad in [
            "",
            "ana",
            "ana@",
            "@example.com",
            "a@b",
            "a b@c.d",
            "a@b@c.d",
            "a@.com",
        ] {
            assert!(email(bad).is_err(), "{bad}");
        }
    }

    pub fn sample(expression: &str) -> Tracing {
        Tracing {
            level: "letter".into(),
            expression: expression.into(),
            passed: true,
            technique: "Tracing".into(),
            lettering: "v2".into(),
            recording: Recording {
                boundary: Boundary {
                    cap_line: 10.0,
                    mean_line: 40.0,
                    base_line: 70.0,
                    beard_line: 100.0,
                    bottom: 120.0,
                },
                path: vec![
                    Point {
                        x: 1.0,
                        y: 2.0,
                        kind: Some("start".into()),
                        t: Some(0),
                    },
                    Point {
                        x: 3.0,
                        y: 4.0,
                        kind: None,
                        t: Some(16),
                    },
                    Point {
                        x: 3.0,
                        y: 4.0,
                        kind: Some("end".into()),
                        t: Some(20),
                    },
                ],
            },
        }
    }

    #[test]
    fn tracings_are_of_known_things_only() {
        assert!(tracing(&sample("a")).is_ok());
        assert!(tracing(&sample("cat")).is_ok());
        for bad in ["", "my name is", "a1", "abcdefghijklm", "é"] {
            assert!(tracing(&sample(bad)).is_err(), "{bad}");
        }
        let mut odd = sample("a");
        odd.level = "secret".into();
        assert!(tracing(&odd).is_err());
        let mut odd = sample("a");
        odd.technique = "x".repeat(40);
        assert!(tracing(&odd).is_err());
        let mut odd = sample("a");
        odd.recording.path.clear();
        assert!(tracing(&odd).is_err());
        let mut odd = sample("a");
        odd.recording.path[0].x = f64::NAN;
        assert!(tracing(&odd).is_err());
        let mut odd = sample("a");
        odd.recording.path[0].kind = Some("hello".into());
        assert!(tracing(&odd).is_err());
        let mut odd = sample("a");
        odd.recording.path = vec![odd.recording.path[1].clone(); MAX_POINTS + 1];
        assert!(tracing(&odd).is_err());
    }

    #[test]
    fn extra_fields_in_a_recording_are_dropped() {
        let sent = r#"{"boundary":{"top":0,"capLine":1,"meanLine":2,"baseLine":3,"beardLine":4,"bottom":5,"name":"Ada"},
            "path":[{"x":1,"y":2,"type":"start","t":0,"note":"hi"}],"secret":"x"}"#;
        let recording: Recording = serde_json::from_str(sent).unwrap();
        let kept = serde_json::to_string(&recording).unwrap();
        assert!(!kept.contains("Ada") && !kept.contains("hi") && !kept.contains("secret"));
    }
}
