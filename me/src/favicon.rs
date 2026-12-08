//! Versioned links to the site's icons. Browsers keep a favicon in a
//! cache of their own that ignores `Cache-Control`, so after the icon
//! changed (the jimhillr favicon system, #1285) tabs kept showing the old
//! one while the header showed the new "hi" (Jim, 2026-12-08: "The
//! favicon also does not match the site header"). Each link carries a
//! short hash of the file it points to, so a new icon is a new URL.

/// `/favicon.svg?v=<hash>`, for the tab icon and the header mark.
#[must_use]
pub fn svg() -> String {
    format!(
        "/favicon.svg?v={}",
        version(include_bytes!("../assets/favicon.svg"))
    )
}

/// `/apple-touch-icon.png?v=<hash>`, for home screens.
#[must_use]
pub fn touch() -> String {
    format!(
        "/apple-touch-icon.png?v={}",
        version(include_bytes!("../assets/apple-touch-icon.png"))
    )
}

/// The first 8 hex digits of the bytes' FNV-1a hash: stable across builds
/// and platforms, and new whenever the file changes.
fn version(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{:08x}", hash >> 32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_file_is_a_new_url() {
        assert_eq!(version(b"hi"), version(b"hi"));
        assert_ne!(version(b"hi"), version(b"hello"));
        assert!(svg().starts_with("/favicon.svg?v="));
        assert_eq!(svg().len(), "/favicon.svg?v=".len() + 8);
    }
}
