//! The Rust source [`generate`](crate::generate) writes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use fluent_syntax::ast::{Entry, Message, Resource};
use fluent_syntax::{parser, serializer};

use crate::parts::{self, Part};
use crate::{Error, args};

/// One `en-US` Fluent file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// Its name without `.ftl`, such as `schedule`.
    pub feature: String,
    /// What it holds.
    pub text: String,
}

/// The generated module for `sources`: a public `Message` constant per
/// message. One of plain words and arguments is written out as Rust; one that
/// needs Fluent (a plural, a function) points to its file's private `Catalog`,
/// so a binary keeps only the files and the code it uses.
///
/// # Errors
///
/// Lists every file that doesn't parse and every message that has no text,
/// has attributes, has an id another message has, refers outside its file,
/// or whose id or argument isn't a Rust name.
pub fn code(sources: &[Source]) -> Result<String, Error> {
    let mut out = String::from("// Generated from locales/en-US by design_system_i18n_build.\n");
    let mut problems = Vec::new();
    let mut taken = BTreeMap::new();
    for source in sources {
        match parser::parse(source.text.as_str()) {
            Ok(file) => problems.extend(add_file(&mut out, source, &file, &mut taken)),
            Err((_, errors)) => problems.extend(errors.iter().map(|error| {
                let before = source.text.get(..error.pos.start).unwrap_or_default();
                let line = before.matches('\n').count() + 1;
                format!("{}.ftl line {line}: {error}", source.feature)
            })),
        }
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(Error(problems))
    }
}

/// Adds one file's catalog and constants to `out`, and returns its problems.
/// `taken` holds the constants so far, with the file each came from.
fn add_file<'a>(
    out: &mut String,
    source: &'a Source,
    file: &Resource<&'a str>,
    taken: &mut BTreeMap<String, &'a str>,
) -> Vec<String> {
    let feature = source.feature.as_str();
    let args = match args::of_messages(file) {
        Ok(args) => args,
        Err(missing) => return in_file(feature, missing),
    };
    let catalog = format!("CATALOG_{}", constant(feature));
    let patterns = parts::patterns(file);
    let mut fluent = false;
    let mut problems = Vec::new();
    for entry in &file.body {
        let Entry::Message(message) = entry else {
            continue;
        };
        let name = constant(message.id.name);
        let args = &args[message.id.name];
        problems.extend(unusable(message, args));
        if let Some(other) = taken.insert(name.clone(), feature) {
            problems.push(format!("{} is already in {other}.ftl", message.id.name));
        }
        let id = message.id.name;
        let args: Vec<_> = args.iter().collect();
        let made = if let Some(parts) = parts::of(id, &patterns) {
            format!("words({id:?}, &{args:?}, &[{}])", list(&parts))
        } else {
            fluent = true;
            format!("fluent({id:?}, &{args:?}, &{catalog})")
        };
        let _ = writeln!(
            out,
            "\n{}pub const {name}: ::design_system_i18n::Message = ::design_system_i18n::Message::{made};",
            doc(message),
        );
    }
    if fluent {
        let _ = writeln!(
            out,
            "\nstatic {catalog}: ::design_system_i18n::Catalog = ::design_system_i18n::Catalog::new({:?});",
            without_comments(file),
        );
    }
    in_file(feature, problems)
}

/// `parts` as Rust, for a slice.
fn list(parts: &[Part]) -> String {
    let one = |part: &Part| match part {
        Part::Text(text) => format!("::design_system_i18n::Part::Text({text:?})"),
        Part::Arg(name) => format!("::design_system_i18n::Part::Arg({name:?})"),
    };
    parts.iter().map(one).collect::<Vec<_>>().join(", ")
}

fn in_file(feature: &str, problems: Vec<String>) -> Vec<String> {
    let name = |problem| format!("{feature}.ftl: {problem}");
    problems.into_iter().map(name).collect()
}

/// What stops Rust code from using a message.
fn unusable(message: &Message<&str>, args: &BTreeSet<&str>) -> Vec<String> {
    let id = message.id.name;
    let mut problems = Vec::new();
    if message.value.is_none() {
        problems.push(format!("{id} has no text"));
    }
    if !message.attributes.is_empty() {
        problems.push(format!(
            "{id} has attributes: give each text its own message"
        ));
    }
    for arg in args.iter().filter(|arg| !is_snake_case(arg)) {
        problems.push(format!(
            "{id}: ${arg} must be snake_case, as Rust names are"
        ));
    }
    problems
}

