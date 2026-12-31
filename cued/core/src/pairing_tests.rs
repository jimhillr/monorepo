use super::*;

const NOBODY: Partnered = Partnered {
    maker: false,
    accepter: false,
};

fn from_jim() -> Option<Invite<&'static str>> {
    invite("jim", false, 1_000).ok()
}

#[test]
fn cued_007_a_link_pairs_its_maker_with_whoever_accepts() {
    let pair = accept(from_jim(), "sam", NOBODY, 1_000);
    let pair = pair.as_ref();
    assert_eq!(pair.map(|p| p.partner_of(&"jim")), Ok(Some(&"sam")));
    assert_eq!(pair.map(|p| p.partner_of(&"sam")), Ok(Some(&"jim")));
    assert_eq!(pair.map(|p| p.partner_of(&"kim")), Ok(None));
}

#[test]
fn cued_007_a_link_works_for_seven_days() {
    let last_second = 1_000 + INVITE_SECONDS - 1;
    assert!(accept(from_jim(), "sam", NOBODY, last_second).is_ok());
    assert_eq!(
        accept(from_jim(), "sam", NOBODY, last_second + 1),
        Err(PairingError::LinkNoLongerWorks)
    );
}

#[test]
fn cued_007_a_used_cancelled_or_wrong_link_pairs_nobody() {
    assert_eq!(
        accept(None, "sam", NOBODY, 1_000),
        Err(PairingError::LinkNoLongerWorks)
    );
}

#[test]
fn cued_007_nobody_accepts_their_own_link() {
    assert_eq!(
        accept(from_jim(), "jim", NOBODY, 1_000),
        Err(PairingError::OwnLink)
    );
}

#[test]
fn cued_008_a_person_with_a_partner_neither_invites_nor_accepts() {
    assert_eq!(
        invite("jim", true, 1_000),
        Err(PairingError::YouHaveAPartner)
    );
    let accepter = Partnered {
        maker: false,
        accepter: true,
    };
    assert_eq!(
        accept(from_jim(), "sam", accepter, 1_000),
        Err(PairingError::YouHaveAPartner)
    );
    // The maker paired with someone else since: the link says only that it
    // no longer works, never that they have a partner.
    let maker = Partnered {
        maker: true,
        accepter: false,
    };
    assert_eq!(
        accept(from_jim(), "sam", maker, 1_000),
        Err(PairingError::LinkNoLongerWorks)
    );
}

#[test]
fn a_partnership_is_the_same_whoever_invited() {
    assert_eq!(
        Partnership::new("jim", "sam"),
        Partnership::new("sam", "jim")
    );
    assert_eq!(Partnership::new("sam", "jim").people(), (&"jim", &"sam"));
}
