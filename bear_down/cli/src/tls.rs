//! The process's TLS crypto provider: rustls on `aws-lc-rs`, so every HTTPS
//! call (nflverse's `games.csv`, injuries, stats) offers the hybrid
//! post-quantum key exchange `X25519MLKEM768` first (security rule 6,
//! IMG-004 in standards/docs/containers.md). `reqwest`'s `rustls` feature
//! already picks `aws-lc-rs` for its own clients; installing it as the
//! process default too means nothing in this binary falls back to a
//! provider without post-quantum key exchange. Roots come from the system
//! store (`/etc/ssl/certs` on the odds Container's base), through
//! `rustls-platform-verifier`, never a bundled list.

use rustls::crypto::CryptoProvider;

/// The `aws-lc-rs` provider, post-quantum key exchange first.
#[must_use]
pub fn provider() -> CryptoProvider {
    rustls::crypto::aws_lc_rs::default_provider()
}

/// Installs [`provider`] as the process default, once, before any HTTPS
/// call. A second call, or one after another default was installed, keeps
/// the first.
pub fn install() {
    // `install_default` fails only when a default is already installed,
    // which is fine: the first one stays.
    let _ = provider().install_default();
}

#[cfg(test)]
mod tests {
    use rustls::NamedGroup;

    use super::*;

    /// The key exchange the provider must offer first.
    const POST_QUANTUM_GROUP: NamedGroup = NamedGroup::X25519MLKEM768;

    #[test]
    fn post_quantum_key_exchange_comes_first() {
        let groups: Vec<NamedGroup> = provider().kx_groups.iter().map(|g| g.name()).collect();
        assert_eq!(groups.first(), Some(&POST_QUANTUM_GROUP), "{groups:?}");
    }

    #[test]
    fn install_sets_the_process_default_and_can_repeat() {
        install();
        install();
        let first = CryptoProvider::get_default()
            .and_then(|installed| installed.kx_groups.first().map(|group| group.name()));
        assert_eq!(first, Some(POST_QUANTUM_GROUP));
    }
}
