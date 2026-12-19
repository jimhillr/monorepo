//! The look mode: whether Blue Eel's pages keep their own colors and shapes
//! (`classic`, the default) or use the jimhillr design system
//! (`design_system/`) with Blue Eel's own theme (`design/theme.toml`, teal
//! on top of airy). Moving the whole app onto the design system is a big
//! change, so it stays behind this mode until Blue Eel's domain expert
//! approves it (Jim, 2026-12-08: "That's a big change so we want it
//! approved by our experts first").
//!
//! Like the other modes (`modes.rs`, decision 0018), the choice is kept in
//! this browser's `localStorage` under the learner's name, and nothing is
//! sent anywhere (SPRK-006). Choosing `design-system` puts
//! `data-theme="blueeel"` and `data-blueeel-look` on `<html>` and links the
//! design system's stylesheets, which the browser fetches only then; the
//! last of them, `public/assets/look.css`, restyles the app's pages with
//! `--ds-` tokens.
//!
//! The look follows the device's dark mode and contrast setting, like the
//! rest of the design system: the tracing canvas (`canvas_js.rs`) reads its
//! paper, guide line and ink colors from the same `--ds-` tokens, and
//! paints again when the look is switched or the scheme changes. The
//! classic look keeps the canvas's own light colors.

use dioxus::prelude::{Asset, asset, manganis};

use crate::progress::js_string;

/// The look mode's declaration, shown with the other experts' modes. It
/// lives with the others in `sparkhill_tracing::modes`, so the management
/// app's setup links can set it.
pub use sparkhill_tracing::modes::LOOK;

/// The design system's theme name for Blue Eel (`design/theme.toml`).
pub const THEME: &str = "blueeel";

/// Blue Eel's theme, generated from `design/theme.toml`, bundled by `dx`
/// under a hashed name. Like the design system's tokens and base sheets
/// (`design_system_dioxus::sheet_urls`), it is linked as a file, so the
/// Content Security Policy allows no inline `<style>` element
/// (`style-src 'self'`, SPK-T15). The browser fetches them only when the
/// look is on.
const THEME_SHEET: Asset = asset!("/design/theme.css");
/// The theme's text, which the tests read.
#[cfg(test)]
const THEME_CSS: &str = include_str!("../design/theme.css");
/// Blue Eel's pages on the tokens, served from `public/assets/` as
/// `/assets/look.css` and fetched only when the look is on.
pub const LOOK_CSS: &str = "/assets/look.css";

/// Whether `choice` (as saved for [`LOOK`]) turns the design system on.
pub fn design_system_on(choice: &str) -> bool {
    crate::modes::chosen(&LOOK, choice) == "design-system"
}

/// The stylesheets the look links, in order: tokens, base, Blue Eel's
/// theme, then `look.css`.
fn sheets() -> Vec<String> {
    let mut out = design_system_dioxus::sheet_urls().to_vec();
    out.push(THEME_SHEET.to_string());
    out.push(LOOK_CSS.to_string());
    out
}

