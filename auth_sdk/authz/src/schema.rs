//! The role schema: SpiceDB's schema language, limited to definitions,
//! relations (with one or more subject types) and permissions built from
//! relations and other permissions with `+`.

use std::collections::BTreeMap;
use std::str::FromStr;

use crate::Error;
use crate::lexer::{self, Token, TokenKind};
use crate::object::{is_name, is_type_name};

/// A parsed and checked schema: every type a relation names is defined,
/// every name a permission uses is in its definition, and no permission
/// depends on itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schema {
    definitions: BTreeMap<String, Definition>,
}

/// One `definition`: its relations and permissions, which share one set of
/// names.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Definition {
    pub(crate) members: BTreeMap<String, Member>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Member {
    /// A relation and the subject types it takes.
    Relation(Vec<String>),
    /// A permission: the union of these relations and permissions.
    Permission(Vec<String>),
}

impl Schema {
    /// Parses and checks schema text.
    ///
    /// # Errors
    ///
    /// [`Error::Syntax`], [`Error::Unsupported`] (with the line) or
    /// [`Error::Invalid`].
    pub fn parse(text: &str) -> Result<Self, Error> {
        let definitions = Parser {
            tokens: lexer::tokens(text)?,
            at: 0,
        }
        .definitions()?;
        let schema = Self { definitions };
        schema.check_types()?;
        schema.check_permissions()?;
        Ok(schema)
    }

    /// The types with a relation named `relation` that takes `subject_type`
    /// directly, in name order. A grant file names only its relation, so
    /// this finds the resource type it is on.
    #[must_use]
    pub fn types_with_relation(&self, relation: &str, subject_type: &str) -> Vec<&str> {
        self.definitions
            .iter()
            .filter(|(_, definition)| {
                matches!(
                    definition.members.get(relation),
                    Some(Member::Relation(types)) if types.iter().any(|t| t == subject_type)
                )
            })
            .map(|(kind, _)| kind.as_str())
            .collect()
    }

    /// Every defined type, in name order.
    #[cfg(feature = "levels")]
    pub(crate) fn kinds(&self) -> impl Iterator<Item = &str> {
        self.definitions.keys().map(String::as_str)
    }

    /// The definition named `kind`, if any.
    pub(crate) fn definition(&self, kind: &str) -> Option<&Definition> {
        self.definitions.get(kind)
    }

    fn check_types(&self) -> Result<(), Error> {
        for (kind, definition) in &self.definitions {
            for (name, member) in &definition.members {
                let Member::Relation(types) = member else {
                    continue;
                };
                if let Some(missing) = types.iter().find(|t| !self.definitions.contains_key(*t)) {
                    return Err(invalid(&format!(
                        "`{kind}#{name}` takes `{missing}`, which isn't defined"
                    )));
                }
            }
        }
        Ok(())
    }

    fn check_permissions(&self) -> Result<(), Error> {
        for (kind, definition) in &self.definitions {
            for (name, member) in &definition.members {
                let Member::Permission(union) = member else {
                    continue;
                };
                if let Some(missing) = union.iter().find(|n| !definition.members.contains_key(*n)) {
                    return Err(invalid(&format!(
                        "`{kind}#{name}` uses `{missing}`, which `{kind}` doesn't define"
                    )));
                }
                definition.check_no_cycle(kind, name, &mut Vec::new())?;
            }
        }
        Ok(())
    }
}

impl FromStr for Schema {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        Self::parse(text)
    }
}

