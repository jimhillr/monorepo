//! The redirects Cloudflare Pages answers for the exported site.
use std::fs;

#[test]
fn test_redirects_file_sends_the_bare_address_to_the_home_page() {
    let redirects = fs::read_to_string("_redirects").expect("Failed to read _redirects");
    let rules: Vec<&str> = redirects
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    assert_eq!(rules, ["/ /en-US/ 301"]);
}

#[test]
fn test_export_copies_redirects_file_to_its_root() {
    let main = fs::read_to_string("src/main.rs").expect("Failed to read src/main.rs");
    assert!(
        main.contains(r#".static_alias("/_redirects", "_redirects")"#),
        "src/main.rs should alias _redirects to the export's root"
    );
}
