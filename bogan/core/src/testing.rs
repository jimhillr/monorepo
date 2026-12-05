//! Sample values for unit tests: the brief's oak cutting board, which
//! passes every rule.

use crate::schema::{Check, Evidence, Hop, Listing, Price, Seller, Stage, Verification};

/// A declared hop with every field filled in.
pub fn hop(stage: Stage, evidence: Evidence, who: &str) -> Hop {
    Hop {
        stage,
        what: format!("{stage} step"),
        who: who.to_owned(),
        place: "Bloomington, Indiana, US".to_owned(),
        evidence,
        proof: None,
        checked: None,
        verified: None,
    }
}

/// A sample listing: documented material, verified making, declared
/// shipping.
pub fn listing() -> Listing {
    let mut material = hop(
        Stage::Material,
        Evidence::Documented,
        "Hollow Creek Sawmill",
    );
    material.proof = Some("Mill invoice, October 2026".to_owned());
    material.checked = Some(Check {
        by: "jim".to_owned(),
        on: "2026-12-02".to_owned(),
    });
    let mut making = hop(
        Stage::Making,
        Evidence::Verified,
        "Ridge Woodshop (Sam Ridge)",
    );
    making.verified = Some(Verification {
        by: "jim".to_owned(),
        on: "2026-12-03".to_owned(),
        note: "Video call of the workshop".to_owned(),
    });
    Listing {
        id: "example-oak-cutting-board".to_owned(),
        seller: "example-ridge-woodshop".to_owned(),
        title: "White oak cutting board".to_owned(),
        example: true,
        price: Price {
            amount: 85_00,
            currency: "USD".to_owned(),
        },
        buy_url: "https://ridgewoodshop.example/boards/oak".to_owned(),
        photos: Vec::new(),
        hops: vec![
            material,
            making,
            hop(Stage::Shipping, Evidence::Declared, "USPS"),
        ],
    }
}

/// A sample seller.
pub fn seller() -> Seller {
    Seller {
        id: "example-ridge-woodshop".to_owned(),
        name: "Ridge Woodshop".to_owned(),
        place: "Bloomington, Indiana, US".to_owned(),
        url: None,
        example: true,
        consent: None,
    }
}
