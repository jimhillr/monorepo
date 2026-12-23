//! Who is calling: the caller's IP address, or its /64 for IPv6, since one
//! home or phone holds a whole /64. A pass is bound to its client
//! ([`crate::pass`]) and the limits count by client ([`crate::limits`]).
//! The address itself is never stored or logged.

use std::net::IpAddr;

/// One caller. It never prints, so an address can't reach a log.
#[derive(Clone, PartialEq, Eq)]
pub struct Client(String);

impl Client {
    /// The client an address is: IPv4 as it is, IPv6 by its /64 (an IPv4
    /// address written as IPv6 counts as the IPv4 one). Anything else, which
    /// Cloudflare never sends, is one shared "unknown" client.
    #[must_use]
    pub fn of(ip: Option<&str>) -> Self {
        Self(
            match ip.map(str::trim).and_then(|s| s.parse::<IpAddr>().ok()) {
                Some(IpAddr::V4(v4)) => v4.to_string(),
                Some(IpAddr::V6(v6)) => v6.to_ipv4_mapped().map_or_else(
                    || {
                        let s = v6.segments();
                        format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
                    },
                    |v4| v4.to_string(),
                ),
                None => "unknown".to_string(),
            },
        )
    }

    /// The client as bytes to hash, never to keep.
    pub(crate) fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Client(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv6_counts_by_its_64_and_mapped_ipv4_as_ipv4() {
        let of = |ip| Client::of(Some(ip));
        assert_eq!(of("203.0.113.9").as_bytes(), b"203.0.113.9");
        assert_eq!(of("2001:db8:1:2:aaaa::1"), of("2001:db8:1:2:bbbb::9"));
        assert_ne!(of("2001:db8:1:2::1"), of("2001:db8:1:3::1"));
        assert_eq!(of("::ffff:203.0.113.9"), of("203.0.113.9"));
        assert_eq!(Client::of(None), of("not an address"));
    }

    #[test]
    fn it_never_prints_the_address() {
        assert_eq!(
            format!("{:?}", Client::of(Some("203.0.113.9"))),
            "Client(..)"
        );
    }
}
