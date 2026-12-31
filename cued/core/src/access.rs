//! Who may see a person's watchlist and what they watched.

/// Whether `viewer` may read `owner`'s watchlist and watched records: the
/// owner always, their current partner while they share, and nobody else.
///
/// Reading is all a partner may do; only the owner ever changes a list.
#[must_use]
pub fn may_read<A: PartialEq>(viewer: &A, owner: &A, owners_partner: Option<&A>) -> bool {
    viewer == owner || owners_partner == Some(viewer)
}

#[cfg(test)]
mod tests {
    use super::may_read;

    #[test]
    fn cued_009_only_the_owner_and_their_partner_may_read() {
        assert!(may_read(&"jim", &"jim", None));
        assert!(may_read(&"sam", &"jim", Some(&"sam")));
        assert!(!may_read(&"kim", &"jim", Some(&"sam")));
        assert!(!may_read(&"sam", &"jim", None), "sharing has ended");
    }
}
