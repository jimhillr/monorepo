//! The Agent access page drawn on the server.

use super::*;

const CODE: &str = "K7QM-2XWD";

fn request(standing: Standing) -> AccessRequest {
    AccessRequest {
        code: CODE.into(),
        reason: "Weekly triage".into(),
        kinds: vec!["form".into(), "support".into()],
        since: "2026-09-24T09:00:00Z".into(),
        standing,
        expires_at: "2026-12-23T09:10:00Z".into(),
    }
}

fn grant() -> AccessGrant {
    AccessGrant {
        code: "AAAA-BBBB".into(),
        reason: "Letter notes".into(),
        kinds: vec!["form".into()],
        since: "2026-09-24T09:00:00Z".into(),
        expires_at: "2026-12-23T10:00:00Z".into(),
    }
}

fn got(request: Option<AccessRequest>, grants: Vec<AccessGrant>) -> Answer<AccessPage> {
    Answer::Got(AccessPage { request, grants })
}

#[component]
fn Harness(
    page: Option<Answer<AccessPage>>,
    problem: Option<String>,
    #[props(default)] top: bool,
) -> Element {
    rsx! {
        AgentAccessView {
            code: Some(CODE.to_owned()),
            kinds: vec![Topic::new("form", "Feedback people sent"), Topic::new("support", "Support requests")],
            page,
            problem,
            busy: false,
            top,
            on_act: |_| {},
        }
    }
}

fn render(page: Option<Answer<AccessPage>>, problem: Option<&str>) -> String {
    let props = HarnessProps {
        page,
        problem: problem.map(str::to_owned),
        top: false,
    };
    let mut dom = VirtualDom::new_with_props(Harness, props);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn a_waiting_request_shows_exactly_what_approve_unlocks() {
    let html = render(
        Some(got(Some(request(Standing::Waiting)), Vec::new())),
        None,
    );
    for words in [
        CODE,
        "Weekly triage",
        "Feedback people sent, Support requests, since 2026-09-24",
        "Read only.",
        "1 hour from when you approve",
        "Waiting for you until 2026-12-23T09:10:00Z.",
        ">Approve<",
        ">Deny<",
        "No agent can read feedback now.",
    ] {
        assert!(html.contains(words), "{words}: {html}");
    }
}

#[test]
fn a_page_with_no_heading_of_its_own_gets_this_one_as_its_h1() {
    let page = Some(got(Some(request(Standing::Waiting)), vec![grant()]));
    let nested = render(page.clone(), None);
    assert_eq!(nested.matches("<h1").count(), 0, "{nested}");
    assert_eq!(nested.matches("<h2").count(), 1, "{nested}");
    let mut dom = VirtualDom::new_with_props(
        Harness,
        HarnessProps {
            page,
            problem: None,
            top: true,
        },
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert_eq!(html.matches("<h1").count(), 1, "{html}");
    assert_eq!(html.matches("<h2").count(), 2, "{html}");
    assert_eq!(html.matches("<h3").count(), 0, "{html}");
}

#[test]
fn a_decided_request_has_no_buttons() {
    for (standing, words) in [
        (Standing::Approved, "You approved this."),
        (Standing::Denied, "Denied."),
        (Standing::Expired, "ran out of time"),
    ] {
        let html = render(Some(got(Some(request(standing)), Vec::new())), None);
        assert!(html.contains(words), "{html}");
        assert!(!html.contains(">Approve<"), "{html}");
        assert!(!html.contains(">Deny<"), "{html}");
    }
}

#[test]
fn every_live_grant_can_be_revoked() {
    let html = render(Some(got(None, vec![grant()])), None);
    assert!(
        html.contains("There is no request with that code."),
        "{html}"
    );
    assert!(html.contains("AAAA-BBBB, until 2026-12-23T10:00:00Z: Feedback people sent"));
    assert!(html.contains("Letter notes"));
    assert!(html.contains(r#"aria-label="Revoke AAAA-BBBB""#));
}

#[test]
fn a_problem_is_said_in_plain_words() {
    assert!(render(None, None).contains("Loading…"));
    let refused = |status| {
        Some(Answer::Refused {
            status,
            words: "x".into(),
        })
    };
    assert!(render(refused(403), None).contains("admin can see this."));
    assert!(render(refused(401), None).contains("Sign in again."));
    let late = access_problem(&Answer::<Done>::Refused {
        status: 409,
        words: String::new(),
    });
    let html = render(
        Some(got(Some(request(Standing::Expired)), Vec::new())),
        late.as_deref(),
    );
    assert!(html.contains("already decided"), "{html}");
}

#[test]
fn a_link_with_a_bad_code_asks_for_no_request() {
    assert_eq!(
        agent_path(Some(CODE)),
        "/api/manage/agent-access?code=K7QM-2XWD"
    );
    assert_eq!(agent_path(Some("x&y=z")), AGENT_PATH);
    assert_eq!(agent_path(None), AGENT_PATH);
}
