use std::sync::OnceLock;

use rsa::{PrivateKey, rand_core::UnwrapErr, traits::PublicKeyParts};
use serde_json::{Value, json};

use super::*;

const ISSUER: &str = "https://tenant.example/";
const CLIENT: &str = "client";
const NONCE: &str = "this-sign-in";
const NOW: u64 = 1_800_000_000;

/// A signing key made for this run, never written down.
pub(crate) struct Signer {
    key: PrivateKey,
    kid: &'static str,
}

impl Signer {
    fn new(kid: &'static str) -> Self {
        // The size Auth0's keys have.
        let key = PrivateKey::new(&mut UnwrapErr(getrandom::SysRng), MIN_KEY_BITS);
        let key = key.unwrap_or_else(|e| panic!("{e}"));
        Self { key, kid }
    }

    /// The provider's key.
    pub(crate) fn provider() -> &'static Self {
        static KEY: OnceLock<Signer> = OnceLock::new();
        KEY.get_or_init(|| Signer::new("provider"))
    }

    /// Somebody else's key.
    fn stranger() -> &'static Self {
        static KEY: OnceLock<Signer> = OnceLock::new();
        KEY.get_or_init(|| Signer::new("stranger"))
    }

    /// The public half, as a provider publishes it.
    pub(crate) fn jwk(&self) -> Value {
        json!({
            "kty": "RSA", "use": "sig", "alg": "RS256", "kid": self.kid,
            "n": URL_SAFE_NO_PAD.encode(self.key.n().to_be_bytes_trimmed_vartime()),
            "e": URL_SAFE_NO_PAD.encode(self.key.e().to_be_bytes_trimmed_vartime()),
        })
    }

    pub(crate) fn sign(&self, claims: &Value) -> String {
        self.sign_with_header(
            &json!({"alg": "RS256", "typ": "JWT", "kid": self.kid}),
            claims,
        )
    }

    fn sign_with_header(&self, header: &Value, claims: &Value) -> String {
        self.sign_text(&header.to_string(), &claims.to_string())
    }

    fn sign_text(&self, header: &str, claims: &str) -> String {
        let signed = format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(header),
            URL_SAFE_NO_PAD.encode(claims)
        );
        let signature = self
            .key
            .pkcs1v15_sign::<Sha256>(signed.as_bytes())
            .unwrap_or_else(|e| panic!("{e}"));
        format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature))
    }
}

fn encode(value: &Value) -> String {
    URL_SAFE_NO_PAD.encode(value.to_string())
}

fn jwk(value: Value) -> Jwk {
    serde_json::from_value(value).unwrap_or_else(|e| panic!("{e}"))
}

fn provider_keys() -> Vec<Jwk> {
    vec![jwk(Signer::provider().jwk())]
}

fn claims() -> Value {
    json!({
        "iss": ISSUER, "aud": CLIENT, "sub": "auth0|abc", "nonce": NONCE,
        "iat": NOW - 10, "exp": NOW + 3600,
    })
}

/// The good claims with `name` set to `value`, or taken out for `null`.
fn claims_with(name: &str, value: Value) -> Value {
    let mut claims = claims();
    if value.is_null() {
        claims.as_object_mut().map(|c| c.remove(name));
    } else {
        claims[name] = value;
    }
    claims
}

fn check_with(token: &str, keys: &[Jwk]) -> Result<User, Refusal> {
    let expected = Expected {
        issuer: ISSUER,
        client_id: CLIENT,
        nonce: NONCE,
        now: Duration::from_secs(NOW),
    };
    verify(token, keys, &expected)
}

fn check(token: &str) -> Result<User, Refusal> {
    check_with(token, &provider_keys())
}

fn check_claims(claims: &Value) -> Result<User, Refusal> {
    check(&Signer::provider().sign(claims))
}

fn check_header(header: &Value) -> Result<User, Refusal> {
    check(&Signer::provider().sign_with_header(header, &claims()))
}

