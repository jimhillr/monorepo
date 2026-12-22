use super::*;

fn config() -> Config {
    Config {
        issuer: "https://account.jimhillr.com".into(),
        client_id: "site-client".into(),
        origin: "https://www.example.com".into(),
        audience: "https://api.example.com".into(),
    }
}

/// RFC 7636 appendix B's verifier octets, as the last 32 random bytes.
const RFC_OCTETS: [u8; 32] = [
    116, 24, 223, 180, 151, 153, 224, 37, 79, 250, 96, 125, 216, 173, 187, 186, 22, 212, 37, 77,
    105, 214, 191, 240, 91, 88, 5, 88, 83, 132, 141, 121,
];

fn random(fill: u8) -> [u8; 64] {
    let mut bytes = [fill; 64];
    bytes[32..].copy_from_slice(&RFC_OCTETS);
    bytes
}

fn pending() -> Pending {
    Pending::new(&random(7), "/apps?x=1")
}

/// The `name=value` part of a `Set-Cookie` value, as a browser sends it back.
fn sent(set_cookie: &str) -> String {
    set_cookie.split(';').next().unwrap_or_default().to_string()
}

fn query_of(url: &str) -> BTreeMap<String, String> {
    parse_query(url.split_once('?').map_or("", |(_, q)| q))
}

