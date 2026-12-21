//! Who may use the experts' pages. Blue Eel reads it from the one answer
//! to "who is this account" (`crate::account`, `GET /api/me`, sparkhill
//! decision 0008 item 3); the server checked the token, then Blue Eel's
//! access schema (`../authz/schema.zed`, sparkhill decision 0002). The
//! page only shows what the server said: the server, not this code, is
//! what keeps everyone else out.

use crate::account::{Account, Role};

/// The signed-in adult's access token for the app's API, kept in memory
/// only, for the Experts page and **Ask to join** to call the server
/// with. Its `Debug` never shows it.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(pub String);

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token(..)")
    }
}

/// Where the app stands with the person using it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Access {
    /// Nobody is signed in.
    SignedOut,
    /// Signed in, and the server says they may review the letters
    /// (`tune`). `admin` is whether they may also appoint domain experts
    /// (`appoint`), and `waiting` how many people are asking for access
    /// (the admin only; 0 for an expert). `agreement` while an expert
    /// hasn't accepted the expert agreement: it opens before any of their
    /// pages (sparkhill decision 0008 item 7).
    Expert {
        name: String,
        admin: bool,
        waiting: usize,
        agreement: bool,
        token: Token,
    },
    /// Signed in, but nobody has appointed them: **Ask to join**, where
    /// they ask with a short note and see where their request stands.
    /// `email` is the verified email the Worker read from their token,
    /// only to show them who they would ask as.
    NotAppointed { email: Option<String>, token: Token },
    /// Sign-in or the server failed; the words say what to do.
    Unavailable(String),
}

impl Access {
    /// What the signed-in `account` may do on the experts' pages: the
    /// admin's and an expert's pages, or **Ask to join** for anyone else.
    #[must_use]
    pub fn from_account(account: &Account) -> Access {
        let admin = account.holds(Role::Admin);
        if admin || account.holds(Role::Expert) {
            Access::Expert {
                name: account.name(),
                admin,
                waiting: if admin {
                    account.waiting.expert_requests.unwrap_or(0)
                } else {
                    0
                },
                agreement: !admin && account.waiting.expert_agreement,
                token: account.token.clone(),
            }
        } else {
            Access::NotAppointed {
                email: account.email.clone(),
                token: account.token.clone(),
            }
        }
    }

    /// Whether someone is signed in, so the page offers to sign out.
    #[must_use]
    pub fn signed_in(&self) -> bool {
        matches!(self, Access::Expert { .. } | Access::NotAppointed { .. })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::account::tests::holding;

    pub fn token() -> Token {
        Token("t".into())
    }

    #[test]
    fn an_expert_and_the_admin_are_named_by_the_account() {
        assert_eq!(
            Access::from_account(&holding(&[Role::Expert, Role::Guardian])),
            Access::Expert {
                name: "ana@example.com".into(),
                admin: false,
                waiting: 0,
                agreement: false,
                token: token(),
            }
        );
        let mut admin = holding(&[Role::Admin]);
        admin.waiting.expert_requests = Some(2);
        assert_eq!(
            Access::from_account(&admin),
            Access::Expert {
                name: "ana@example.com".into(),
                admin: true,
                waiting: 2,
                agreement: false,
                token: token(),
            }
        );
    }

    #[test]
    fn an_expert_meets_the_agreement_first_and_the_admin_never_does() {
        let mut expert = holding(&[Role::Expert]);
        expert.waiting.expert_agreement = true;
        assert!(matches!(
            Access::from_account(&expert),
            Access::Expert {
                agreement: true,
                ..
            }
        ));
        let mut admin = holding(&[Role::Admin]);
        admin.waiting.expert_agreement = true;
        assert!(matches!(
            Access::from_account(&admin),
            Access::Expert {
                agreement: false,
                ..
            }
        ));
    }

    #[test]
    fn anyone_else_gets_the_page_that_asks_to_join() {
        for roles in [&[][..], &[Role::Guardian], &[Role::Educator]] {
            assert_eq!(
                Access::from_account(&holding(roles)),
                Access::NotAppointed {
                    email: Some("ana@example.com".into()),
                    token: token(),
                }
            );
        }
    }

    #[test]
    fn the_token_never_shows_in_debug_output() {
        let access = Access::from_account(&holding(&[]));
        assert!(!format!("{access:?}").contains("\"t\""));
    }

    #[test]
    fn only_signed_in_people_can_sign_out() {
        assert!(Access::from_account(&holding(&[])).signed_in());
        assert!(Access::from_account(&holding(&[Role::Expert])).signed_in());
        assert!(!Access::SignedOut.signed_in());
        assert!(!Access::Unavailable(String::new()).signed_in());
    }
}
