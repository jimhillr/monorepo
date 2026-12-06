//! Which offer shows which broadcast, for a fan in or out of the team's
//! home market. No antenna is counted (Jim, 2026-12-05).

use super::offers::Offer;
use super::outlet::{Broadcast, Outlet, Reach};

/// The one thing the page asks a fan: are they in the team's home TV
/// market? Never an address or location (Jim, 2026-12-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FanMarket {
    /// Their local CBS and FOX stations are the team's.
    In,
    /// Anywhere else in the US.
    Out,
}

impl FanMarket {
    /// Both answers, in market first.
    pub const BOTH: [FanMarket; 2] = [FanMarket::In, FanMarket::Out];
}

/// Whether anyone can watch `broadcast` without paying: a national game
/// on `YouTube`.
#[must_use]
pub fn is_free(broadcast: Broadcast) -> bool {
    broadcast.outlet == Outlet::Youtube && broadcast.reach == Reach::National
}

/// Whether `offer` shows `broadcast` to a fan in `fan`'s market.
///
/// - A national broadcast: when the offer carries the outlet.
/// - A regional Sunday afternoon game on CBS or FOX: in market, when the
///   offer carries that network's local station; out of market, only
///   Sunday Ticket. The fan's own station may pick the game some weeks,
///   but that isn't promised, so it isn't counted.
/// - The local simulcast of a cable or streaming game: in market only,
///   when the offer carries every local station.
#[must_use]
pub fn shows(offer: &Offer, broadcast: Broadcast, fan: FanMarket) -> bool {
    let carries = offer.carries.contains(&broadcast.outlet);
    match broadcast.reach {
        Reach::National => carries,
        Reach::Regional => match fan {
            FanMarket::In => carries,
            FanMarket::Out => offer.out_of_market_sundays,
        },
        Reach::HomeMarkets => fan == FanMarket::In && carries,
    }
}

#[cfg(test)]
mod tests {
    use super::super::offers::Period;
    use super::*;

    fn offer(carries: &[Outlet], sundays: bool) -> Offer {
        Offer {
            id: "test".into(),
            name: "Test".into(),
            carries: carries.to_vec(),
            out_of_market_sundays: sundays,
            price_cents: 100,
            period: Period::Month,
            source: "https://example.com".into(),
            vendor_page: true,
            checked: "2026-12-05".into(),
            note: String::new(),
        }
    }

    fn broadcast(outlet: Outlet, reach: Reach) -> Broadcast {
        Broadcast { outlet, reach }
    }

    #[test]
    fn regional_games_need_the_local_network_or_sunday_ticket() {
        let fox = offer(&[Outlet::Fox], false);
        let ticket = offer(&[], true);
        let game = broadcast(Outlet::Fox, Reach::Regional);
        assert!(shows(&fox, game, FanMarket::In));
        assert!(!shows(&fox, game, FanMarket::Out));
        assert!(shows(&ticket, game, FanMarket::Out));
        assert!(!shows(&ticket, game, FanMarket::In));
    }

    #[test]
    fn local_simulcasts_are_in_market_only() {
        let live_tv = offer(&[Outlet::Cbs, Outlet::Local], false);
        let game = broadcast(Outlet::Local, Reach::HomeMarkets);
        assert!(shows(&live_tv, game, FanMarket::In));
        assert!(!shows(&live_tv, game, FanMarket::Out));
    }

    #[test]
    fn national_games_need_the_outlet_anywhere() {
        let prime = offer(&[Outlet::Prime], false);
        let game = broadcast(Outlet::Prime, Reach::National);
        for fan in FanMarket::BOTH {
            assert!(shows(&prime, game, fan));
            assert!(!shows(&offer(&[Outlet::Espn], true), game, fan));
        }
    }

    #[test]
    fn only_national_youtube_is_free() {
        assert!(is_free(broadcast(Outlet::Youtube, Reach::National)));
        assert!(!is_free(broadcast(Outlet::Youtube, Reach::Regional)));
        assert!(!is_free(broadcast(Outlet::Netflix, Reach::National)));
    }
}
