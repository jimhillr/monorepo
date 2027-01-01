//! The font the game draws its text in.
//!
//! Bevy's own default font is Fira Mono with only the ASCII characters, so
//! the `©` of the copyright line would come out as an empty box. This is the
//! same font with that one sign added, put in the default font's place, so
//! every text that names no font gets it.

use bevy::prelude::*;

/// Fira Mono Medium: ASCII and `©`. Its license is beside it.
const FIRA_MONO: &[u8] = include_bytes!("../assets/fonts/FiraMono-Medium-subset.ttf");

/// Replaces Bevy's default font. Add it after `DefaultPlugins`, which puts
/// Bevy's own in first.
pub struct FontPlugin;

impl Plugin for FontPlugin {
    fn build(&self, app: &mut App) {
        // A font that can't be read leaves Bevy's in place: the game still
        // plays, and a test reads this one.
        match Font::try_from_bytes(FIRA_MONO.to_vec()) {
            Ok(font) => {
                app.world_mut()
                    .resource_mut::<Assets<Font>>()
                    .insert(&Handle::default(), font);
            }
            Err(err) => error!("couldn't read the game's font: {err}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ab_glyph::Font as _;

    #[test]
    fn the_default_font_draws_every_character_of_the_copyright_line() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .add_plugins(FontPlugin);
        let fonts = app.world().resource::<Assets<Font>>();
        let font = fonts
            .get(&TextStyle::default().font)
            .expect("the default font should be replaced");

        let missing = font.font.glyph_id('\u{1F980}');
        let ascii = (' '..='~').collect::<String>();
        for c in design_system_copyright::notice(2027)
            .chars()
            .chain(ascii.chars())
        {
            assert_ne!(font.font.glyph_id(c), missing, "no glyph for {c:?}");
        }
    }
}
