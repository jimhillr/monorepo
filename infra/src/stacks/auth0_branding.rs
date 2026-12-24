//! The jimhillr sign-in page's look in the `auth0` stack: the tenant's
//! Universal Login theme and branding in the design system's jimhillr
//! theme, the look of the public jimhillr site (Jim, 2026-12-12: "update
//! our login screen such that it has the same look and feel as our www
//! marketing page"), and the sign-in page's own address.
//!
//! Auth0 serves a custom page template (the sunrise header around the
//! sign-in box, `login_page.html`) only on a custom domain, and a free
//! tenant adds one only with a card on file for verification. Jim chose
//! that on 2026-12-12 ("I'll add a card"). So the custom domain is
//! created first; once its DNS-only CNAME is in the cloudflare stack
//! (`zones.rs`), [`CUSTOM_DOMAIN_VERIFIED`] adds the template, whose
//! plan waits for Auth0 to have verified the domain.

use crate::tfschema::auth0::{
    BuildBranding, BuildBranding_Colors, BuildBranding_UniversalLogin, BuildBrandingTheme,
    BuildBrandingTheme_Borders, BuildBrandingTheme_Colors, BuildBrandingTheme_Fonts,
    BuildBrandingTheme_Fonts_BodyText, BuildBrandingTheme_Fonts_ButtonsText,
    BuildBrandingTheme_Fonts_InputLabels, BuildBrandingTheme_Fonts_Links,
    BuildBrandingTheme_Fonts_Subtitle, BuildBrandingTheme_Fonts_Title,
    BuildBrandingTheme_PageBackground, BuildBrandingTheme_Widget, BuildCustomDomain,
    BuildCustomDomainDefault,
};
use terrars::{BuildOutput, Referable};

/// Where people sign in to every jimhillr app, on our own name, so the
/// address is ours if we ever leave Auth0 (auth_sdk decision 0004) and
/// passkeys made there keep working.
pub const SIGN_IN_DOMAIN: &str = "account.jimhillr.com";

/// Whether the page template is applied. It needs a verified custom domain
/// (done 2026-12-15) and a paid Auth0 plan: the Free plan answered
/// "402 Payment Required" to the template on 2026-12-15 (Infra Apply run
/// 49568928980), so it stays off until Jim chooses a plan.
pub const CUSTOM_DOMAIN_VERIFIED: bool = false;

/// The auth0 stack output naming the host Auth0 serves [`SIGN_IN_DOMAIN`]
/// from: the record of its CNAME verification method. (Its
/// `origin_domain_name` stays empty until the domain is ready.)
pub const SIGN_IN_ORIGIN_OUTPUT: &str = "sign_in_origin";

/// The public jimhillr site, where the jimhillr mark is served.
pub const WWW_URL: &str = "https://jimhillr-www.pages.dev";

/// The page template around Auth0's sign-in box.
pub const LOGIN_PAGE: &str = include_str!("login_page.html");

/// A jimhillr theme color: its token name in
/// `design_system/tokens/themes/jimhillr.toml` (light mode) and its value.
#[derive(Clone, Copy, Debug)]
pub struct Token {
    /// Read by the test that checks the value against the design system.
    #[cfg_attr(not(test), allow(dead_code))]
    pub name: &'static str,
    pub hex: &'static str,
}

const fn token(name: &'static str, hex: &'static str) -> Token {
    Token { name, hex }
}

/// The jimhillr theme colors the sign-in page uses. A test checks each
/// against the design system, so a theme change fails CI here until the
/// page follows it.
pub mod colors {
    use super::{Token, token};
    pub const SURFACE: Token = token("surface", "#ffffff");
    pub const BORDER: Token = token("border", "#e8e1d3");
    pub const BORDER_STRONG: Token = token("border-strong", "#857b6a");
    pub const TEXT: Token = token("text", "#18212f");
    pub const TEXT_MUTED: Token = token("text-muted", "#566173");
    pub const LINK: Token = token("link", "#2563a8");
    pub const ACCENT: Token = token("accent", "#c4432a");
    pub const ACCENT_HOVER: Token = token("accent-hover", "#a5341e");
    pub const ON_ACCENT: Token = token("on-accent", "#ffffff");
    pub const FOCUS: Token = token("focus", "#2563a8");
    pub const SUCCESS: Token = token("success", "#2e6b25");
    pub const DANGER: Token = token("danger", "#b42318");
    pub const HERO: Token = token("hero", "#16233f");
}

