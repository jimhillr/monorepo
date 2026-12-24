use super::*;
use std::collections::HashSet;

/// The elements an icon may use. Nothing that loads, links or runs.
const SHAPES: [&str; 5] = ["path", "circle", "rect", "line", "polyline"];
/// The classes the stylesheet knows (`design_system/css/icons.css`).
const CLASSES: [&str; 3] = ["ds-icon-accent", "ds-icon-accent-fill", "ds-icon-spin"];

fn tags(body: &str) -> Vec<&str> {
    body.split('<')
        .skip(1)
        .map(|t| t.split([' ', '/', '>']).next().unwrap_or_default())
        .collect()
}

fn attr_values<'a>(body: &'a str, attr: &str) -> Vec<&'a str> {
    let key = format!(" {attr}=\"");
    body.match_indices(&key)
        .filter_map(|(i, _)| body[i + key.len()..].split('"').next())
        .collect()
}

#[test]
fn names_are_unique_kebab_case_and_round_trip() {
    let mut seen = HashSet::new();
    for &icon in IconName::ALL {
        let name = icon.name();
        assert!(seen.insert(name), "{name} twice");
        assert!(
            name.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
            "{name}"
        );
        assert_eq!(IconName::from_name(name), Some(icon));
        assert!(!icon.label().is_empty());
    }
    assert_eq!(IconName::from_name("material-menu"), None);
}

#[test]
fn every_icon_is_plain_shapes() {
    for &icon in IconName::ALL {
        let body = icon.body();
        assert!(!body.is_empty(), "{}", icon.name());
        for tag in tags(body) {
            assert!(SHAPES.contains(&tag), "{}: <{tag}>", icon.name());
        }
        for banned in [
            "href",
            "url(",
            "style",
            "script",
            " on",
            "<text",
            "stroke-width",
        ] {
            assert!(!body.contains(banned), "{}: {banned}", icon.name());
        }
    }
}

#[test]
fn every_icon_uses_only_known_classes() {
    for &icon in IconName::ALL {
        for value in attr_values(icon.body(), "class") {
            for class in value.split_whitespace() {
                assert!(CLASSES.contains(&class), "{}: {class}", icon.name());
            }
        }
    }
}

#[test]
fn every_icon_stays_on_the_grid() {
    for &icon in IconName::ALL {
        let body = icon.body();
        let numbers = body
            .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .filter(|s| !s.is_empty() && *s != "-" && *s != ".")
            .filter_map(|s| s.parse::<f32>().ok());
        for n in numbers {
            assert!(
                (0.0..=f32::from(GRID)).contains(&n),
                "{}: {n} is off the grid",
                icon.name()
            );
        }
    }
}

#[test]
fn the_filled_star_is_the_same_star_filled() {
    // Same outline, so a favorite button doesn't move when it is pressed.
    assert_eq!(
        IconName::StarFilled.body(),
        IconName::Star
            .body()
            .replace("/>", " fill=\"currentColor\"/>")
    );
}

#[test]
fn a_labeled_icon_is_a_named_image() {
    let s = svg(IconName::Close, Some("Close \"menu\""));
    assert!(
        s.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"ds-icon ds-icon-close\"")
    );
    assert!(s.contains(r#"role="img" aria-label="Close &quot;menu&quot;""#));
    assert!(!s.contains("aria-hidden"));
    assert!(s.ends_with("</svg>"));
}

#[test]
fn an_unlabeled_icon_is_hidden() {
    let s = svg(IconName::Menu, None);
    assert!(s.contains(r#"aria-hidden="true" focusable="false""#));
    assert!(!s.contains("role="));
    for (k, v) in SVG_ATTRS {
        assert!(s.contains(&format!(" {k}=\"{v}\"")), "{k}");
    }
}

#[test]
fn the_account_icons_exist_for_the_avatar() {
    // The avatar sign-in control (design_system_dioxus::AccountButton) uses
    // these two; keep their names stable.
    assert_eq!(IconName::from_name("account"), Some(IconName::Account));
    assert_eq!(
        IconName::from_name("account-signed-in"),
        Some(IconName::AccountSignedIn)
    );
}