/// Fluent names already start with a letter and hold only ASCII letters,
/// digits, `-` and `_`.
fn is_snake_case(name: &str) -> bool {
    !name.contains(|c: char| c == '-' || c.is_ascii_uppercase())
}

/// `schedule-next-game` as `SCHEDULE_NEXT_GAME`.
fn constant(id: &str) -> String {
    let upper = |c: char| {
        if c.is_ascii_alphanumeric() {
            c.to_ascii_uppercase()
        } else {
            '_'
        }
    };
    id.chars().map(upper).collect()
}

/// The message as Fluent, as the constant's doc comment.
fn doc(message: &Message<&str>) -> String {
    let alone = Entry::Message(message.clone());
    let text = serializer::serialize(&Resource { body: vec![alone] });
    let mut out = String::from("/// ```text\n");
    for line in text.trim_end().lines() {
        let _ = writeln!(out, "/// {line}");
    }
    out.push_str("/// ```\n");
    out
}

/// The file as Fluent without its comments, which are for translators and
/// needn't be downloaded.
fn without_comments(file: &Resource<&str>) -> String {
    let body = file.body.iter().filter_map(|entry| match entry {
        Entry::Message(message) => Some(Entry::Message(Message {
            comment: None,
            ..message.clone()
        })),
        Entry::Term(term) => {
            let mut term = term.clone();
            term.comment = None;
            Some(Entry::Term(term))
        }
        _ => None,
    });
    serializer::serialize(&Resource {
        body: body.collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(feature: &str, text: &str) -> Source {
        Source {
            feature: feature.into(),
            text: text.into(),
        }
    }

    fn problems(text: &str) -> Vec<String> {
        code(&[source("a", text)]).unwrap_err().problems().to_vec()
    }

    #[test]
    fn writes_a_constant_per_message_with_its_arguments() {
        let text = "# For translators.\nnext-game = Next: { $team } at { $kickoff }\nplain = Hi\n";
        let code = code(&[source("schedule", text)]).unwrap();
        assert!(
            code.contains(
                r#"pub const NEXT_GAME: ::design_system_i18n::Message = ::design_system_i18n::Message::words("next-game", &["kickoff", "team"], &[::design_system_i18n::Part::Text("Next: "), "#
            ),
            "{code}"
        );
        assert!(
            code.contains(r#"::words("plain", &[], &[::design_system_i18n::Part::Text("Hi")])"#),
            "{code}"
        );
        assert!(
            code.contains("/// next-game = Next: { $team } at { $kickoff }\n"),
            "{code}"
        );
    }

    #[test]
    fn a_message_that_needs_fluent_brings_its_file_without_comments() {
        let plural = "b = { $n ->\n    [one] One\n   *[other] Many\n}\n";
        let text = format!("### File\n\n## Group\n\n# One\n{plural}# Term\n-c = C\n");
        let code = code(&[source("a", &text), source("plain", "d = D\n")]).unwrap();
        assert!(
            code.contains(r#"::fluent("b", &["n"], &CATALOG_A)"#),
            "{code}"
        );
        let catalogs: Vec<_> = code.lines().filter(|l| l.starts_with("static")).collect();
        assert_eq!(
            catalogs.len(),
            1,
            "a file of plain words needs none: {code}"
        );
        assert!(catalogs[0].contains("[one] One"), "{catalogs:?}");
        assert!(!catalogs[0].contains('#'), "{catalogs:?}");
    }

    #[test]
    fn a_file_that_does_not_parse_names_the_line() {
        let found = problems("ok = Fine\n\nbroken = { $\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("a.ftl line 3: "), "{found:?}");
    }

    #[test]
    fn messages_rust_cannot_use_are_reported_together() {
        let found = problems("a = { $game-id } { $Team }\nb =\n    .title = T\n");
        assert_eq!(
            found,
            [
                "a.ftl: a: $Team must be snake_case, as Rust names are",
                "a.ftl: a: $game-id must be snake_case, as Rust names are",
                "a.ftl: b has no text",
                "a.ftl: b has attributes: give each text its own message",
            ]
        );
    }

    #[test]
    fn one_id_belongs_to_one_file() {
        let error = code(&[source("a", "x-y = 1\n"), source("b", "x-y = 2\n")]).unwrap_err();
        assert_eq!(error.to_string(), "b.ftl: x-y is already in a.ftl");
    }

    #[test]
    fn a_reference_to_another_file_is_reported() {
        assert_eq!(
            problems("a = { b }\n"),
            ["a.ftl: a refers to b, which isn't in this file"]
        );
    }
}
