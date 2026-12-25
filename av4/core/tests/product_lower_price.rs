//! Offering a lower price from a past campaign (AVF-071).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::campaign::Campaign;
use av4_core::order::Item;
use av4_core::products::lookup::LineMarks;
use av4_core::products::lower_price::{
    choose, offers, page_label, page_number, past_campaigns, question, take,
};
use common::{campaign, m, new_database, product, stock_catalog};

fn of(year: u16, number: u16) -> Campaign {
    Campaign { year, number }
}

#[test]
fn avf_071_looking_back_zero_campaigns_turns_it_off() {
    assert_eq!(past_campaigns(campaign(9), 26, 0), []);
}

#[test]
fn avf_071_up_to_three_campaigns_are_looked_back_over() {
    assert_eq!(past_campaigns(campaign(9), 26, 1), [campaign(8)]);
    assert_eq!(
        past_campaigns(campaign(9), 26, 2),
        [campaign(8), campaign(7)]
    );
    assert_eq!(
        past_campaigns(campaign(9), 26, 3),
        [campaign(8), campaign(7), campaign(6)]
    );
    assert_eq!(past_campaigns(campaign(9), 26, 7).len(), 3);
}

#[test]
fn avf_071_before_campaign_1_comes_last_years_last_campaign() {
    assert_eq!(
        past_campaigns(campaign(1), 26, 3),
        [of(2006, 26), of(2006, 25), of(2006, 24)]
    );
    assert_eq!(
        past_campaigns(campaign(2), 26, 3),
        [campaign(1), of(2006, 26), of(2006, 25)]
    );
    assert_eq!(
        past_campaigns(campaign(3), 21, 3),
        [campaign(2), campaign(1), of(2006, 21)]
    );
    assert_eq!(
        past_campaigns(campaign(4), 26, 3),
        [campaign(3), campaign(2), campaign(1)]
    );
}

#[test]
fn avf_071_only_lower_prices_above_zero_are_offered() {
    let db = new_database();
    let mut lower = product(8, "123-456", "Night Cream", "6.99");
    lower.page = "45".to_owned();
    stock_catalog(
        &db,
        &[
            lower,
            product(7, "123-456", "Night Cream", "9.99"),
            product(6, "123-456", "Night Cream", "0.00"),
        ],
    );
    let found = offers(
        &db,
        "123-456",
        m("8.99"),
        &past_campaigns(campaign(9), 26, 3),
    )
    .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].campaign, campaign(8));
    assert_eq!(found[0].price, m("6.99"));
    assert_eq!(found[0].page, "45");
}

#[test]
fn avf_071_each_past_campaign_is_asked_about_in_turn() {
    let db = new_database();
    stock_catalog(
        &db,
        &[
            product(8, "123-456", "Night Cream", "6.99"),
            product(7, "123-456", "Night Cream", "7.49"),
            product(6, "123-456", "Night Cream", "5.00"),
        ],
    );
    let past = past_campaigns(campaign(9), 26, 2);
    let found = offers(&db, "123-456", m("8.99"), &past).unwrap();
    let asked: Vec<u16> = found.iter().map(|offer| offer.campaign.number).collect();
    assert_eq!(asked, [8, 7]);
}

#[test]
fn avf_071_the_last_yes_is_the_price_used() {
    let db = new_database();
    stock_catalog(
        &db,
        &[
            product(8, "123-456", "Night Cream", "6.99"),
            product(7, "123-456", "Night Cream", "7.49"),
        ],
    );
    let found = offers(
        &db,
        "123-456",
        m("8.99"),
        &past_campaigns(campaign(9), 26, 3),
    )
    .unwrap();
    assert_eq!(choose(&found, |_| true).unwrap().price, m("7.49"));
    assert_eq!(
        choose(&found, |offer| offer.campaign.number == 8)
            .unwrap()
            .price,
        m("6.99")
    );
    assert_eq!(choose(&found, |_| false), None);
}

#[test]
fn avf_071_the_question_shows_both_prices() {
    let db = new_database();
    let mut lower = product(8, "123-456", "Night Cream", "6.99");
    lower.page = "045".to_owned();
    stock_catalog(&db, &[lower]);
    let found = offers(&db, "123-456", m("8.99"), &[campaign(8)]).unwrap();
    let item = Item {
        catalog_number: "123-456".to_owned(),
        page: "012".to_owned(),
        product: "Night Cream".to_owned(),
        shade: "Rose".to_owned(),
        size: "1 oz".to_owned(),
        ..Item::default()
    };
    assert_eq!(
        question(&found[0], campaign(9), &item, m("8.99")),
        "Campaign: 8\nPrice: $6.99\nProduct: 123-456\nPage: 045\nDesc: Night Cream\n\
         Shade: Rose\nSize: 1 oz\n\nHas A Lower Price Than:\n\n\
         Campaign: 9\nPrice: $8.99\nProduct: 123-456\nPage: 012\nDesc: Night Cream\n\
         Shade: Rose\nSize: 1 oz\n\nDo you wish to use the lower price?\n"
    );
}

#[test]
fn avf_071_a_taken_offer_changes_the_price_page_and_campaign() {
    let db = new_database();
    let mut lower = product(8, "123-456", "Night Cream", "6.99");
    lower.page = "45".to_owned();
    stock_catalog(&db, &[lower]);
    let found = offers(&db, "123-456", m("8.99"), &[campaign(8)]).unwrap();
    let mut item = Item {
        catalog_number: "123-456".to_owned(),
        page: "012".to_owned(),
        unit_price: m("8.99"),
        from_campaign: 9,
        ..Item::default()
    };
    let mut marks = LineMarks {
        entered_unit_price: m("8.99"),
        entered_page: "012".to_owned(),
        ..LineMarks::default()
    };

    take(&mut item, &mut marks, &found[0]);

    assert_eq!(item.unit_price, m("6.99"));
    assert_eq!(item.page, "C#08-045");
    assert_eq!(item.from_campaign, 8);
    assert!(marks.entered_used_lower_price);
    assert_eq!(marks.entered_unit_price, m("8.99"));
    assert_eq!(marks.entered_page, "012");
}

#[test]
fn avf_071_an_item_from_stock_keeps_campaign_99() {
    let db = new_database();
    stock_catalog(&db, &[product(8, "123-456", "Night Cream", "6.99")]);
    let found = offers(&db, "123-456", m("8.99"), &[campaign(8)]).unwrap();
    let mut item = Item {
        from_campaign: 99,
        ..Item::default()
    };
    take(&mut item, &mut LineMarks::default(), &found[0]);
    assert_eq!(item.from_campaign, 99);
}

#[test]
fn avf_071_the_page_reads_campaign_and_page() {
    assert_eq!(page_label(8, "45"), "C#08-045");
    assert_eq!(page_label(12, "123"), "C#12-123");
    assert_eq!(page_label(3, ""), "C#03-000");
    assert_eq!(page_label(3, " 7 "), "C#03-007");
    assert_eq!(page_label(3, "1234"), "C#03-234");
    assert_eq!(page_number("C#08-045"), "045");
    assert_eq!(page_number("045"), "045");
    assert_eq!(page_number("C#08"), "C#08");
}
