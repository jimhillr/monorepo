//! The JavaScript that starts a demonstration, drawn from the letter files
//! in `sparkhill_tracing` (`../../tracing/`).

use crate::technique::Technique;

/// JavaScript that demonstrates `expression` on the canvas the way
/// `technique` shows it (`technique.rs`), drawn from the letter files, or
/// marks the demonstration done at once when a letter has none.
pub fn demonstration_js(expression: &str, technique: Technique) -> String {
    match crate::letters::demonstration_json(expression) {
        // A JSON object is a valid JavaScript literal.
        Some(json) => format!(
            "window.eelCanvas.drawLetter(JSON.stringify({json}), '{}');",
            technique.as_str()
        ),
        None => "window._eelAnimDone = true;".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{
        DEFAULT_CAPITAL_SEQUENCES, DEFAULT_LETTER_SEQUENCES, DEFAULT_WORD_SEQUENCES,
    };
    use sparkhill_tracing::patterns::patterns_json;

    #[test]
    fn every_practice_expression_has_patterns() {
        for expr in DEFAULT_LETTER_SEQUENCES
            .iter()
            .chain(DEFAULT_WORD_SEQUENCES)
            .chain(DEFAULT_CAPITAL_SEQUENCES)
            .flat_map(|s| s.iter())
        {
            assert!(patterns_json(expr).is_some(), "no pattern for {expr}");
        }
    }

    #[test]
    fn unknown_characters_fall_back() {
        assert_eq!(
            demonstration_js("?", Technique::Tracing),
            "window._eelAnimDone = true;"
        );
        assert!(
            demonstration_js("a", Technique::Tracing).starts_with("window.eelCanvas.drawLetter(")
        );
    }

    #[test]
    fn the_demonstration_uses_the_technique() {
        for t in Technique::ALL {
            assert!(
                demonstration_js("a", t).ends_with(&format!(", '{}');", t.as_str())),
                "{t:?}"
            );
        }
    }

    #[test]
    fn no_runtime_fetch() {
        for t in Technique::ALL {
            assert!(!demonstration_js("a", t).contains("fetch"));
        }
    }
}
