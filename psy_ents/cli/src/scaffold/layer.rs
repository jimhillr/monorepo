//! The named layers of a scaffold (`psy_ents` decision 0002 point 1), in the
//! order they stack, bottom first.

use std::cmp::Ordering;
use std::fmt;

use anyhow::{Result, bail};

use super::book::slug;

/// One layer of a spread. The drawing kit tags what belongs where with a
/// `data-layer` attribute; anything untagged is `scene`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Layer {
    /// The background plate: sky, land, trees, the rock wall.
    Scene,
    /// One character, by slug (`twig`, `miss-willow`, `kate`).
    Figure(String),
    /// Scenery in front of the characters (a backpack they ride in, a
    /// branch across them), so the stack keeps what hides what.
    Front,
    /// The science diagram inset (a zoom, a lens, a gauge).
    Diagram,
    /// Where the verse goes: the model keeps it low in detail.
    Calm,
    /// The arrows that teach (gravity's pull), outside any inset. The model
    /// rubs arrows out, so they go back on top as vector.
    Arrows,
    /// What shows a power at work (the purple mirror, the star stream).
    Powers,
    /// The hidden things (otters, ladybug, snail and the rest).
    Eggs,
    /// The verse and the science word, always vector.
    Words,
}

impl Layer {
    /// Read a `data-layer` value: `scene`, `figure:<name>`, `front`,
    /// `diagram`, `calm`, `arrows`, `powers`, `eggs` or `words`.
    ///
    /// # Errors
    ///
    /// On any other value, or a figure with no name.
    pub fn parse(value: &str) -> Result<Self> {
        let value = value.trim();
        if let Some(name) = value.strip_prefix("figure:") {
            let name = slug(name);
            if name.is_empty() {
                bail!("data-layer {value:?} names no figure");
            }
            return Ok(Self::Figure(name));
        }
        Ok(match value {
            "scene" => Self::Scene,
            "front" => Self::Front,
            "diagram" => Self::Diagram,
            "calm" => Self::Calm,
            "arrows" => Self::Arrows,
            "powers" => Self::Powers,
            "eggs" => Self::Eggs,
            "words" => Self::Words,
            _ => bail!(
                "unknown data-layer {value:?}: use scene, figure:<name>, front, diagram, calm, powers, eggs or words"
            ),
        })
    }

    /// Which of two layers stacks lower. Two characters are equal here: a
    /// stable sort keeps them in the order the kit drew them, so the one in
    /// front stays in front.
    #[must_use]
    pub fn stack_order(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Figure(_), Self::Figure(_)) => Ordering::Equal,
            _ => self.cmp(other),
        }
    }

    /// The layer's name in files and ids: `scene`, `figure-miss-willow`.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::Figure(who) => format!("figure-{who}"),
            other => other.to_string(),
        }
    }

    /// Whether the model paints this layer. Arrows, powers, eggs and words are put
    /// back on top as vector afterwards (decision 0002 point 1), so the
    /// picture sent to the model leaves them out.
    #[must_use]
    pub const fn painted(&self) -> bool {
        matches!(
            self,
            Self::Scene | Self::Figure(_) | Self::Front | Self::Diagram | Self::Calm
        )
    }
}

impl fmt::Display for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scene => f.write_str("scene"),
            Self::Figure(who) => write!(f, "figure:{who}"),
            Self::Front => f.write_str("front"),
            Self::Diagram => f.write_str("diagram"),
            Self::Calm => f.write_str("calm"),
            Self::Arrows => f.write_str("arrows"),
            Self::Powers => f.write_str("powers"),
            Self::Eggs => f.write_str("eggs"),
            Self::Words => f.write_str("words"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_names() -> Result<()> {
        assert_eq!(Layer::parse("scene")?, Layer::Scene);
        let willow = Layer::parse("figure:Miss Willow")?;
        assert_eq!(willow, Layer::Figure("miss-willow".into()));
        assert_eq!(willow.name(), "figure-miss-willow");
        assert_eq!(willow.to_string(), "figure:miss-willow");
        assert!(Layer::parse("figure:").is_err());
        assert!(Layer::parse("sky").is_err());
        Ok(())
    }

    #[test]
    fn stacks_bottom_first_and_paints_only_the_picture() {
        let mut stack = [
            Layer::Words,
            Layer::Eggs,
            Layer::Figure("pip".into()),
            Layer::Calm,
            Layer::Scene,
            Layer::Front,
        ];
        stack.sort();
        assert_eq!(stack[0], Layer::Scene);
        assert_eq!(stack[1], Layer::Figure("pip".into()));
        assert_eq!(stack[2], Layer::Front);
        assert_eq!(stack.last(), Some(&Layer::Words));
        assert!(
            Layer::Calm.painted()
                && !Layer::Eggs.painted()
                && !Layer::Arrows.painted()
                && !Layer::Words.painted()
        );
    }
}