/// Add the theme, the branding and the custom domain.
pub fn add(stack: &mut terrars::Stack) {
    add_theme(stack);
    let logo = format!("{WWW_URL}/apple-touch-icon.png");
    let branding = BuildBranding {
        tf_id: "jimhillr".into(),
    }
    .build(stack)
    .set_logo_url(logo.as_str())
    .set_favicon_url(format!("{WWW_URL}/favicon.ico").as_str())
    .set_colors(vec![
        BuildBranding_Colors {}
            .build()
            .set_primary(colors::ACCENT.hex)
            .set_page_background(colors::HERO.hex),
    ])
    .set_prevent_destroy(true);

    let domain = BuildCustomDomain {
        tf_id: "sign_in".into(),
        domain: SIGN_IN_DOMAIN.into(),
        // Auth0 issues and renews the certificate; the DNS record is a
        // DNS-only CNAME, as Auth0's managed certificates need.
        type_: "auth0_managed_certs".into(),
    }
    .build(stack)
    .set_tls_policy("recommended")
    .set_prevent_destroy(true);
    // The domain Auth0 uses for an email that no sign-in page started, such as
    // a verification email sent again from the dashboard or the Management
    // API. Sign-in itself, and each token's issuer, follow the domain the app
    // asks, so this changes neither.
    BuildCustomDomainDefault {
        tf_id: "sign_in".into(),
        domain: domain.domain().into(),
    }
    .build(stack)
    .set_prevent_destroy(true);
    // The name Auth0 checks the domain's CNAME against, which the DNS-only `CNAME` for
    // `account` in the cloudflare stack points at (`zones::SIGN_IN_ORIGIN`).
    // Not a secret: anyone can look the CNAME up. Printed by every plan, so
    // a change to it shows up before the record goes stale.
    BuildOutput {
        tf_id: SIGN_IN_ORIGIN_OUTPUT.into(),
        value: stack
            .expr::<String>(format!(
                "try({}.verification[0].methods[0].record, \"\")",
                domain.extract_ref()
            ))
            .into(),
    }
    .build(stack);

    if CUSTOM_DOMAIN_VERIFIED {
        // Auth0 checks the CNAME on its own, retrying for up to seven days
        // (auth0_custom_domain_verification would keep a cname_api_key in
        // state, which IAC-002 refuses). The template needs the domain
        // ready, so the plan stops with a plain message until it is.
        let ready = stack.expr::<bool>(format!("{}.status == \"ready\"", domain.extract_ref()));
        let waiting = format!(
            "{SIGN_IN_DOMAIN} isn't verified in Auth0 yet: check that its CNAME resolves, then plan again."
        );
        branding
            .add_lifecycle_precondition(ready, waiting)
            .set_universal_login(vec![
                BuildBranding_UniversalLogin {
                    body: LOGIN_PAGE.into(),
                }
                .build(),
            ]);
    }
}

