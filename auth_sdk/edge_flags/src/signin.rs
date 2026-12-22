//! Sign-in at the edge (auth_sdk decision 0007 item 3): a prerendered
//! site's Worker signs a person in with the shared jimhillr account
//! (Auth0, standards decision 0027), so it can ask the product's API for
//! that person's flags, with no JavaScript in the page (WEB-201).
//!
//! The flow is the authorization code flow with PKCE (RFC 7636) on a
//! public client, so the Worker holds no client secret:
//!
//! 1. **`/signin`** makes a [`Pending`] sign-in from 64 random bytes (a
//!    `state` and a PKCE verifier), sets it in a ten-minute `__Host-`
//!    cookie and redirects to the [`authorize_url`].
//! 2. **`/auth/callback`** checks the `state` Auth0 sends back against
//!    that cookie ([`callback`]), fails on a forged, missing or stale one
//!    (login CSRF), and gives the code and verifier to exchange
//!    ([`Exchange::token_body`]).
//! 3. The token answer becomes a [`Session`]: the access token for the
//!    product's API, in a short-lived `HttpOnly`, `Secure`,
//!    `SameSite=Lax` cookie on the site's own host, never longer than an
//!    hour.
//! 4. **`/signout`** clears both cookies and ends the Auth0 session
//!    ([`logout_url`]).
//!
//! On a flagged page the Worker reads the session ([`session_token`]),
//! asks `GET /v1/flags` with it as a bearer token, and reads the answer
//! with [`Answer::parse`], which fails closed to the signed-out view.
//! The API, not the edge, checks the token; the edge only drops a
//! session it knows has expired. Plain Rust, checked natively; the
//! Worker glue is in `edge`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest as _, Sha256};

/// Starts a sign-in.
pub const SIGN_IN: &str = "/signin";
/// Where Auth0 sends the person back.
pub const CALLBACK: &str = "/auth/callback";
/// Signs out.
pub const SIGN_OUT: &str = "/signout";
/// The paths the Worker must run first for sign-in, for the generated
/// `run_worker_first` while a site declares a flag (standards issue
/// `edge-flags-1b-generated-routes`).
pub const PATHS: [&str; 3] = [SIGN_IN, CALLBACK, SIGN_OUT];

/// The session cookie. `__Host-` makes the browser keep it to this exact
/// host, over HTTPS, at `Path=/`: no other subdomain can set or read it.
pub const SESSION_COOKIE: &str = "__Host-jimhillr-session";
/// The cookie holding a sign-in in progress: its `state`, PKCE verifier
/// and where to go back to.
pub const PENDING_COOKIE: &str = "__Host-jimhillr-signin";

/// How long a sign-in may take before its `state` is refused.
pub const PENDING_MAX_AGE_SECS: u64 = 600;
/// The longest a session lasts, whatever Auth0 grants the token.
pub const SESSION_MAX_AGE_SECS: u64 = 3600;

/// The headers a page with flags shown for one person gets: no cache may
/// keep it. The Worker also drops the static file's `ETag`, so a browser
/// can't revalidate one person's page into another's (the 304 that broke
/// `/preview`, decision 0007).
pub const FLAGGED_PAGE_HEADERS: [(&str, &str); 1] = [("cache-control", "private, no-store")];

/// One site's sign-in settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The Auth0 issuer, no trailing slash: `https://account.jimhillr.com`.
    pub issuer: String,
    /// The site's own Auth0 application (infra's `auth0` stack, one per
    /// site). Public: it is in every authorize URL.
    pub client_id: String,
    /// The site's origin, no trailing slash: `https://www.jimhillr.com`.
    pub origin: String,
    /// The product API's audience, so the access token is one its
    /// `GET /v1/flags` accepts.
    pub audience: String,
}

impl Config {
    /// The callback URL registered on the Auth0 application.
    #[must_use]
    pub fn redirect_uri(&self) -> String {
        format!("{}{CALLBACK}", self.origin)
    }

    /// Auth0's token endpoint.
    #[must_use]
    pub fn token_url(&self) -> String {
        format!("{}/oauth/token", self.issuer)
    }
}

/// A sign-in in progress, kept in [`PENDING_COOKIE`] between `/signin`
/// and `/auth/callback`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    /// The `state` sent to Auth0 and expected back.
    pub state: String,
    /// The PKCE code verifier: 43 URL-safe characters.
    pub verifier: String,
    /// The path to go back to once signed in.
    pub return_to: String,
}