impl Definition {
    /// Walks `name`'s permission tree; `path` holds the permissions above it.
    fn check_no_cycle(&self, kind: &str, name: &str, path: &mut Vec<String>) -> Result<(), Error> {
        if path.iter().any(|p| p == name) {
            return Err(invalid(&format!(
                "`{kind}#{name}` depends on itself ({} -> {name})",
                path.join(" -> ")
            )));
        }
        if let Some(Member::Permission(union)) = self.members.get(name) {
            path.push(name.to_owned());
            for next in union {
                self.check_no_cycle(kind, next, path)?;
            }
            path.pop();
        }
        Ok(())
    }
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

impl Parser {
    fn definitions(&mut self) -> Result<BTreeMap<String, Definition>, Error> {
        let mut definitions = BTreeMap::new();
        while self.at < self.tokens.len() {
            let line = self.line();
            match self.word("`definition`")?.as_str() {
                "definition" => {}
                other @ ("caveat" | "use" | "partial") => {
                    return Err(unsupported(line, &format!("`{other}`")));
                }
                other => {
                    return Err(lexer::syntax(
                        line,
                        &format!("expected `definition`, found `{other}`"),
                    ));
                }
            }
            let name = self.type_name()?;
            let definition = self.body()?;
            if definitions.insert(name.clone(), definition).is_some() {
                return Err(invalid(&format!("`{name}` is defined twice")));
            }
        }
        Ok(definitions)
    }

    fn body(&mut self) -> Result<Definition, Error> {
        self.punct('{')?;
        let mut definition = Definition::default();
        while !self.next_is('}') {
            let line = self.line();
            let (name, member) = match self.word("`relation`, `permission` or `}`")?.as_str() {
                "relation" => (self.name()?, Member::Relation(self.subject_types()?)),
                "permission" => (self.name()?, Member::Permission(self.union()?)),
                other => {
                    return Err(lexer::syntax(
                        line,
                        &format!("expected `relation`, `permission` or `}}`, found `{other}`"),
                    ));
                }
            };
            if definition.members.insert(name.clone(), member).is_some() {
                return Err(invalid(&format!(
                    "`{name}` is declared twice in one definition"
                )));
            }
        }
        self.punct('}')?;
        Ok(definition)
    }

    /// `: type | type ...`
    fn subject_types(&mut self) -> Result<Vec<String>, Error> {
        self.punct(':')?;
        let mut types = vec![self.type_name()?];
        while self.next_is('|') {
            self.at += 1;
            types.push(self.type_name()?);
        }
        self.refuse_keyword("with", "a caveat (`with`)")?;
        Ok(types)
    }

    /// `= name + name ...`
    fn union(&mut self) -> Result<Vec<String>, Error> {
        self.punct('=')?;
        let mut union = vec![self.name()?];
        while self.next_is('+') {
            self.at += 1;
            union.push(self.name()?);
        }
        Ok(union)
    }

    fn refuse_keyword(&self, keyword: &str, what: &str) -> Result<(), Error> {
        match self.tokens.get(self.at) {
            Some(Token {
                line,
                kind: TokenKind::Word(word),
            }) if word == keyword => Err(unsupported(*line, what)),
            _ => Ok(()),
        }
    }

    fn name(&mut self) -> Result<String, Error> {
        let line = self.line();
        let word = self.word("a name")?;
        if word == "nil" {
            return Err(unsupported(line, "`nil`"));
        }
        if is_name(&word) {
            Ok(word)
        } else {
            Err(lexer::syntax(line, &format!("`{word}` isn't a valid name")))
        }
    }

    fn type_name(&mut self) -> Result<String, Error> {
        let line = self.line();
        let word = self.word("a type name")?;
        if is_type_name(&word) {
            Ok(word)
        } else {
            Err(lexer::syntax(
                line,
                &format!("`{word}` isn't a valid type name"),
            ))
        }
    }

    fn word(&mut self, expected: &str) -> Result<String, Error> {
        match self.tokens.get(self.at) {
            Some(Token {
                kind: TokenKind::Word(word),
                ..
            }) => {
                self.at += 1;
                Ok(word.clone())
            }
            _ => Err(self.expected(expected)),
        }
    }

    fn punct(&mut self, c: char) -> Result<(), Error> {
        if self.next_is(c) {
            self.at += 1;
            Ok(())
        } else {
            Err(self.expected(&format!("`{c}`")))
        }
    }

