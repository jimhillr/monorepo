//! The seasonal touch in the header (`design_system` decision 0006): a few
//! snowflakes, petals, suns or leaves that fall when it appears, then rest.
//!
//! It is behind the `seasonal_touches` flag, which the admin turns on for
//! chosen people or everyone signed in (the Flags page). Its look is a copy
//! of the design system's `css/seasons.css`, since the classic look links
//! none of its sheets.

use crate::Route;
use crate::account::Account;

/// Whether the touch shows to `account` (`None` when signed out) on
/// `route`: never where a learner writes, where anything moving would pull
/// at them, nor while a session is on (`locked`).
#[must_use]
pub fn shows(account: Option<&Account>, route: &Route, locked: bool) -> bool {
    let writing = matches!(route, Route::Letter {} | Route::Word {} | Route::Capital {});
    account.is_some_and(|a| a.seasonal_touches) && !writing && !locked
}

#[cfg(test)]
mod tests {
    use super::shows;
    use crate::Route;
    use crate::account::Role;
    use crate::account::tests::holding;

    #[test]
    fn only_someone_it_is_on_for_sees_it_and_never_while_writing() {
        let mut account = holding(&[Role::Admin]);
        assert!(!shows(Some(&account), &Route::Home {}, false));
        account.seasonal_touches = true;
        let on = Some(&account);
        assert!(shows(on, &Route::Home {}, false));
        assert!(shows(on, &Route::Money {}, false));
        assert!(!shows(None, &Route::Home {}, false));
        assert!(!shows(on, &Route::Home {}, true), "a learner's session");
        for route in [Route::Letter {}, Route::Word {}, Route::Capital {}] {
            assert!(!shows(on, &route, false), "{route}");
        }
    }

    #[test]
    fn the_sheet_is_the_design_systems() {
        assert_eq!(
            include_str!("../public/assets/seasonal.css"),
            include_str!("../../../design_system/css/seasons.css"),
            "copy design_system/css/seasons.css to public/assets/seasonal.css"
        );
    }
}