impl Pending {
    /// A sign-in from 64 random bytes (the first 32 for `state`, the last
    /// 32 for the verifier) going back to `return_to`, which is kept only
    /// if it is a path on this site.
    #[must_use]
    pub fn new(random: &[u8; 64], return_to: &str) -> Self {
        Self {
            state: URL_SAFE_NO_PAD.encode(&random[..32]),
            verifier: URL_SAFE_NO_PAD.encode(&random[32..]),
            return_to: local_path(return_to),
        }
    }

    /// The PKCE `S256` code challenge for the verifier.
    #[must_use]
    pub fn challenge(&self) -> String {
        URL_SAFE_NO_PAD.encode(Sha256::digest(self.verifier.as_bytes()))
    }

    /// The `Set-Cookie` value that keeps this sign-in for ten minutes.
    #[must_use]
    pub fn cookie(&self) -> String {
        let value = format!(
            "{}.{}.{}",
            self.state,
            self.verifier,
            URL_SAFE_NO_PAD.encode(self.return_to.as_bytes())
        );
        set_cookie(PENDING_COOKIE, &value, PENDING_MAX_AGE_SECS)
    }

    /// The sign-in kept in `cookie_header`, if any is there and well formed.
    #[must_use]
    pub fn from_cookies(cookie_header: Option<&str>) -> Option<Self> {
        let value = cookie(cookie_header?, PENDING_COOKIE)?;
        let mut parts = value.split('.');
        let (state, verifier, back) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || state.len() != 43 || verifier.len() != 43 {
            return None;
        }
        let back = String::from_utf8(URL_SAFE_NO_PAD.decode(back).ok()?).ok()?;
        Some(Self {
            state: state.to_string(),
            verifier: verifier.to_string(),
            return_to: local_path(&back),
        })
    }
}

/// `path` if it is a path on this site, else `/`. Refuses anything that
/// could leave the site: a scheme, `//host`, a backslash or a control
/// character.
#[must_use]
pub fn local_path(path: &str) -> String {
    let ok = path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains('\\')
        && !path.chars().any(char::is_control);
    if ok {
        path.to_string()
    } else {
        "/".to_string()
    }
}

/// Where `/signin` sends the browser: Auth0's authorize endpoint for this
/// site's application, with the `state` and the PKCE challenge.
#[must_use]
pub fn authorize_url(config: &Config, pending: &Pending) -> String {
    let mut url = format!("{}/authorize?", config.issuer);
    let params = [
        ("response_type", "code"),
        ("client_id", config.client_id.as_str()),
        ("redirect_uri", &config.redirect_uri()),
        ("scope", "openid"),
        ("audience", config.audience.as_str()),
        ("state", pending.state.as_str()),
        ("code_challenge", &pending.challenge()),
        ("code_challenge_method", "S256"),
    ];
    url.push_str(&form(&params));
    url
}

/// Where `/signout` sends the browser once the cookies are cleared: Auth0
/// ends its own session and comes back to the site's home page.
#[must_use]
pub fn logout_url(config: &Config) -> String {
    let back = format!("{}/", config.origin);
    format!(
        "{}/v2/logout?{}",
        config.issuer,
        form(&[
            ("client_id", config.client_id.as_str()),
            ("returnTo", &back)
        ])
    )
}

/// Why a callback was refused. Each ends the sign-in: the Worker clears
/// the pending cookie and the person starts again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInError {
    /// No sign-in was started in this browser, or it took over ten
    /// minutes: a link someone else made, or a stale tab.
    NoPending,
    /// Auth0 sent no `state`.
    MissingState,
    /// The `state` isn't the one this browser started with: login CSRF.
    ForgedState,
    /// Auth0 said no (the person cancelled, or the app isn't allowed).
    Denied(String),
    /// Auth0 sent no code.
    MissingCode,
    /// Auth0's token answer wasn't usable.
    BadToken(String),
}