/// JavaScript that turns the design system look on (linking its
/// stylesheets once, in order: tokens, base, Blue Eel's theme, then
/// `look.css`) or off (removing them and the attributes), so the page
/// changes without a reload.
pub fn apply_js(on: bool) -> String {
    let sheets = if on {
        sheets()
            .iter()
            .map(|href| js_string(href))
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        String::new()
    };
    format!(
        r"const root = document.documentElement;
const added = document.querySelectorAll('[data-blueeel-look]');
if ({on}) {{
  if (added.length === 0) {{
    for (const href of [{sheets}]) {{
      const link = document.createElement('link');
      link.rel = 'stylesheet';
      link.href = href;
      link.setAttribute('data-blueeel-look', '');
      document.head.appendChild(link);
    }}
  }}
  root.setAttribute('data-theme', {theme});
  root.setAttribute('data-blueeel-look', 'design-system');
}} else {{
  for (const el of added) if (el !== root) el.remove();
  root.removeAttribute('data-theme');
  root.removeAttribute('data-blueeel-look');
}}
if (window.eelCanvas && window.eelCanvas.restyle) window.eelCanvas.restyle();",
        theme = js_string(THEME),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modes::{key_for, save_choice_js};

    #[test]
    fn the_look_is_classic_unless_chosen() {
        assert_eq!(LOOK.default, "classic");
        assert!(!design_system_on(""));
        assert!(!design_system_on("classic"));
        assert!(!design_system_on("<script>"));
        assert!(design_system_on(" Design-System "));
        assert!(
            save_choice_js(&LOOK, "Ada", "design-system")
                .contains(r#"localStorage.setItem("blueeel.mode.look.Ada", "design-system")"#)
        );
        assert!(save_choice_js(&LOOK, "Ada", "classic").contains("removeItem"));
        assert_ne!(
            key_for(&LOOK, "Ada"),
            key_for(&crate::modes::LETTERS_FONT, "Ada")
        );
    }

    #[test]
    fn turning_it_on_adds_the_styles_and_names_the_theme() {
        let on = apply_js(true);
        assert!(on.contains("if (true)"));
        // Linked files in order, never a <style> element (SPK-T15).
        let sheets = sheets();
        assert_eq!(sheets.len(), 4);
        assert_eq!(sheets[3], LOOK_CSS);
        let quoted: Vec<String> = sheets.iter().map(|s| js_string(s)).collect();
        assert!(on.contains(&format!("[{}]", quoted.join(", "))));
        assert!(!on.contains("createElement('style')"));
        assert!(on.contains(r#"'data-theme', "blueeel""#));
        let off = apply_js(false);
        assert!(off.contains("if (false)"));
        // Turning it off links none of the sheets.
        assert!(!off.contains(LOOK_CSS));
        // Nothing fetched from anywhere else, and nothing sent (SPRK-006).
        for js in [on, off] {
            assert!(!js.contains("fetch(") && !js.contains("XMLHttpRequest"));
        }
    }

    #[test]
    fn the_look_follows_the_devices_scheme_and_repaints_the_canvas() {
        for on in [true, false] {
            let js = apply_js(on);
            assert!(!js.contains("'data-scheme', 'light'"));
            assert!(js.contains("window.eelCanvas.restyle()"));
        }
    }

    /// The canvas's parts and the `--ds-color-` token each takes in the
    /// design system look, as `canvas_js.rs` names them; every one but the
    /// paper and the dots' edge is a stroke on the paper.
    const CANVAS_TOKENS: [(&str, &str); 9] = [
        ("paper", "surface"),
        ("lines", "text"),
        ("user", "accent"),
        ("eel", "info"),
        ("off", "warning"),
        ("wrong", "data-4"),
        ("start", "success"),
        ("end", "danger"),
        ("dotEdge", "surface"),
    ];

    /// The `--ds-color-` values the block for `selector` in theme.css sets.
    fn block(selector: &str) -> Vec<(String, String)> {
        let start = THEME_CSS
            .find(&format!("{selector} {{\n"))
            .unwrap_or_else(|| panic!("no {selector} in theme.css"));
        let body = &THEME_CSS[start..];
        let body = &body[..body.find('}').unwrap_or(body.len())];
        body.lines()
            .filter_map(|line| line.trim().strip_prefix("--ds-color-"))
            .filter_map(|line| line.split_once(": "))
            .map(|(name, value)| (name.to_string(), value.trim_end_matches(';').to_string()))
            .collect()
    }

    /// WCAG relative luminance of a `#rrggbb` color.
    fn luminance(hex: &str) -> f64 {
        let channel = |i: usize| {
            let v = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
            if v <= 0.039_28 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
    }

    fn contrast(a: &str, b: &str) -> f64 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn the_canvas_takes_its_colors_from_the_tokens() {
        let canvas = crate::canvas_js::CANVAS_JS;
        for (part, token) in CANVAS_TOKENS {
            assert!(
                canvas.contains(&format!("{part}: '{token}'")),
                "canvas_js.rs should draw {part} in --ds-color-{token}"
            );
        }
        assert!(canvas.contains("getPropertyValue('--ds-color-' + token)"));
        // The classic look keeps the live app's paper.
        assert!(canvas.contains("paper: '#F9F7F0'"));
    }

    #[test]
    fn the_canvas_strokes_stand_out_on_the_paper_in_every_scheme() {
        let theme = "[data-theme=\"blueeel\"]";
        let light = block(theme);
        let dark = [
            light.clone(),
            block(&format!("{theme}[data-scheme=\"dark\"]")),
        ]
        .concat();
        let schemes = [
            ("light", light.clone()),
            (
                "light, accessible",
                [light, block(&format!("{theme}[data-a11y=\"on\"]"))].concat(),
            ),
            ("dark", dark.clone()),
            (
                "dark, accessible",
                [
                    dark,
                    block(&format!("{theme}[data-scheme=\"dark\"][data-a11y=\"on\"]")),
                ]
                .concat(),
            ),
        ];
        for (scheme, values) in schemes {
            // The last value set wins, as in the cascade.
            let value = |token: &str| {
                values
                    .iter()
                    .rev()
                    .find(|(name, _)| name == token)
                    .map(|(_, value)| value.clone())
                    .unwrap_or_else(|| panic!("{scheme} has no --ds-color-{token}"))
            };
            let paper = value("surface");
            for (part, token) in CANVAS_TOKENS {
                if token == "surface" {
                    continue;
                }
                let ratio = contrast(&value(token), &paper);
                assert!(
                    ratio >= 3.0,
                    "{part} ({token}) is {ratio:.2}:1 on the {scheme} paper"
                );
            }
        }
    }

    #[test]
    fn the_theme_is_the_one_design_toml_names() {
        let toml = include_str!("../design/theme.toml");
        assert!(toml.contains(&format!("name = \"{THEME}\"")));
        assert!(THEME_CSS.contains(&format!("[data-theme=\"{THEME}\"]")));
    }

    #[test]
    fn look_css_waits_for_the_look() {
        // Every selector line (one per line, ending in "," or "{") is under
        // :root[data-blueeel-look], so the classic look never changes.
        let css = include_str!("../public/assets/look.css");
        let selectors = css
            .lines()
            .map(str::trim)
            .filter(|line| (line.ends_with('{') || line.ends_with(',')) && !line.starts_with('@'));
        let mut count = 0;
        for selector in selectors {
            assert!(
                selector.starts_with(":root[data-blueeel-look] "),
                "{selector} would change the classic look"
            );
            count += 1;
        }
        assert!(count > 20);
    }
}
