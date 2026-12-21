use super::*;

const T0: u64 = 1_800_000_000;

fn answer(status: u16, request_id: bool) -> Answer {
    Answer {
        status,
        request_id,
        ..Answer::default()
    }
}

fn row(trigger: Trigger, address: &str, git: Option<Answer>) -> Row {
    Row {
        trigger: Some(trigger),
        address_before: Some(address.into()),
        address_after: Some(address.into()),
        colo: Some("ORD".into()),
        git,
        ..Row::default()
    }
}

#[test]
fn no_token_no_request() {
    assert!(Token::new("").is_none());
    assert!(Token::new("  \n").is_none());
    assert!(Token::new("ghs_abc").is_some());
}

#[test]
fn every_github_request_carries_the_token() {
    let token = Token::new("ghs_abc").unwrap();
    let git = git_headers(&token);
    let auth = git.iter().find(|(k, _)| *k == "Authorization").unwrap();
    // base64("x-access-token:ghs_abc")
    assert_eq!(auth.1, "Basic eC1hY2Nlc3MtdG9rZW46Z2hzX2FiYw==");
    assert!(git.contains(&("User-Agent", "git/2".to_string())));
    let api = api_headers(&token);
    assert!(api.contains(&("Authorization", "Bearer ghs_abc".to_string())));
}

#[test]
fn the_echo_never_sees_the_token() {
    assert!(echo_headers().iter().all(|(k, _)| *k != "Authorization"));
}

#[test]
fn a_token_never_prints() {
    let token = Token::new("ghs_secret").unwrap();
    assert!(!format!("{token:?}").contains("ghs_secret"));
}

#[test]
fn keeps_one_line_of_the_body() {
    let long = format!("<!DOCTYPE html>\n{}", "x".repeat(300));
    let p = body_prefix(&long);
    assert_eq!(p.chars().count(), BODY_CHARS);
    assert!(!p.contains('\n'));
}

#[test]
fn stops_for_as_long_as_github_asks() {
    let mut a = answer(429, false);
    a.retry_after = Some("300".into());
    assert!(is_limit(&a));
    assert_eq!(stop_secs(&a), 300);
    a.retry_after = Some("Wed, 21 Oct 2026 07:28:00 GMT".into());
    assert_eq!(stop_secs(&a), DEFAULT_STOP_SECS);
    let mut forbidden = answer(403, true);
    assert!(!is_limit(&forbidden));
    forbidden.body = "API rate limit exceeded".into();
    assert!(is_limit(&forbidden));
    assert!(!is_limit(&answer(200, true)));
}

#[test]
fn reads_the_trace_and_the_echo() {
    let trace = "fl=1\nh=www.cloudflare.com\nip=2a06:98c0::1\nts=1\ncolo=ORD\n";
    assert_eq!(
        parse_trace(trace),
        (Some("ORD".into()), Some("2a06:98c0::1".into()))
    );
    assert_eq!(parse_trace("nothing"), (None, None));
    let echo = r#"{"origin": "104.28.1.2", "headers": {"Cf-Connecting-Ip": "1.2.3.4", "User-Agent": "git/2"}}"#;
    let (origin, headers) = parse_echo(echo);
    assert_eq!(origin.as_deref(), Some("104.28.1.2"));
    assert_eq!(headers["cf-connecting-ip"], "1.2.3.4");
    assert_eq!(parse_echo("not json"), (None, BTreeMap::new()));
}

#[test]
fn runs_for_one_week_from_the_first_start() {
    let mut s = State::default();
    assert_eq!(s.next_alarm(T0), None, "nothing runs before a start");
    s.start(T0);
    s.start(T0 + 50);
    assert_eq!(s.started_at, T0, "a second start doesn't move the week");
    assert_eq!(s.next_alarm(T0), Some(T0 + EVERY_SECS));
    assert!(s.refuse(T0 + WEEK_SECS - 1).is_none());
    assert!(s.refuse(T0 + WEEK_SECS).is_some());
    assert_eq!(s.next_alarm(T0 + WEEK_SECS - EVERY_SECS), None);
}

#[test]
fn a_limit_answer_stops_the_probe() {
    let mut s = State::default();
    s.start(T0);
    let mut a = answer(429, false);
    a.retry_after = Some("900".into());
    s.record(&row(Trigger::Timer, "a", Some(a)), T0);
    assert_eq!(s.stopped_until, T0 + 900);
    assert!(s.refuse(T0 + 899).is_some());
    assert!(s.refuse(T0 + 900).is_none());
    assert_eq!(s.next_alarm(T0), Some(T0 + 900));
    // A later 200 doesn't shorten a stop.
    s.record(&row(Trigger::Request, "a", Some(answer(200, true))), T0 + 1);
    assert_eq!(s.stopped_until, T0 + 900);
    assert_eq!(s.runs, 2);
}

#[test]
fn keeps_headers_once_a_day_and_on_requests() {
    let mut s = State::default();
    s.start(T0);
    assert!(s.keeps_headers(Trigger::Timer, T0));
    let mut r = row(Trigger::Timer, "a", Some(answer(200, true)));
    r.echo_headers = Some(BTreeMap::new());
    s.record(&r, T0);
    assert!(!s.keeps_headers(Trigger::Timer, T0 + EVERY_SECS));
    assert!(s.keeps_headers(Trigger::Request, T0 + EVERY_SECS));
    assert!(s.keeps_headers(Trigger::Timer, T0 + HEADERS_EVERY_SECS));
}

#[test]
fn sums_up_by_address_site_and_trigger() {
    let mut moved = row(Trigger::Timer, "a", Some(answer(200, true)));
    moved.address_after = Some("b".into());
    let rows = vec![
        row(Trigger::Timer, "a", Some(answer(200, true))),
        row(Trigger::Timer, "a", Some(answer(429, false))),
        row(Trigger::Timer, "a", Some(answer(429, true))),
        moved,
        row(Trigger::Request, "a", None),
        row(Trigger::Timer, "b", Some(answer(500, true))),
    ];
    let t = summary(&rows);
    assert_eq!(t.len(), 3);
    let a_timer = &t[1];
    assert_eq!(
        (a_timer.address.as_str(), a_timer.trigger.as_str()),
        ("a", "timer")
    );
    assert_eq!(a_timer.runs, 4);
    assert_eq!(a_timer.ok, 2);
    assert_eq!(a_timer.front_door_429, 1);
    assert_eq!(a_timer.counted_429, 1);
    assert_eq!(a_timer.address_moved, 1);
    assert_eq!(t[0].not_sent, 1);
    assert_eq!(t[2].other, 1);
}

#[test]
fn version_json_names_the_deploy() {
    let body = version_json(|n| (n == "DEPLOY_COMMIT").then(|| "abc".to_string()));
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["commit"], "abc");
    assert_eq!(v["project"], "");
}

#[test]
fn reads_a_plain_address() {
    assert_eq!(
        parse_address("3.225.220.192\n").as_deref(),
        Some("3.225.220.192")
    );
    assert_eq!(parse_address("<html>").as_deref(), None);
}