impl std::fmt::Display for SignInError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoPending => f.write_str("no sign-in was started here, or it took too long"),
            Self::MissingState => f.write_str("the sign-in answer had no state"),
            Self::ForgedState => f.write_str("the sign-in answer's state doesn't match"),
            Self::Denied(why) => write!(f, "the sign-in was refused: {why}"),
            Self::MissingCode => f.write_str("the sign-in answer had no code"),
            Self::BadToken(why) => write!(f, "the token answer wasn't usable: {why}"),
        }
    }
}

impl std::error::Error for SignInError {}

/// A checked callback: the code to exchange and the verifier that proves
/// this browser started the sign-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exchange {
    /// Auth0's authorization code.
    pub code: String,
    /// The PKCE verifier from the pending cookie.
    pub verifier: String,
    /// Where to go once signed in.
    pub return_to: String,
}

impl Exchange {
    /// The form body for `POST {issuer}/oauth/token`. No client secret:
    /// the verifier proves the sign-in, as PKCE asks of a public client.
    #[must_use]
    pub fn token_body(&self, config: &Config) -> String {
        form(&[
            ("grant_type", "authorization_code"),
            ("client_id", config.client_id.as_str()),
            ("code", self.code.as_str()),
            ("code_verifier", self.verifier.as_str()),
            ("redirect_uri", &config.redirect_uri()),
        ])
    }
}

/// Check `/auth/callback`: `query` is the URL's query string (without
/// `?`), `cookie_header` the request's `Cookie` header.
///
/// # Errors
///
/// A [`SignInError`] for a missing or forged `state`, no pending sign-in,
/// an Auth0 error or a missing code. The `state` is checked before
/// anything else Auth0 sent is believed.
pub fn callback(query: &str, cookie_header: Option<&str>) -> Result<Exchange, SignInError> {
    let params = parse_query(query);
    let state = params.get("state").ok_or(SignInError::MissingState)?;
    let pending = Pending::from_cookies(cookie_header).ok_or(SignInError::NoPending)?;
    if !same(state.as_bytes(), pending.state.as_bytes()) {
        return Err(SignInError::ForgedState);
    }
    if let Some(error) = params.get("error") {
        return Err(SignInError::Denied(error.clone()));
    }
    let code = params
        .get("code")
        .filter(|c| !c.is_empty())
        .ok_or(SignInError::MissingCode)?;
    Ok(Exchange {
        code: code.clone(),
        verifier: pending.verifier,
        return_to: pending.return_to,
    })
}

/// A signed-in person: the access token for the product's API and when
/// the session ends (seconds since the epoch).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// The bearer token for `GET /v1/flags`.
    pub access_token: String,
    /// When the session ends.
    pub expires_at: u64,
}

impl Session {
    /// The session from Auth0's token answer at `now` (seconds since the
    /// epoch). It lasts as long as the token, and never over an hour.
    ///
    /// # Errors
    ///
    /// [`SignInError::BadToken`] when the answer isn't JSON, isn't a
    /// bearer token, or has no usable lifetime.
    pub fn from_token_answer(body: &str, now: u64) -> Result<Self, SignInError> {
        let bad = |why: &str| SignInError::BadToken(why.to_string());
        let json: serde_json::Value = serde_json::from_str(body).map_err(|_| bad("not JSON"))?;
        let token = json["access_token"]
            .as_str()
            .filter(|t| token_chars(t))
            .ok_or_else(|| bad("no access token"))?;
        if !json["token_type"]
            .as_str()
            .is_some_and(|t| t.eq_ignore_ascii_case("bearer"))
        {
            return Err(bad("not a bearer token"));
        }
        let lifetime = json["expires_in"]
            .as_u64()
            .filter(|s| *s > 0)
            .ok_or_else(|| bad("no lifetime"))?;
        Ok(Self {
            access_token: token.to_string(),
            expires_at: now + lifetime.min(SESSION_MAX_AGE_SECS),
        })
    }

    /// The `Set-Cookie` value for this session at `now`.
    #[must_use]
    pub fn cookie(&self, now: u64) -> String {
        let value = format!("{}.{}", self.expires_at, self.access_token);
        set_cookie(SESSION_COOKIE, &value, self.expires_at.saturating_sub(now))
    }
}

/// The access token of the session in `cookie_header`, while it lasts:
/// `None` with no cookie, a malformed one, or one past its end at `now`.
#[must_use]
pub fn session_token(cookie_header: Option<&str>, now: u64) -> Option<String> {
    let value = cookie(cookie_header?, SESSION_COOKIE)?;
    let (expires_at, token) = value.split_once('.')?;
    let expires_at: u64 = expires_at.parse().ok()?;
    (now < expires_at && token_chars(token)).then(|| token.to_string())
}

