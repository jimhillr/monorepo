use super::*;
use crate::{Day, Open, Privacy};

fn place(inbox: Inbox, href: &str) -> Place {
    Place {
        inbox,
        href: href.to_owned(),
    }
}

fn draw(places: Vec<Place>, attention: Option<Attention>) -> String {
    #[component]
    fn Page(places: Vec<Place>, attention: Option<Attention>) -> Element {
        rsx! { AdminInbox { product: "Blue Eel", places, attention, on_open: |_| {} } }
    }
    let mut dom = VirtualDom::new_with_props(Page, PageProps { places, attention });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn accs_002_every_product_lists_its_inboxes_in_the_same_order() {
    let html = draw(
        vec![
            place(Inbox::Access, "/experts"),
            place(Inbox::Support, "/support-inbox"),
        ],
        Some(Attention {
            support: Some(Open { open: 2 }),
            access: Some(Open { open: 0 }),
            ..Attention::default()
        }),
    );
    let at = |text: &str| html.find(text).unwrap_or_else(|| panic!("{text}: {html}"));
    assert!(at("Support requests") < at("Access requests"));
    assert!(at("2 waiting") < at("Nothing waiting"));
    assert!(html.contains(r#"href="/support-inbox""#), "{html}");
    // One the product doesn't have isn't there.
    assert!(!html.contains("Privacy requests"), "{html}");
}

#[test]
fn a_date_shows_beside_privacy_requests_only() {
    let html = draw(
        vec![
            place(Inbox::Privacy, "/privacy-inbox"),
            place(Inbox::Support, "/support-inbox"),
        ],
        Some(Attention {
            privacy: Some(Privacy {
                open: 1,
                oldest_due: Day::parse("2027-01-05"),
            }),
            ..Attention::default()
        }),
    );
    assert_eq!(html.matches("Oldest due 2027-01-05").count(), 1, "{html}");
    // Support isn't counted yet: no number, rather than a wrong one.
    assert_eq!(html.matches("admin-inbox-count").count(), 1, "{html}");
}

#[test]
fn no_counts_yet_still_opens_every_inbox() {
    let html = draw(vec![place(Inbox::Feedback, "/feedback-inbox")], None);
    assert!(
        html.contains("What waits for Blue Eel&#39;s admin."),
        "{html}"
    );
    assert!(html.contains(r#"href="/feedback-inbox""#), "{html}");
    assert!(!html.contains("admin-inbox-count"), "{html}");
}