/// Auth0 sends `updated_at` as an RFC 3339 string, not seconds, which once
/// failed every sign-in that asked for `profile`.
#[test]
fn a_good_auth0_token_says_who_signed_in() {
    let mut claims = claims();
    claims["name"] = json!("Pat");
    claims["email"] = json!("pat@test.invalid");
    claims["email_verified"] = json!(true);
    claims["picture"] = json!("https://pics.example/pat.png");
    claims["preferred_username"] = json!("pat");
    claims["updated_at"] = json!("2026-12-12T23:01:00.123Z");
    claims["sid"] = json!("session");
    let user = check_claims(&claims);
    assert_eq!(
        user,
        Ok(User {
            sub: "auth0|abc".to_string(),
            name: Some("Pat".to_string()),
            email: Some("pat@test.invalid".to_string()),
            email_verified: Some(true),
            picture: Some("https://pics.example/pat.png".to_string()),
            preferred_username: Some("pat".to_string()),
        })
    );
}

#[test]
fn only_the_required_claims_are_needed() {
    let user = check_claims(&claims()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(user.sub, "auth0|abc");
    assert_eq!(
        (user.name, user.email, user.email_verified),
        (None, None, None)
    );
}

#[test]
fn a_token_signed_with_another_key_is_refused() {
    let forged = Signer::stranger();
    assert_eq!(check(&forged.sign(&claims())), Err(Refusal::UnknownKey));
    // Naming the provider's key, or no key, doesn't help.
    for header in [
        json!({"alg": "RS256", "kid": "provider"}),
        json!({"alg": "RS256"}),
    ] {
        let token = forged.sign_with_header(&header, &claims());
        assert_eq!(check(&token), Err(Refusal::BadSignature), "{header}");
    }
}

#[test]
fn a_changed_token_is_refused() {
    let token = Signer::provider().sign(&claims());
    let parts: Vec<&str> = token.split('.').collect();
    let other = encode(&claims_with("sub", json!("auth0|admin")));
    let header = encode(&json!({"alg": "RS256", "typ": "JWT", "kid": "provider", "x": 1}));
    let zeros = URL_SAFE_NO_PAD.encode([0; 256]);
    for changed in [
        format!("{}.{other}.{}", parts[0], parts[2]),
        format!("{header}.{}.{}", parts[1], parts[2]),
        format!("{}.{}.{zeros}", parts[0], parts[1]),
        format!("{}.{}.", parts[0], parts[1]),
        format!("{}.{}.{}", parts[0], parts[1], &parts[2][..100]),
    ] {
        assert_eq!(check(&changed), Err(Refusal::BadSignature), "{changed}");
    }
}

/// `none` needs no key, and an HMAC token could be signed with the public
/// key by anybody.
#[test]
fn every_algorithm_but_rs256_is_refused() {
    for alg in [
        "none", "None", "", "HS256", "HS512", "RS384", "RS512", "PS256", "ES256", "EdDSA", "rs256",
        "RSA-OAEP",
    ] {
        let header = json!({"alg": alg, "kid": "provider"});
        assert_eq!(check_header(&header), Err(Refusal::WrongAlgorithm), "{alg}");
    }
    let unsigned = format!("{}.{}.", encode(&json!({"alg": "none"})), encode(&claims()));
    assert_eq!(check(&unsigned), Err(Refusal::WrongAlgorithm));
}

#[test]
fn a_header_we_do_not_understand_is_refused() {
    for (name, value) in [
        ("typ", json!("at+jwt")),
        ("cty", json!("JWT")),
        ("crit", json!(["exp"])),
        ("crit", json!([])),
    ] {
        let mut header = json!({"alg": "RS256", "kid": "provider"});
        header[name] = value;
        assert_eq!(
            check_header(&header),
            Err(Refusal::UnsupportedHeader),
            "{header}"
        );
    }
    for typ in ["JWT", "jwt", "application/jwt"] {
        let header = json!({"alg": "RS256", "typ": typ, "kid": "provider"});
        assert!(check_header(&header).is_ok(), "{typ}");
    }
}

#[test]
fn another_issuer_is_refused() {
    for iss in [
        json!("https://evil.example/"),
        json!("https://tenant.example"),
        json!("https://TENANT.example/"),
        json!(""),
    ] {
        let result = check_claims(&claims_with("iss", iss.clone()));
        assert_eq!(result, Err(Refusal::WrongIssuer), "{iss}");
    }
}

#[test]
fn another_audience_is_refused() {
    for aud in [
        json!("other"),
        json!(""),
        json!([]),
        json!(["other"]),
        // Another application it is also for could replay it here.
        json!([CLIENT, "other"]),
        json!(["other", CLIENT]),
    ] {
        let result = check_claims(&claims_with("aud", aud.clone()));
        assert_eq!(result, Err(Refusal::WrongAudience), "{aud}");
    }
    assert!(check_claims(&claims_with("aud", json!([CLIENT]))).is_ok());
}

#[test]
fn an_expired_token_is_refused_with_no_leeway() {
    for exp in [json!(NOW), json!(NOW - 1), json!(0), json!(-1), json!(1.5)] {
        let result = check_claims(&claims_with("exp", exp.clone()));
        assert_eq!(result, Err(Refusal::Expired), "{exp}");
    }
    assert!(check_claims(&claims_with("exp", json!(NOW + 1))).is_ok());
}

#[test]
fn another_sign_ins_nonce_is_refused() {
    for nonce in [json!("another-sign-in"), json!(""), Value::Null] {
        let result = check_claims(&claims_with("nonce", nonce.clone()));
        assert_eq!(result, Err(Refusal::WrongNonce), "{nonce}");
    }
}

#[test]
fn a_sign_in_without_a_nonce_accepts_no_token() {
    for claimed in [None, Some(""), Some("x")] {
        assert!(!same_nonce("", claimed), "{claimed:?}");
    }
}

#[test]
fn a_token_without_a_required_claim_is_refused() {
    for name in ["iss", "aud", "sub", "exp", "iat"] {
        let result = check_claims(&claims_with(name, Value::Null));
        assert_eq!(result, Err(Refusal::Malformed), "{name}");
    }
    for (name, value) in [
        ("exp", json!("1800003600")),
        ("iss", json!([ISSUER])),
        ("sub", json!(7)),
        ("nonce", json!([NONCE])),
    ] {
        let result = check_claims(&claims_with(name, value));
        assert_eq!(result, Err(Refusal::Malformed), "{name}");
    }
    assert_eq!(
        check_claims(&claims_with("sub", json!(""))),
        Err(Refusal::NoSubject)
    );
}

#[test]
fn anything_but_a_jwt_is_refused() {
    let token = Signer::provider().sign(&claims());
    for bad in [
        String::new(),
        "a".to_string(),
        "a.b".to_string(),
        "..".to_string(),
        "a.b.c".to_string(),
        "!.!.!".to_string(),
        format!("{token}="),
        format!("{token}.{token}"),
    ] {
        assert_eq!(check(&bad), Err(Refusal::Malformed), "{bad}");
    }
    // Four parts, signed: still not a JWT.
    let signer = Signer::provider();
    let signed = format!(
        "{}.{}.x",
        encode(&json!({"alg": "RS256"})),
        encode(&claims())
    );
    let signature = signer.key.pkcs1v15_sign::<Sha256>(signed.as_bytes());
    let signature = URL_SAFE_NO_PAD.encode(signature.unwrap_or_else(|e| panic!("{e}")));
    assert_eq!(
        check(&format!("{signed}.{signature}")),
        Err(Refusal::Malformed)
    );
}

#[test]
fn the_key_must_be_one_signing_key_of_the_provider() {
    let token = Signer::provider().sign(&claims());
    assert_eq!(check_with(&token, &[]), Err(Refusal::UnknownKey));
    for (name, value) in [
        ("use", json!("enc")),
        ("alg", json!("RS512")),
        ("alg", json!("RSA-OAEP")),
        ("kid", json!("other")),
    ] {
        let mut key = Signer::provider().jwk();
        key[name] = value.clone();
        let result = check_with(&token, &[jwk(key)]);
        assert_eq!(result, Err(Refusal::UnknownKey), "{name} {value}");
    }
    let twice = [provider_keys(), provider_keys()].concat();
    assert_eq!(check_with(&token, &twice), Err(Refusal::AmbiguousKey));
}

/// Auth0 publishes the next key beside the current one.
#[test]
fn the_named_key_is_used_among_several() {
    let keys = [jwk(Signer::stranger().jwk()), jwk(Signer::provider().jwk())];
    assert!(check_with(&Signer::provider().sign(&claims()), &keys).is_ok());
    let unnamed = Signer::provider().sign_with_header(&json!({"alg": "RS256"}), &claims());
    assert_eq!(check_with(&unnamed, &keys), Err(Refusal::AmbiguousKey));
    assert!(check_with(&unnamed, &provider_keys()).is_ok());
}

#[test]
fn a_short_or_unreadable_key_is_refused() {
    let token = Signer::provider().sign(&claims());
    let short = URL_SAFE_NO_PAD.encode([0xff; 128]);
    // 2047 bits: one too few.
    let mut almost = [0xff; MIN_KEY_BITS / 8];
    almost[0] = 0x7f;
    let almost = URL_SAFE_NO_PAD.encode(almost);
    for (name, value) in [
        ("n", short.as_str()),
        ("n", almost.as_str()),
        ("n", "!"),
        ("n", ""),
        ("e", ""),
        ("e", "AQ"),
    ] {
        let mut key = Signer::provider().jwk();
        key[name] = json!(value);
        let result = check_with(&token, &[jwk(key)]);
        assert_eq!(result, Err(Refusal::BadKey), "{name} {value}");
    }
}

/// A key the token brings along is anybody's key.
#[test]
fn a_key_inside_the_token_is_never_used() {
    let forged = Signer::stranger();
    let header = json!({
        "alg": "RS256", "kid": "provider", "jwk": forged.jwk(),
        "jku": "https://evil.example/keys", "x5u": "https://evil.example/cert",
    });
    let token = forged.sign_with_header(&header, &claims());
    assert_eq!(check(&token), Err(Refusal::BadSignature));
}

/// Two readers could each believe another one of the two values.
#[test]
fn a_claim_or_header_given_twice_is_refused() {
    let signer = Signer::provider();
    let header = r#"{"alg":"RS256","kid":"provider"}"#.to_string();
    let claims = claims().to_string();
    let twice = claims.replacen('{', r#"{"sub":"auth0|admin","#, 1);
    assert!(check(&signer.sign_text(&header, &claims)).is_ok());
    assert_eq!(
        check(&signer.sign_text(&header, &twice)),
        Err(Refusal::Malformed)
    );
    let twice = header.replacen('{', r#"{"alg":"none","#, 1);
    assert_eq!(
        check(&signer.sign_text(&twice, &claims)),
        Err(Refusal::Malformed)
    );
}

#[test]
fn a_header_or_claims_that_are_not_an_object_are_refused() {
    let signer = Signer::provider();
    let header = r#"["RS256","provider",null,null,null]"#;
    let token = signer.sign_text(header, &claims().to_string());
    assert_eq!(check(&token), Err(Refusal::Malformed));
    let header = r#"{"alg":"RS256","kid":"provider"}"#;
    let list = json!([
        ISSUER,
        "auth0|abc",
        CLIENT,
        NOW + 60,
        NOW,
        NONCE,
        null,
        null,
        null,
        null,
        null
    ]);
    let token = signer.sign_text(header, &list.to_string());
    assert_eq!(check(&token), Err(Refusal::Malformed));
}

/// The last character of a 256-byte signature has unused bits, so without
/// this one signature could be written several ways.
#[test]
fn base64_with_stray_bits_is_refused() {
    let mut token = Signer::provider().sign(&claims());
    let last = token.pop();
    token.push(match last {
        Some('A') => 'B',
        Some('Q') => 'R',
        Some('g') => 'h',
        _ => 'x',
    });
    assert_eq!(check(&token), Err(Refusal::Malformed));
}