/// The `Set-Cookie` values that end the session and any sign-in in
/// progress.
#[must_use]
pub fn clear_cookies() -> [String; 2] {
    [
        set_cookie(SESSION_COOKIE, "", 0),
        set_cookie(PENDING_COOKIE, "", 0),
    ]
}

/// The persona `GET /v1/flags` says is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Persona {
    /// Its key in the app's `personas.toml`.
    pub key: String,
    /// Its plain name, for the banner.
    pub name: String,
}

/// What `GET /v1/flags` said for one person: each flag's choice and the
/// persona, if one is on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answer {
    /// Each flag key's choice, such as `sponsor` → `on`.
    pub flags: BTreeMap<String, String>,
    /// The persona that is on.
    pub persona: Option<Persona>,
}

impl Answer {
    /// The answer in `body` (`auth_sdk_authz::flags::api::body`'s JSON).
    /// Fails closed: anything that isn't that shape is the signed-out
    /// answer, no choices and no persona, so every flag stays at the site's
    /// own default.
    #[must_use]
    pub fn parse(body: &str) -> Self {
        let Ok(json) = serde_json::from_str::<serde_json::Value>(body) else {
            return Self::default();
        };
        let Some(flags) = json["flags"].as_object() else {
            return Self::default();
        };
        let mut out = Self::default();
        for (key, choice) in flags {
            let Some(choice) = choice.as_str() else {
                return Self::default();
            };
            out.flags.insert(key.clone(), choice.to_string());
        }
        out.persona = json["persona"].as_object().and_then(|p| {
            Some(Persona {
                key: p.get("key")?.as_str()?.to_string(),
                name: p.get("name")?.as_str()?.to_string(),
            })
        });
        out
    }

    /// Whether `flag` is `choice` for this person.
    #[must_use]
    pub fn is(&self, flag: &str, choice: &str) -> bool {
        self.flags.get(flag).is_some_and(|c| c == choice)
    }

    /// The banner text while a persona is on, in the words the apps'
    /// `PersonaBanner` uses.
    #[must_use]
    pub fn banner(&self) -> Option<String> {
        self.persona
            .as_ref()
            .map(|p| format!("You're seeing this site as {}.", p.name))
    }
}

/// The value of cookie `name` in a `Cookie` header.
fn cookie<'a>(header: &'a str, name: &str) -> Option<&'a str> {
    header.split(';').find_map(|pair| {
        let (k, v) = pair.trim().split_once('=')?;
        (k == name && !v.is_empty()).then_some(v)
    })
}

/// A `Set-Cookie` value for a host-only, HTTPS-only cookie no script can
/// read, sent on top-level navigations from Auth0 (`Lax`).
fn set_cookie(name: &str, value: &str, max_age: u64) -> String {
    format!("{name}={value}; Max-Age={max_age}; Path=/; HttpOnly; Secure; SameSite=Lax")
}

/// Whether `token` holds only characters a bearer token may (RFC 6750
/// `b64token`), so it can't break a cookie or a header.
fn token_chars(token: &str) -> bool {
    !token.is_empty()
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~+/=".contains(&b))
}

/// Compare without stopping at the first difference, so timing doesn't
/// say how much of a guessed `state` was right.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// `application/x-www-form-urlencoded` pairs.
fn form(params: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (i, (k, v)) in params.iter().enumerate() {
        if i > 0 {
            out.push('&');
        }
        encode(&mut out, k);
        out.push('=');
        encode(&mut out, v);
    }
    out
}

fn encode(out: &mut String, text: &str) {
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
}

/// A query string's pairs, decoded; the first of a repeated key wins.
fn parse_query(query: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        out.entry(decode(k)).or_insert_with(|| decode(v));
    }
    out
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => match (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                (Some(hi), Some(lo)) => {
                    out.push(hi << 4 | lo);
                    i += 2;
                }
                _ => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(b: u8) -> Option<u8> {
    char::from(b)
        .to_digit(16)
        .and_then(|d| u8::try_from(d).ok())
}

#[cfg(test)]
mod tests;
