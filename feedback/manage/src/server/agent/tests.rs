use super::*;

const CODE: &str = "K7QM-2XWD";
const NOW: i64 = 1_766_433_600_000;
const JSON: Option<&str> = Some("application/json");

fn request(state: &str) -> RequestRow {
    RequestRow {
        code: CODE.into(),
        secret_hash: "hash".into(),
        reason: "Weekly triage".into(),
        kinds: "form,support".into(),
        since: NOW,
        state: state.into(),
        created_at: NOW,
        expires_at: NOW + 600_000,
    }
}

fn post(body: &str) -> Result<Admin, (u16, &'static str)> {
    route(true, "POST", AGENT_PATH, "", JSON, body.as_bytes())
}

#[test]
fn only_the_admin_gets_past_the_door() {
    let approve = format!(r#"{{"action":"approve","code":"{CODE}"}}"#);
    for (method, body) in [("GET", ""), ("POST", approve.as_str()), ("PUT", "")] {
        assert_eq!(
            route(false, method, AGENT_PATH, "", JSON, body.as_bytes()),
            Err((403, NOT_ADMIN)),
            "{method}"
        );
    }
}

#[test]
fn the_admin_reads_the_page_and_acts_on_a_code() {
    let get = |query: &str| route(true, "GET", AGENT_PATH, query, None, b"");
    assert_eq!(get(""), Ok(Admin::Read(None)));
    assert_eq!(
        get(&format!("code={CODE}")),
        Ok(Admin::Read(Some(CODE.into())))
    );
    for action in [
        AccessAction::Approve { code: CODE.into() },
        AccessAction::Deny { code: CODE.into() },
        AccessAction::Revoke { code: CODE.into() },
    ] {
        assert_eq!(post(&action.body()), Ok(Admin::Act(action)));
    }
}

#[test]
fn a_bad_request_is_refused_with_its_reason() {
    let status = |r: Result<Admin, (u16, &'static str)>| r.unwrap_err().0;
    let approve = format!(r#"{{"action":"approve","code":"{CODE}"}}"#);
    let with = |method: &str, path: &str, query: &str, content_type| {
        status(route(
            true,
            method,
            path,
            query,
            content_type,
            approve.as_bytes(),
        ))
    };
    assert_eq!(with("POST", "/api/manage/other", "", JSON), 404);
    assert_eq!(with("DELETE", AGENT_PATH, "", JSON), 405);
    assert_eq!(with("POST", AGENT_PATH, "", Some("text/plain")), 415);
    assert_eq!(with("POST", AGENT_PATH, "code=x", JSON), 400);
    assert_eq!(with("GET", AGENT_PATH, "code=x", None), 400);
    assert_eq!(status(post(r#"{"action":"approve","code":"x"}"#)), 400);
    let extra = format!(r#"{{"action":"approve","code":"{CODE}","hours":24}}"#);
    assert_eq!(status(post(&extra)), 400);
    assert_eq!(status(post(&" ".repeat(2000))), 413);
}

#[test]
fn only_a_waiting_request_can_be_decided() {
    let waiting = request("pending");
    assert_eq!(decidable(Some(&waiting), NOW), Ok(()));
    assert_eq!(decidable(None, NOW).unwrap_err().0, 404);
    assert_eq!(decidable(Some(&waiting), NOW + 600_000), Err(DECIDED));
    assert_eq!(decidable(Some(&request("approved")), NOW), Err(DECIDED));
    assert_eq!(decidable(Some(&request("denied")), NOW), Err(DECIDED));
}

#[test]
fn the_page_shows_where_a_request_stands_and_no_secret() {
    let item = shown(&request("pending"), NOW);
    assert_eq!(item.standing, Standing::Waiting);
    assert_eq!(item.kinds, ["form", "support"]);
    assert_eq!(item.expires_at, "2025-12-22T20:10:00Z");
    assert!(!serde_json::to_string(&item).unwrap().contains("hash"));
    let standing = |state: &str, now| shown(&request(state), now).standing;
    assert_eq!(standing("approved", NOW), Standing::Approved);
    assert_eq!(standing("denied", NOW), Standing::Denied);
    assert_eq!(standing("pending", NOW + 600_000), Standing::Expired);
}

#[test]
fn a_live_grant_becomes_a_list_item() {
    let row: LiveRow = serde_json::from_str(&format!(
        r#"{{"code":"{CODE}","reason":"Weekly triage","kinds":"form","since":{NOW},"approved_at":{NOW},"expires_at":{}}}"#,
        NOW + 3_600_000
    ))
    .unwrap();
    let item = row.item();
    assert_eq!(item.kinds, ["form"]);
    assert_eq!(item.expires_at, "2025-12-22T21:00:00Z");
}
