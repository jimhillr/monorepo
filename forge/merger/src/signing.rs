//! The gate's commit signature (forge decision 0022): the key, whether
//! landings use it, and a sample commit that proves both before main does.
//!
//! The key is the Worker secret `GATE_COMMIT_SIGNING_KEY`, made by Infra
//! Mint straight into this Worker. `SIGN_COMMITS` turns signing on. A
//! landing with signing on and no usable key lands unsigned and says so in
//! the log: a lost key must not stop every merge, its fix included.
//!
//! Pure, so `cargo test` checks it natively.

use forge_commit::sign::Signer;
use serde_json::{Value, json};

/// The Worker secret that holds the key.
pub const KEY: &str = "GATE_COMMIT_SIGNING_KEY";
/// The var that signs landings when it is `1`.
pub const SWITCH: &str = "SIGN_COMMITS";

/// A commit already on main in both forges, and its tree, for the sample.
const SAMPLE_PARENT: &str = "600f75f9db8ef2c64f8723f56be9e150a6929595";
const SAMPLE_TREE: &str = "f676390b9e9abf35942ac42d23962840e07a49ea";

/// The one sample commit: every field is fixed here, so whoever reads it
/// can't have the gate sign anything of theirs.
fn sample() -> Result<Vec<u8>, String> {
    let person = |name: &str, email: &str| -> Result<forge_commit::Person, String> {
        Ok(forge_commit::Person {
            name: name.into(),
            email: email.into(),
            when: forge_commit::parse_date("2026-12-24T00:00:00Z").map_err(|e| e.to_string())?,
        })
    };
    forge_commit::commit_bytes(&forge_commit::Commit {
        tree: SAMPLE_TREE.into(),
        parents: vec![SAMPLE_PARENT.into()],
        author: person("Claude", "noreply@anthropic.com")?,
        committer: person(crate::coord::COMMITTER_NAME, crate::coord::COMMITTER_EMAIL)?,
        message: "forge: sample of the gate's signature, never landed\n".into(),
    })
    .map_err(|e| e.to_string())
}

/// What an agent may know of the signing: whether it is on, the public key,
/// and the signed sample's text and ID to push to a branch on both forges.
#[must_use]
pub fn view(on: bool, signer: Option<&Signer>) -> Value {
    let signed = signer.and_then(|s| s.sign_commit(&sample().ok()?));
    json!({
        "on": on,
        "public_key": signer.map(Signer::public_key),
        "sample_sha": signed
            .as_ref()
            .map(|b| forge_commit::hex(&forge_commit::object_sha("commit", b))),
        "sample": signed.and_then(|b| String::from_utf8(b).ok()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_the_public_key_and_sample_never_the_secret() {
        let s = Signer::from_seed(&[7; 32]);
        let v = view(false, Some(&s));
        assert_eq!(v["on"], false);
        assert_eq!(v["public_key"], json!(s.public_key()));
        let sample = v["sample"].as_str().unwrap();
        assert!(sample.contains("\ncommitter jimhillr-gate <jimhillr-gate@jimhillr.com> "));
        assert!(sample.contains("\ngpgsig -----BEGIN SSH SIGNATURE-----\n"));
        assert_eq!(v["sample_sha"].as_str().map(str::len), Some(40));
        assert!(!v.to_string().contains(&s.to_secret()));
    }

    #[test]
    fn without_a_key_there_is_nothing_to_show() {
        let v = view(true, None);
        assert_eq!(v["on"], true);
        assert!(v["public_key"].is_null() && v["sample"].is_null());
    }
}