#[test]
fn the_pkce_challenge_matches_rfc_7636() {
    let p = pending();
    assert_eq!(p.verifier, "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk");
    assert_eq!(p.verifier.len(), 43);
    assert_eq!(p.challenge(), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
}

#[test]
fn signin_sends_state_challenge_and_audience_to_auth0() {
    let p = pending();
    let url = authorize_url(&config(), &p);
    assert!(url.starts_with("https://account.jimhillr.com/authorize?"));
    let q = query_of(&url);
    assert_eq!(q["response_type"], "code");
    assert_eq!(q["client_id"], "site-client");
    assert_eq!(q["redirect_uri"], "https://www.example.com/auth/callback");
    assert_eq!(q["audience"], "https://api.example.com");
    assert_eq!(q["state"], p.state);
    assert_eq!(q["code_challenge"], p.challenge());
    assert_eq!(q["code_challenge_method"], "S256");
    assert!(
        !url.contains(&p.verifier),
        "the verifier never leaves the site"
    );
}

#[test]
fn cookies_are_host_only_https_only_and_unreadable_by_scripts() {
    let p = pending().cookie();
    assert!(p.starts_with("__Host-jimhillr-signin="));
    let s = Session {
        access_token: "abc".into(),
        expires_at: 1_100,
    }
    .cookie(1_000);
    assert!(s.starts_with("__Host-jimhillr-session=1100.abc;"));
    for c in [p.as_str(), s.as_str()] {
        for part in ["Path=/", "HttpOnly", "Secure", "SameSite=Lax"] {
            assert!(c.contains(part), "{c} lacks {part}");
        }
        assert!(!c.contains("Domain"), "{c}");
    }
    assert!(p.contains("Max-Age=600"));
    assert!(s.contains("Max-Age=100"));
}

#[test]
fn the_whole_flow_signs_a_person_in_and_back_to_their_page() -> Result<(), SignInError> {
    let p = pending();
    let cookies = format!("other=1; {}", sent(&p.cookie()));
    let query = format!("code=the%2Bcode&state={}", p.state);
    let exchange = callback(&query, Some(&cookies))?;
    assert_eq!(exchange.code, "the+code");
    assert_eq!(exchange.verifier, p.verifier);
    assert_eq!(exchange.return_to, "/apps?x=1");

    let body = parse_query(&exchange.token_body(&config()));
    assert_eq!(body["grant_type"], "authorization_code");
    assert_eq!(body["code_verifier"], p.verifier);
    assert_eq!(
        body["redirect_uri"],
        "https://www.example.com/auth/callback"
    );
    assert!(!body.contains_key("client_secret"));

    let answer = r#"{"access_token":"eyJ.a-b_c.d","token_type":"Bearer","expires_in":86400}"#;
    let session = Session::from_token_answer(answer, 1_000)?;
    assert_eq!(
        session.expires_at,
        1_000 + SESSION_MAX_AGE_SECS,
        "never over an hour"
    );
    let header = sent(&session.cookie(1_000));
    assert_eq!(
        session_token(Some(&header), 1_001).as_deref(),
        Some("eyJ.a-b_c.d")
    );
    Ok(())
}

#[test]
fn a_forged_state_is_refused() {
    let p = pending();
    let other = Pending::new(&random(8), "/");
    let query = format!("code=c&state={}", other.state);
    assert_eq!(
        callback(&query, Some(&sent(&p.cookie()))),
        Err(SignInError::ForgedState)
    );
}

#[test]
fn a_missing_state_or_pending_sign_in_is_refused() {
    let p = pending();
    assert_eq!(
        callback("code=c", Some(&sent(&p.cookie()))),
        Err(SignInError::MissingState)
    );
    let query = format!("code=c&state={}", p.state);
    // A link someone else made: this browser started no sign-in.
    assert_eq!(callback(&query, None), Err(SignInError::NoPending));
    assert_eq!(
        callback(&query, Some("__Host-jimhillr-signin=junk")),
        Err(SignInError::NoPending)
    );
}

#[test]
fn an_auth0_error_or_missing_code_ends_the_sign_in() {
    let p = pending();
    let c = sent(&p.cookie());
    let denied = format!("error=access_denied&state={}", p.state);
    assert_eq!(
        callback(&denied, Some(&c)),
        Err(SignInError::Denied("access_denied".into()))
    );
    let empty = format!("code=&state={}", p.state);
    assert_eq!(callback(&empty, Some(&c)), Err(SignInError::MissingCode));
    // An error with a forged state is a forged state first.
    assert_eq!(
        callback("error=x&state=forged", Some(&c)),
        Err(SignInError::ForgedState)
    );
}

#[test]
fn an_expired_session_is_signed_out() {
    let header = sent(
        &Session {
            access_token: "t".into(),
            expires_at: 2_000,
        }
        .cookie(1_000),
    );
    assert_eq!(session_token(Some(&header), 1_999).as_deref(), Some("t"));
    assert_eq!(session_token(Some(&header), 2_000), None);
    assert_eq!(session_token(None, 0), None);
    assert_eq!(
        session_token(Some("__Host-jimhillr-session=nodot"), 0),
        None
    );
    assert_eq!(
        session_token(Some("__Host-jimhillr-session=9.bad token"), 0),
        None
    );
}

#[test]
fn signout_clears_both_cookies_and_auth0() {
    for c in clear_cookies() {
        assert!(c.contains("Max-Age=0"), "{c}");
    }
    let url = logout_url(&config());
    assert!(url.starts_with("https://account.jimhillr.com/v2/logout?"));
    let q = query_of(&url);
    assert_eq!(q["returnTo"], "https://www.example.com/");
    assert_eq!(q["client_id"], "site-client");
}

#[test]
fn only_a_path_on_this_site_is_gone_back_to() {
    for bad in [
        "https://evil.example/",
        "//evil.example/",
        "/\\evil",
        "evil",
        "/a\nb",
        "",
    ] {
        assert_eq!(local_path(bad), "/", "{bad:?}");
        assert_eq!(Pending::new(&random(1), bad).return_to, "/");
    }
    assert_eq!(local_path("/schedule#week"), "/schedule#week");
}

#[test]
fn unusable_token_answers_are_refused() {
    for body in [
        "not json",
        r#"{"token_type":"Bearer","expires_in":60}"#,
        r#"{"access_token":"a b","token_type":"Bearer","expires_in":60}"#,
        r#"{"access_token":"a","token_type":"DPoP","expires_in":60}"#,
        r#"{"access_token":"a","token_type":"Bearer"}"#,
        r#"{"access_token":"a","token_type":"Bearer","expires_in":0}"#,
    ] {
        assert!(
            matches!(
                Session::from_token_answer(body, 0),
                Err(SignInError::BadToken(_))
            ),
            "{body}"
        );
    }
}

#[test]
fn the_flags_answer_fails_closed() {
    let good = r#"{"flags":{"sponsor":"on","theme":"classic"},"persona":{"key":"new_fan","name":"New fan","sample":null,"expires_at":1}}"#;
    let answer = Answer::parse(good);
    assert!(answer.is("sponsor", "on"));
    assert!(!answer.is("sponsor", "off"));
    assert!(!answer.is("news", "on"));
    assert_eq!(
        answer.banner().as_deref(),
        Some("You're seeing this site as New fan.")
    );

    for bad in [
        "",
        "null",
        "<html>",
        r#"{"flags":[]}"#,
        r#"{"flags":{"sponsor":1}}"#,
    ] {
        assert_eq!(Answer::parse(bad), Answer::default(), "{bad}");
    }
    let no_persona = Answer::parse(r#"{"flags":{},"persona":null}"#);
    assert_eq!(no_persona.banner(), None);
}

#[test]
fn the_sign_in_paths_are_listed_for_the_generated_routes() {
    assert_eq!(PATHS, ["/signin", "/auth/callback", "/signout"]);
}
