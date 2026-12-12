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
//! For now the look is light only: the tracing canvas draws dark ink on
//! light paper (`canvas_js.rs`), so dark pages wait until its colors come
//! from tokens too (`../issues/blue-eel-design-system-dark-pages.md`).

use crate::modes::ModeDeclaration;
use crate::progress::js_string;

/// The look mode's declaration, shown with the other experts' modes.
pub const LOOK: ModeDeclaration = ModeDeclaration {
    key: "look",
    name: "Look",
    description: "How Blue Eel's pages look; a new choice shows at once.",
    choices: &[
        ("classic", "Blue Eel's own colors and shapes, as today"),
        (
            "design-system",
            "The jimhillr design system in Blue Eel's teal: its type, spacing, buttons and accessible mode, for experts to try before it becomes the default",
        ),
    ],
    default: "classic",
};

/// The design system's theme name for Blue Eel (`design/theme.toml`).
pub const THEME: &str = "blueeel";

/// The design system's tokens, with every theme, and its reset and element
/// defaults (generated, in `design_system/dist/`). They are compiled in
/// (about 13 KB once compressed) until the look becomes the default and
/// moves to linked files (`issues/blue-eel-design-system-default.md`).
/// Added as `<style>` elements, which the Content Security Policy allows
/// (`style-src 'unsafe-inline'`).
const DESIGN_SYSTEM_CSS: [&str; 2] = [
    include_str!("../../../design_system/dist/tokens.css"),
    include_str!("../../../design_system/dist/base.css"),
];
/// Blue Eel's theme, generated from `design/theme.toml`.
const THEME_CSS: &str = include_str!("../design/theme.css");
/// Blue Eel's pages on the tokens, served from `public/assets/` as
/// `/assets/look.css` and fetched only when the look is on.
pub const LOOK_CSS: &str = "/assets/look.css";

/// Whether `choice` (as saved for [`LOOK`]) turns the design system on.
pub fn design_system_on(choice: &str) -> bool {
    crate::modes::chosen(&LOOK, choice) == "design-system"
}

/// JavaScript that turns the design system look on (adding its styles
/// once, in order: tokens, base, Blue Eel's theme, then `look.css`) or off
/// (removing them and the attributes), so the page changes without a
/// reload.
pub fn apply_js(on: bool) -> String {
    let styles = if on {
        DESIGN_SYSTEM_CSS
            .iter()
            .chain(std::iter::once(&THEME_CSS))
            .map(|css| js_string(css))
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
    for (const css of [{styles}]) {{
      const style = document.createElement('style');
      style.textContent = css;
      style.setAttribute('data-blueeel-look', '');
      document.head.appendChild(style);
    }}
    const link = document.createElement('link');
    link.rel = 'stylesheet';
    link.href = {look};
    link.setAttribute('data-blueeel-look', '');
    document.head.appendChild(link);
  }}
  root.setAttribute('data-theme', {theme});
  root.setAttribute('data-scheme', 'light');
  root.setAttribute('data-blueeel-look', 'design-system');
}} else {{
  for (const el of added) if (el !== root) el.remove();
  root.removeAttribute('data-theme');
  root.removeAttribute('data-scheme');
  root.removeAttribute('data-blueeel-look');
}}",
        look = js_string(LOOK_CSS),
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
        assert!(on.contains("--ds-color-accent"));
        assert!(on.contains(r#"[data-theme=\"blueeel\"]"#));
        assert!(on.contains(r#"link.href = "/assets/look.css""#));
        assert!(on.contains(r#"'data-theme', "blueeel""#));
        let off = apply_js(false);
        assert!(off.contains("if (false)"));
        // Turning it off carries none of the styles.
        assert!(!off.contains("--ds-color-accent"));
        // Nothing fetched from anywhere else, and nothing sent (SPRK-006).
        for js in [on, off] {
            assert!(!js.contains("fetch(") && !js.contains("XMLHttpRequest"));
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