fn add_theme(stack: &mut terrars::Stack) {
    BuildBrandingTheme {
        tf_id: "jimhillr".into(),
    }
    .build(stack)
    .set_display_name("jimhillr")
    .set_colors(vec![
        BuildBrandingTheme_Colors {}
            .build()
            .set_primary_button(colors::ACCENT.hex)
            .set_primary_button_label(colors::ON_ACCENT.hex)
            .set_secondary_button_border(colors::BORDER_STRONG.hex)
            .set_secondary_button_label(colors::TEXT.hex)
            .set_base_hover_color(colors::ACCENT_HOVER.hex)
            .set_base_focus_color(colors::FOCUS.hex)
            .set_links_focused_components(colors::LINK.hex)
            .set_header(colors::TEXT.hex)
            .set_body_text(colors::TEXT.hex)
            .set_icons(colors::TEXT_MUTED.hex)
            .set_input_background(colors::SURFACE.hex)
            .set_input_border(colors::BORDER_STRONG.hex)
            .set_input_filled_text(colors::TEXT.hex)
            .set_input_labels_placeholders(colors::TEXT_MUTED.hex)
            .set_widget_background(colors::SURFACE.hex)
            .set_widget_border(colors::BORDER.hex)
            .set_error(colors::DANGER.hex)
            .set_success(colors::SUCCESS.hex),
    ])
    .set_borders(vec![
        BuildBrandingTheme_Borders {}
            .build()
            // Pill buttons and rounded inputs (radius-sm 8px), a card with
            // radius-xl 24px and a soft shadow, like the site's cards.
            .set_buttons_style("pill")
            .set_button_border_radius(10.0)
            .set_button_border_weight(2.0)
            .set_inputs_style("rounded")
            .set_input_border_radius(8.0)
            .set_input_border_weight(1.0)
            .set_widget_corner_radius(24.0)
            .set_widget_border_weight(0.0)
            .set_show_widget_shadow(true),
    ])
    .set_fonts(vec![
        BuildBrandingTheme_Fonts {}
            .build()
            .set_font_url("")
            .set_links_style("normal")
            .set_reference_text_size(16.0)
            .set_title(vec![
                BuildBrandingTheme_Fonts_Title {}
                    .build()
                    .set_bold(true)
                    // Sizes are percentages of the reference size (75 to 150): heavy
                    // headlines like the site.
                    .set_size(150.0),
            ])
            .set_subtitle(vec![
                BuildBrandingTheme_Fonts_Subtitle {}
                    .build()
                    .set_bold(false)
                    .set_size(100.0),
            ])
            .set_body_text(vec![
                BuildBrandingTheme_Fonts_BodyText {}
                    .build()
                    .set_bold(false)
                    .set_size(100.0),
            ])
            .set_buttons_text(vec![
                BuildBrandingTheme_Fonts_ButtonsText {}
                    .build()
                    .set_bold(true)
                    .set_size(100.0),
            ])
            .set_input_labels(vec![
                BuildBrandingTheme_Fonts_InputLabels {}
                    .build()
                    .set_bold(false)
                    .set_size(100.0),
            ])
            .set_links(vec![
                BuildBrandingTheme_Fonts_Links {}
                    .build()
                    .set_bold(true)
                    .set_size(100.0),
            ]),
    ])
    .set_page_background(vec![
        BuildBrandingTheme_PageBackground {}
            .build()
            // The site's night-sky hero until the template draws the
            // whole sunrise.
            .set_background_color(colors::HERO.hex)
            .set_background_image_url("")
            .set_page_layout("center"),
    ])
    .set_widget(vec![
        BuildBrandingTheme_Widget {}
            .build()
            .set_logo_url(format!("{WWW_URL}/apple-touch-icon.png").as_str())
            .set_logo_position("center")
            .set_logo_height(52.0)
            .set_header_text_alignment("center")
            .set_social_buttons_layout("bottom"),
    ])
    .set_prevent_destroy(true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn design_system(path: &str) -> String {
        let full = format!("{}/../design_system/{path}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("read {full}: {e}"))
    }

    /// A light-mode color token of the jimhillr theme, as a hex value.
    fn theme_hex(name: &str) -> String {
        let theme: toml::Table = toml::from_str(&design_system("tokens/themes/jimhillr.toml"))
            .unwrap_or_else(|e| panic!("parse jimhillr.toml: {e}"));
        let lookup = |table: &str, key: &str| -> Option<String> {
            let mut value = theme.get(table)?;
            for part in table.split('.').skip(1) {
                value = value.get(part)?;
            }
            value.get(key)?.as_str().map(str::to_string)
        };
        let mut value = theme["light"]["color"][name]
            .as_str()
            .unwrap_or_else(|| panic!("no light color {name}"))
            .to_string();
        // A value is a hex, a primitive, or another token.
        for _ in 0..4 {
            if value.starts_with('#') {
                return value.to_lowercase();
            }
            value = lookup("primitives", &value)
                .or_else(|| {
                    theme["light"]["color"]
                        .get(&value)?
                        .as_str()
                        .map(str::to_string)
                })
                .unwrap_or_else(|| panic!("{name} names {value}, which isn't in the theme"));
        }
        panic!("{name} doesn't resolve to a hex value");
    }

    #[test]
    fn every_color_is_the_jimhillr_theme_token() {
        use colors::*;
        for t in [
            SURFACE,
            BORDER,
            BORDER_STRONG,
            TEXT,
            TEXT_MUTED,
            LINK,
            ACCENT,
            ACCENT_HOVER,
            ON_ACCENT,
            FOCUS,
            SUCCESS,
            DANGER,
            HERO,
        ] {
            assert_eq!(t.hex, theme_hex(t.name), "token {}", t.name);
        }
    }

    fn hexes(text: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for (i, _) in text.match_indices('#') {
            let hex: String = text[i + 1..]
                .chars()
                .take_while(char::is_ascii_hexdigit)
                .collect();
            if hex.len() == 6 {
                out.insert(format!("#{}", hex.to_lowercase()));
            }
        }
        out
    }

    #[test]
    fn the_template_uses_only_design_system_colors() {
        let known: BTreeSet<String> = hexes(&design_system("tokens/themes/jimhillr.toml"))
            .union(&hexes(&design_system("css/elements.css")))
            .cloned()
            .collect();
        let unknown: Vec<_> = hexes(LOGIN_PAGE).difference(&known).cloned().collect();
        assert!(
            unknown.is_empty(),
            "colors not in the design system: {unknown:?}"
        );
    }

    #[test]
    fn the_template_has_auth0s_tags_and_no_scripts_or_forge_links() {
        assert!(LOGIN_PAGE.contains("{%- auth0:head -%}"));
        assert!(LOGIN_PAGE.contains("{%- auth0:widget -%}"));
        assert!(LOGIN_PAGE.contains("lang=\"{{locale}}\""));
        assert!(
            !LOGIN_PAGE.contains("<script"),
            "the sign-in page runs no script of ours"
        );
        assert!(
            !LOGIN_PAGE.contains("github"),
            "applications never link to GitHub"
        );
        assert!(
            LOGIN_PAGE.len() < 100 * 1024,
            "Auth0 templates are at most 100 KB"
        );
        for url in LOGIN_PAGE.split("https://").skip(1) {
            assert!(
                url.starts_with("jimhillr-www.pages.dev/"),
                "only our own site: {url}"
            );
        }
    }

    fn synth() -> serde_json::Value {
        crate::stacks::auth0::synth(&[], &[], &[])
            .map(|s| s.json)
            .unwrap_or_default()
    }

    #[test]
    fn theme_matches_the_site() {
        let json = synth();
        let theme = &json["resource"]["auth0_branding_theme"]["jimhillr"];
        assert_eq!(theme["colors"][0]["primary_button"], "#c4432a");
        assert_eq!(theme["borders"][0]["buttons_style"], "pill");
        assert_eq!(theme["borders"][0]["widget_corner_radius"], 24.0);
        assert_eq!(theme["page_background"][0]["background_color"], "#16233f");
        assert_eq!(theme["lifecycle"]["prevent_destroy"], true);
    }

    #[test]
    fn custom_domain_is_ours_and_the_template_waits_for_it() {
        let json = synth();
        let domain = &json["resource"]["auth0_custom_domain"]["sign_in"];
        assert_eq!(domain["domain"], "account.jimhillr.com");
        assert_eq!(domain["type"], "auth0_managed_certs");
        let branding = &json["resource"]["auth0_branding"]["jimhillr"];
        assert_eq!(branding["colors"][0]["primary"], "#c4432a");
        assert_eq!(
            branding.get("universal_login").is_some(),
            CUSTOM_DOMAIN_VERIFIED
        );
    }

    #[test]
    fn emails_no_sign_in_page_started_use_our_domain_too() {
        let json = synth();
        let default = &json["resource"]["auth0_custom_domain_default"]["sign_in"];
        assert_eq!(default["domain"], "${auth0_custom_domain.sign_in.domain}");
    }

    #[test]
    fn the_sign_in_origin_is_an_output_for_the_dns_record() {
        let json = synth();
        assert_eq!(
            json["output"][SIGN_IN_ORIGIN_OUTPUT]["value"],
            "${try(auth0_custom_domain.sign_in.verification[0].methods[0].record, \"\")}"
        );
    }
}
