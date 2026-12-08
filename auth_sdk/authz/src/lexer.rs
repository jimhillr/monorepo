//! Splits schema text into words and punctuation, skipping comments, and
//! refuses SpiceDB syntax outside the subset as early as it is seen.

use crate::Error;

/// One piece of schema text and the line it is on (from 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) line: usize,
    pub(crate) kind: TokenKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TokenKind {
    /// A keyword or name: `a-z`, `0-9`, `_` and `/`.
    Word(String),
    /// One of `{ } : | = +`.
    Punct(char),
}

/// SpiceDB syntax we don't support, and what to call it in the error.
const UNSUPPORTED: [(&str, &str); 7] = [
    ("->", "an arrow (`->`)"),
    ("&", "an intersection (`&`)"),
    ("-", "an exclusion (`-`)"),
    ("*", "a wildcard (`*`)"),
    ("#", "a subject relation (`#`)"),
    ("(", "parentheses"),
    (".", "an arrow function (`.any`, `.all`)"),
];

/// The schema's tokens, in order.
pub(crate) fn tokens(text: &str) -> Result<Vec<Token>, Error> {
    let mut out = Vec::new();
    let mut rest = text;
    let mut line = 1;
    while let Some(c) = rest.chars().next() {
        if c == '\n' {
            line += 1;
            rest = &rest[1..];
        } else if c.is_whitespace() {
            rest = &rest[c.len_utf8()..];
        } else if let Some(after) = rest.strip_prefix("//") {
            rest = after.find('\n').map_or("", |end| &after[end..]);
        } else if let Some(after) = rest.strip_prefix("/*") {
            let end = after
                .find("*/")
                .ok_or_else(|| syntax(line, "unclosed `/*` comment"))?;
            line += after[..end].matches('\n').count();
            rest = &after[end + 2..];
        } else if "{}:|=+".contains(c) {
            out.push(Token {
                line,
                kind: TokenKind::Punct(c),
            });
            rest = &rest[1..];
        } else if is_word_char(c) {
            let end = rest.find(|c| !is_word_char(c)).unwrap_or(rest.len());
            out.push(Token {
                line,
                kind: TokenKind::Word(rest[..end].to_owned()),
            });
            rest = &rest[end..];
        } else {
            return Err(unexpected(line, rest));
        }
    }
    Ok(out)
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '/'
}

fn unexpected(line: usize, rest: &str) -> Error {
    if let Some((_, what)) = UNSUPPORTED
        .iter()
        .find(|(start, _)| rest.starts_with(start))
    {
        Error::Unsupported {
            line,
            what: (*what).to_owned(),
        }
    } else {
        let c = rest.chars().next().unwrap_or(' ');
        syntax(line, &format!("unexpected character `{c}`"))
    }
}

pub(crate) fn syntax(line: usize, message: &str) -> Error {
    Error::Syntax {
        line,
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<TokenKind> {
        tokens(text).unwrap().into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn comments_are_skipped_and_lines_counted() {
        let text = "// one\n/* two\nthree */ definition user {}";
        let tokens = tokens(text).unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Word("definition".into()));
        assert_eq!(tokens[0].line, 3);
        assert_eq!(tokens.len(), 4);
    }

    #[test]
    fn punctuation_splits_words() {
        assert_eq!(
            words("relation a: b|c"),
            vec![
                TokenKind::Word("relation".into()),
                TokenKind::Word("a".into()),
                TokenKind::Punct(':'),
                TokenKind::Word("b".into()),
                TokenKind::Punct('|'),
                TokenKind::Word("c".into()),
            ]
        );
    }

    #[test]
    fn syntax_outside_the_subset_is_named() {
        for (text, what) in [
            ("permission p = parent->view", "arrow"),
            ("permission p = a & b", "intersection"),
            ("permission p = a - b", "exclusion"),
            ("relation viewer: user:*", "wildcard"),
            ("relation member: group#member", "subject relation"),
            ("permission p = (a + b)", "parentheses"),
        ] {
            match tokens(text) {
                Err(Error::Unsupported { what: got, .. }) => assert!(got.contains(what), "{text}"),
                other => panic!("{text}: {other:?}"),
            }
        }
    }

    #[test]
    fn an_unclosed_comment_is_a_syntax_error() {
        assert!(matches!(tokens("/* open"), Err(Error::Syntax { .. })));
    }
}