    fn next_is(&self, c: char) -> bool {
        matches!(self.tokens.get(self.at), Some(Token { kind: TokenKind::Punct(p), .. }) if *p == c)
    }

    fn line(&self) -> usize {
        self.tokens
            .get(self.at)
            .or_else(|| self.tokens.last())
            .map_or(1, |t| t.line)
    }

    fn expected(&self, what: &str) -> Error {
        let found = match self.tokens.get(self.at) {
            Some(Token {
                kind: TokenKind::Word(w),
                ..
            }) => format!("`{w}`"),
            Some(Token {
                kind: TokenKind::Punct(p),
                ..
            }) => format!("`{p}`"),
            None => "the end of the schema".to_owned(),
        };
        lexer::syntax(self.line(), &format!("expected {what}, found {found}"))
    }
}

fn invalid(message: &str) -> Error {
    Error::Invalid {
        message: message.to_owned(),
    }
}

fn unsupported(line: usize, what: &str) -> Error {
    Error::Unsupported {
        line,
        what: what.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COOKBOOK: &str = "
        definition user {}

        definition cookbook {
          relation manager: user
          relation editor: user

          permission manage = manager
          permission edit = editor + manager
          permission view = edit
        }";

    #[test]
    fn the_decision_example_parses() {
        let schema = Schema::parse(COOKBOOK).unwrap();
        let cookbook = schema.definition("cookbook").unwrap();
        assert_eq!(
            cookbook.members.get("edit"),
            Some(&Member::Permission(vec!["editor".into(), "manager".into()]))
        );
        assert_eq!(
            cookbook.members.get("manager"),
            Some(&Member::Relation(vec!["user".into()]))
        );
    }

    #[test]
    fn a_relation_may_take_several_types() {
        let text =
            "definition user {} definition bot {} definition doc { relation reader: user | bot }";
        let schema = Schema::parse(text).unwrap();
        assert_eq!(
            schema.definition("doc").unwrap().members.get("reader"),
            Some(&Member::Relation(vec!["user".into(), "bot".into()]))
        );
    }

    fn invalid_message(text: &str) -> String {
        match Schema::parse(text) {
            Err(Error::Invalid { message }) => message,
            other => panic!("{text}: {other:?}"),
        }
    }

    #[test]
    fn meaningless_schemas_are_refused() {
        assert!(invalid_message("definition doc { relation reader: user }").contains("`user`"));
        assert!(
            invalid_message("definition doc { permission view = reader }").contains("`reader`")
        );
        assert!(invalid_message("definition user {} definition user {}").contains("twice"));
        assert!(
            invalid_message(
                "definition user {} definition doc { relation view: user permission view = view }"
            )
            .contains("twice")
        );
        assert!(
            invalid_message("definition doc { permission one = two permission two = one }")
                .contains("itself")
        );
    }

    #[test]
    fn syntax_errors_name_the_line() {
        let text = "definition user {}\n\ndefinition doc {\n  relation reader user\n}";
        assert_eq!(
            Schema::parse(text),
            Err(Error::Syntax {
                line: 4,
                message: "expected `:`, found `user`".into()
            })
        );
        assert!(matches!(
            Schema::parse("definition doc {"),
            Err(Error::Syntax { .. })
        ));
        assert!(matches!(
            Schema::parse("relation a: b"),
            Err(Error::Syntax { .. })
        ));
        assert!(matches!(
            Schema::parse("definition Doc {}"),
            Err(Error::Syntax { .. })
        ));
    }

    #[test]
    fn keywords_outside_the_subset_are_unsupported() {
        for text in [
            "caveat ip(x int) {}",
            "definition user {} definition doc { relation reader: user with ip }",
            "definition doc { permission view = nil }",
        ] {
            assert!(
                matches!(Schema::parse(text), Err(Error::Unsupported { .. })),
                "{text}"
            );
        }
    }
}
