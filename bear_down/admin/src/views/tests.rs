use super::*;

fn render(standing: Standing, live: Option<Live>) -> String {
    #[component]
    fn Harness(standing: Standing, live: Option<Live>) -> Element {
        rsx! { Page { standing, live, on_sign_in: |()| {}, on_sign_out: |()| {} } }
    }
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { standing, live });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

fn me() -> Me {
    Me {
        email: Some("a@example.com".into()),
        waiting: 1,
        ..Me::default()
    }
}

fn token() -> Token {
    Token("secret-token".into())
}

fn problem(key: &str) -> Problem {
    Problem {
        key: key.into(),
        what: format!("{key} is broken."),
        fix: format!("Mend {key}."),
    }
}

fn admin(live: Option<Live>) -> String {
    let standing = Standing::Admin {
        me: me(),
        token: token(),
    };
    render(standing, live)
}

#[test]
fn only_an_admin_sees_the_admin_pages() {
    let html = admin(Some(Some(vec![])));
    assert!(html.contains("People and access") && html.contains("Flags"));
    assert!(html.contains("1 person is asking for access"));
    for standing in [
        Standing::Loading,
        Standing::SignedOut,
        Standing::Stopped(Outcome::Left),
        Standing::NoAccess {
            me: me(),
            token: token(),
        },
        Standing::Unavailable("Down.".into()),
    ] {
        let html = render(standing.clone(), Some(Some(vec![problem("odds")])));
        assert!(!html.contains("People and access"), "{standing:?}");
        assert!(!html.contains("Mend odds."), "{standing:?}");
    }
}

/// The foot of the page says whose it is, with this year (COPY-101).
#[test]
fn the_footer_says_whose_it_is() {
    let html = admin(Some(Some(vec![])));
    let footer = html.split("admin-footer").nth(1).expect("a footer");
    assert!(footer.contains("Jim Hill") && footer.contains("/help#privacy"));
}

#[test]
fn what_is_wrong_comes_first_each_with_its_fix() {
    let html = admin(Some(Some(vec![problem("scores"), problem("odds")])));
    assert!(html.contains("2 things are wrong right now"));
    for words in ["scores is broken.", "Mend scores.", "Mend odds."] {
        assert!(html.contains(words), "{words}");
    }
    assert!(html.find("Mend odds.") < html.find("People and access"));
    assert!(admin(Some(Some(vec![problem("odds")]))).contains("1 thing is wrong right now"));
}

#[test]
fn a_live_service_that_says_nothing_is_not_all_well() {
    let well = "Nothing is wrong right now.";
    assert!(admin(Some(Some(vec![]))).contains(well));
    assert!(!admin(Some(None)).contains(well));
    assert!(admin(Some(None)).contains("didn't answer"));
    assert!(!admin(None).contains(well));
}

#[test]
fn someone_without_access_is_told_so_and_cannot_ask_yet() {
    let html = render(
        Standing::NoAccess {
            me: me(),
            token: token(),
        },
        None,
    );
    assert!(html.contains("You don't have access to this page"));
    assert!(html.contains("a@example.com") && html.contains(SIGN_OUT_LABEL));
    assert!(!html.contains("Request access"));
}

#[test]
fn signed_out_offers_the_button_and_the_way_back() {
    let html = render(Standing::SignedOut, None);
    assert!(html.contains(SIGN_IN_LABEL) && html.contains("href=\"/\""));
    assert!(!html.contains(SIGN_OUT_LABEL));
}

#[test]
fn the_token_is_never_in_the_page() {
    for html in [
        admin(None),
        render(
            Standing::NoAccess {
                me: me(),
                token: token(),
            },
            None,
        ),
    ] {
        assert!(!html.contains("secret-token"));
    }
}

#[test]
fn an_admin_can_open_the_visitors_page() {
    assert!(admin(None).contains(">Visitors</button>"));
    assert!(!render(Standing::SignedOut, None).contains("Visitors"));
}
