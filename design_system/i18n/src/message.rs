//! What the generated constants are made of, and the macros that check them.

use std::borrow::Cow;

use crate::{Value, i18n};

/// One `en-US` Fluent file, compiled in for the messages that need Fluent.
/// Only generated code makes one.
#[derive(Debug)]
pub struct Catalog {
    ftl: &'static str,
    /// [`i18n::en_us_text`], reached only through a catalog, so an app with
    /// none doesn't download Fluent.
    text: fn(&'static Catalog, &str, &[(&'static str, Value)]) -> String,
}

impl Catalog {
    /// A file's text.
    #[must_use]
    pub const fn new(ftl: &'static str) -> Self {
        Catalog {
            ftl,
            text: i18n::en_us_text,
        }
    }

    pub(crate) fn ftl(&self) -> &'static str {
        self.ftl
    }
}

/// A piece of a message that needs no Fluent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Words.
    Text(&'static str),
    /// An argument's value.
    Arg(&'static str),
}

/// Where a message's `en-US` text is.
#[derive(Clone, Copy, Debug)]
enum Source {
    Words(&'static [Part]),
    Fluent(&'static Catalog),
}

/// A message an app can show: its id, the arguments it needs and its `en-US`
/// text. Only generated code makes one; pass it to `tr!`.
#[derive(Clone, Copy, Debug)]
pub struct Message {
    id: &'static str,
    args: &'static [&'static str],
    en_us: Source,
}

/// Ids are unique among everything an app shows, so two messages with one id
/// are the same message.
impl PartialEq for Message {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Message {}

impl Message {
    /// A message of plain words and arguments.
    #[must_use]
    pub const fn words(
        id: &'static str,
        args: &'static [&'static str],
        parts: &'static [Part],
    ) -> Self {
        let en_us = Source::Words(parts);
        Message { id, args, en_us }
    }

    /// A message of `catalog` that needs Fluent, such as one with a plural.
    #[must_use]
    pub const fn fluent(
        id: &'static str,
        args: &'static [&'static str],
        catalog: &'static Catalog,
    ) -> Self {
        let en_us = Source::Fluent(catalog);
        Message { id, args, en_us }
    }

    /// Its id in every locale's Fluent file.
    #[must_use]
    pub const fn id(self) -> &'static str {
        self.id
    }

    /// The arguments its `en-US` text uses.
    #[must_use]
    pub const fn args(self) -> &'static [&'static str] {
        self.args
    }

    /// Its `en-US` text.
    pub(crate) fn en_us(self, args: &[(&'static str, Value)]) -> String {
        match self.en_us {
            Source::Words(parts) => parts.iter().map(|part| part.text(args)).collect(),
            Source::Fluent(catalog) => (catalog.text)(catalog, self.id, args),
        }
    }

    /// Stops the build when `given` isn't exactly the arguments the message
    /// needs. `tr!` and `tr_in!` run it at compile time.
    ///
    /// # Panics
    ///
    /// When an argument is missing or isn't the message's.
    pub const fn check(self, given: &[&str]) {
        let mut i = 0;
        while i < self.args.len() {
            assert!(
                has(given, self.args[i]),
                "an argument this message needs is missing; its docs show them"
            );
            i += 1;
        }
        let mut i = 0;
        while i < given.len() {
            assert!(
                has(self.args, given[i]),
                "this message doesn't use one of the arguments; its docs show them"
            );
            i += 1;
        }
    }
}

impl Part {
    /// Its text, as Fluent would write it.
    fn text<'a>(self, args: &'a [(&'static str, Value)]) -> Cow<'a, str> {
        let name = match self {
            Part::Text(words) => return words.into(),
            Part::Arg(name) => name,
        };
        match args.iter().find(|(given, _)| *given == name) {
            Some((_, Value::String(words))) => words.as_ref().into(),
            Some((_, Value::Number(number))) => number.as_string(),
            _ => name.into(),
        }
    }
}

/// Whether `names` holds `name`.
const fn has(names: &[&str], name: &str) -> bool {
    let mut i = 0;
    while i < names.len() {
        if same(names[i].as_bytes(), name.as_bytes()) {
            return true;
        }
        i += 1;
    }
    false
}

/// `a == b`, which a `const fn` can't write for strings yet.
const fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// A message in the locale of an [`I18n`](crate::I18n), for code with no
/// Dioxus page around it (a prerender build, a Worker):
/// `tr_in!(i18n, msg::NEXT_GAME, team = "Bears")`. The id and the arguments
/// are checked when it compiles.
#[macro_export]
macro_rules! tr_in {
    ($i18n:expr, $message:path $(, $arg:ident = $value:expr)* $(,)?) => {{
        const { $crate::Message::check($message, &[$(::core::stringify!($arg)),*]) };
        $i18n.text($message, &[$((::core::stringify!($arg), $crate::Value::from($value))),*])
    }};
}

/// A message in the page's locale: `tr!(msg::NEXT_GAME, team = "Bears")`.
/// Use it where a component renders; it re-renders when the locale's text
/// arrives. The id and the arguments are checked when it compiles.
#[cfg(feature = "dioxus")]
#[macro_export]
macro_rules! tr {
    ($message:path $(, $arg:ident = $value:expr)* $(,)?) => {
        $crate::tr_in!($crate::use_i18n(), $message $(, $arg = $value)*)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO: Message = Message::words("two", &["day", "team"], &[]);

    #[test]
    fn the_arguments_can_come_in_any_order() {
        TWO.check(&["team", "day"]);
        Message::words("none", &[], &[]).check(&[]);
    }

    #[test]
    #[should_panic(expected = "is missing")]
    fn a_missing_argument_stops_the_build() {
        TWO.check(&["team"]);
    }

    #[test]
    #[should_panic(expected = "doesn't use")]
    fn an_argument_it_does_not_use_stops_the_build() {
        TWO.check(&["team", "day", "time"]);
    }
}
