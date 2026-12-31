//! One requirement in its own file, `<project>/docs/requirements/<ID>.md`
//! (standards decision 0054).
//!
//! ```markdown
//! ---
//! priority: must
//! added: 2026-11-27
//! ---
//!
//! # COOK-001: A recipe is easy to cook from on a phone
//!
//! ## Why
//!
//! Jim cooks from his phone, one hand free.
//!
//! ## Accept
//!
//! - No sideways scrolling at 375 px wide.
//! - Body text at least 16 px.
//! ```
//!
//! A retired one adds `retired: <yyyy-mm-dd>` and `retired_why: <why>`.

use chrono::NaiveDate;

use crate::ParseError;
use crate::ids::parse_requirement_id;
use crate::markdown::{join_lines, wrap};
use crate::requirements::{Priority, Requirement, Status};

/// The sections a file may have, in order. `Notes` is optional.
const SECTIONS: [&str; 3] = ["Why", "Accept", "Notes"];

const KEYS: [&str; 4] = ["priority", "added", "retired", "retired_why"];

/// What one requirement file holds. Its `## Notes` are for people only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementFile {
    pub requirement: Requirement,
    /// The day it was first written.
    pub added: NaiveDate,
}

impl RequirementFile {
    /// The file's text, which [`parse_requirement_file`] reads back.
    pub fn render(&self) -> String {
        let r = &self.requirement;
        let mut out = format!(
            "---\npriority: {}\nadded: {}\n",
            r.priority.as_str(),
            self.added
        );
        if let Status::Retired { date, why } = &r.status {
            out.push_str(&format!("retired: {date}\nretired_why: {}\n", quote(why)));
        }
        out.push_str(&format!("---\n\n# {}: {}\n", r.id, r.title));
        for (name, text) in [("Why", &r.why), ("Accept", &r.accept)] {
            out.push_str(&format!("\n## {name}\n"));
            if !text.is_empty() {
                out.push_str(&format!("\n{}\n", wrap(text)));
            }
        }
        out
    }
}

/// Parses the file named `<id>.md`, or says everything that is wrong with it.
pub fn parse_requirement_file(id: &str, text: &str) -> Result<RequirementFile, Vec<ParseError>> {
    let mut errors = Vec::new();
    if parse_requirement_id(id).is_none() {
        errors.push(ParseError::whole_file(format!(
            "`{id}.md` is not named by a requirement ID, `<PREFIX>-<nnn>.md`"
        )));
        return Err(errors);
    }
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    let body_start = match front_matter_end(&lines) {
        Ok(end) => end + 1,
        Err(error) => return Err(vec![error]),
    };
    let front = parse_front_matter(&lines[1..body_start - 1], &mut errors);
    let body = parse_body(id, &lines, body_start, &mut errors);
    match (front, body) {
        (Some(front), Some(body)) if errors.is_empty() => Ok(RequirementFile {
            requirement: Requirement {
                id: id.to_string(),
                title: body.title,
                priority: front.priority,
                why: body.why,
                accept: body.accept,
                status: front.status,
                line: body.line,
            },
            added: front.added,
        }),
        _ => {
            errors.sort_by_key(|e| e.line);
            Err(errors)
        }
    }
}

/// The index of the line that closes the front matter.
fn front_matter_end(lines: &[&str]) -> Result<usize, ParseError> {
    if lines.first() != Some(&"---") {
        return Err(ParseError::at(
            1,
            "a requirement file starts with `---` and its priority and added date",
        ));
    }
    (1..lines.len())
        .find(|i| lines[*i] == "---")
        .ok_or_else(|| ParseError::at(1, "the front matter is never closed with `---`"))
}

struct FrontMatter {
    priority: Priority,
    added: NaiveDate,
    status: Status,
}

/// Reads the lines between the two `---`. `None` once it has pushed why.
fn parse_front_matter(lines: &[&str], errors: &mut Vec<ParseError>) -> Option<FrontMatter> {
    let mut found: [Option<(String, usize)>; KEYS.len()] = Default::default();
    // The first line after the opening `---` is line 2.
    for (line_no, line) in (2..).zip(lines) {
        if line.is_empty() {
            continue;
        }
        let key_value = line.split_once(':');
        let index = key_value.and_then(|(key, _)| KEYS.iter().position(|k| *k == key));
        match (index, key_value) {
            (Some(index), Some((key, _))) if found[index].is_some() => {
                errors.push(ParseError::at(line_no, format!("{key} is given twice")));
            }
            (Some(index), Some((_, value))) => {
                found[index] = Some((unquote(value.trim()), line_no));
            }
            _ => errors.push(ParseError::at(
                line_no,
                format!(
                    "unknown front matter `{line}`: expected one of {}",
                    KEYS.join(", ")
                ),
            )),
        }
    }
    let [priority, added, retired, retired_why] = found;

    let priority = match priority {
        None => {
            errors.push(ParseError::at(1, "the front matter has no priority"));
            None
        }
        Some((value, line)) => {
            let priority = Priority::parse(&value);
            if priority.is_none() {
                errors.push(ParseError::at(
                    line,
                    format!("priority `{value}` is not must, should or could"),
                ));
            }
            priority
        }
    };
    let added = match added {
        None => {
            errors.push(ParseError::at(1, "the front matter has no added date"));
            None
        }
        Some(value) => date("added", &value, errors),
    };
    let status = match (retired, retired_why) {
        (None, None) => Some(Status::Active),
        (Some(day), Some((why, _))) if !why.is_empty() => {
            date("retired", &day, errors).map(|date| Status::Retired { date, why })
        }
        (Some((_, line)), _) | (None, Some((_, line))) => {
            errors.push(ParseError::at(
                line,
                "a retired requirement has both `retired: <yyyy-mm-dd>` and `retired_why: <why>`",
            ));
            None
        }
    };
    Some(FrontMatter {
        priority: priority?,
        added: added?,
        status: status?,
    })
}

fn date(
    key: &str,
    (value, line): &(String, usize),
    errors: &mut Vec<ParseError>,
) -> Option<NaiveDate> {
    let date = NaiveDate::parse_from_str(value, "%Y-%m-%d").ok();
    if date.is_none() {
        errors.push(ParseError::at(
            *line,
            format!("{key} `{value}` is not a date like 2026-12-01"),
        ));
    }
    date
}

struct Body {
    title: String,
    /// 1-based line of the heading.
    line: usize,
    why: String,
    accept: String,
}

/// A `##` section, as it is read.
struct Section<'a> {
    /// Its place in [`SECTIONS`].
    index: usize,
    line: usize,
    lines: Vec<&'a str>,
}

/// Reads the heading and the sections. `None` once it has pushed why.
fn parse_body(
    id: &str,
    lines: &[&str],
    start: usize,
    errors: &mut Vec<ParseError>,
) -> Option<Body> {
    let mut title: Option<(String, usize)> = None;
    let mut sections: Vec<Section> = Vec::new();
    for (index, line) in lines.iter().enumerate().skip(start) {
        let line_no = index + 1;
        let text = line.trim_start();
        if text.starts_with("```") {
            errors.push(ParseError::at(
                line_no,
                "code blocks are not allowed in a requirement",
            ));
        } else if let Some(heading) = line.strip_prefix("# ").filter(|_| title.is_none()) {
            title = Some((parse_title(id, heading, line_no, errors)?, line_no));
        } else if is_heading(line) {
            match next_section(line, line_no, sections.last()) {
                Ok(section) => sections.push(section),
                Err(error) => errors.push(error),
            }
        } else if let Some(section) = sections.last_mut() {
            section.lines.push(line);
        } else if !line.is_empty() {
            errors.push(ParseError::at(
                line_no,
                "unexpected text: a requirement holds only its heading, Why, Accept and Notes",
            ));
        }
    }
    let Some((title, line)) = title else {
        errors.push(ParseError::at(
            start + 1,
            format!("no `# {id}: <title>` heading"),
        ));
        return None;
    };
    let mut required = |wanted: usize| {
        let name = SECTIONS[wanted];
        let Some(section) = sections.iter().find(|s| s.index == wanted) else {
            errors.push(ParseError::at(line, format!("{id} has no `## {name}`")));
            return None;
        };
        let text = join_lines(&section.lines);
        if text.is_empty() {
            errors.push(ParseError::at(
                section.line,
                format!("{id}: {name} is empty"),
            ));
            return None;
        }
        Some(text)
    };
    let (why, accept) = (required(0), required(1));
    Some(Body {
        title,
        line,
        why: why?,
        accept: accept?,
    })
}

fn parse_title(
    id: &str,
    heading: &str,
    line: usize,
    errors: &mut Vec<ParseError>,
) -> Option<String> {
    let title = heading
        .strip_prefix(id)
        .and_then(|rest| rest.strip_prefix(':'))
        .map(str::trim);
    match title {
        Some("") => errors.push(ParseError::at(
            line,
            format!("requirement {id} has no title"),
        )),
        None => errors.push(ParseError::at(
            line,
            format!(
                "heading `# {heading}` doesn't match the file name: expected `# {id}: <title>`"
            ),
        )),
        Some(title) => return Some(title.to_string()),
    }
    None
}

/// One to six `#`s, then a space or the end of the line.
fn is_heading(line: &str) -> bool {
    let rest = line.trim_start_matches('#');
    (1..=6).contains(&(line.len() - rest.len())) && (rest.is_empty() || rest.starts_with(' '))
}

/// The section a heading opens, which must come after the `last` one.
fn next_section<'a>(
    line: &str,
    line_no: usize,
    last: Option<&Section>,
) -> Result<Section<'a>, ParseError> {
    line.strip_prefix("## ")
        .and_then(|name| SECTIONS.iter().position(|s| *s == name.trim()))
        .filter(|index| last.is_none_or(|last| last.index < *index))
        .map(|index| Section {
            index,
            line: line_no,
            lines: Vec::new(),
        })
        .ok_or_else(|| {
            ParseError::at(
                line_no,
                format!(
                    "unexpected heading `{line}`: only `## Why`, `## Accept` and an optional `## Notes`, once each and in that order"
                ),
            )
        })
}

/// Quotes a front matter value when it holds a `:`, `#` or quote, as issue
/// files do.
fn quote(value: &str) -> String {
    if value.contains([':', '#', '"']) {
        format!("\"{}\"", value.replace('"', "\\\""))
    } else {
        value.to_string()
    }
}

fn unquote(value: &str) -> String {
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .map_or_else(|| value.to_string(), |v| v.replace("\\\"", "\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
---
priority: must
added: 2026-11-27
---

# COOK-001: A recipe is easy to cook from on a phone

## Why

Jim cooks from his phone,
one hand free.

## Accept

- No sideways scrolling at 375 px wide.
- Body text at least 16 px.

## Notes

Anything else, for people.
";

    fn errors(text: &str) -> Vec<(Option<usize>, String)> {
        parse_requirement_file("COOK-001", text)
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|e| (e.line, e.message))
            .collect()
    }

    /// The one problem that changing `from` to `to` in the example makes.
    fn one_error(from: &str, to: &str) -> (Option<usize>, String) {
        assert!(EXAMPLE.contains(from), "{from}");
        let found = errors(&EXAMPLE.replacen(from, to, 1));
        assert_eq!(found.len(), 1, "{found:?}");
        found[0].clone()
    }

    #[test]
    fn parses_the_documented_example() -> Result<(), Vec<ParseError>> {
        let file = parse_requirement_file("COOK-001", EXAMPLE)?;
        let r = &file.requirement;
        assert_eq!(r.id, "COOK-001");
        assert_eq!(r.title, "A recipe is easy to cook from on a phone");
        assert_eq!(r.priority, Priority::Must);
        assert_eq!(r.why, "Jim cooks from his phone, one hand free.");
        assert_eq!(
            r.accept,
            "- No sideways scrolling at 375 px wide.\n- Body text at least 16 px."
        );
        assert!(r.is_active());
        assert_eq!(r.line, 6);
        assert_eq!(file.added.to_string(), "2026-11-27");
        Ok(())
    }

    #[test]
    fn a_retired_requirement_says_when_and_why() -> Result<(), Vec<ParseError>> {
        let text = EXAMPLE.replacen(
            "added: 2026-11-27\n",
            "added: 2026-11-27\nretired: 2026-12-01\nretired_why: \"nobody prints: \\\"ever\\\"\"\n",
            1,
        );
        let file = parse_requirement_file("COOK-001", &text)?;
        let Status::Retired { date, why } = &file.requirement.status else {
            return Err(vec![ParseError::whole_file("not retired")]);
        };
        assert_eq!(date.to_string(), "2026-12-01");
        assert_eq!(why, "nobody prints: \"ever\"");
        Ok(())
    }

    #[test]
    fn what_it_renders_it_reads_back() -> Result<(), Vec<ParseError>> {
        let long = "word ".repeat(60);
        for why in ["short", "a - b # c", long.trim()] {
            for accept in ["one; two", "First.\n\n- a\n- b\n\nLast.", long.trim()] {
                let mut file = parse_requirement_file("COOK-001", EXAMPLE)?;
                file.requirement.why = why.into();
                file.requirement.accept = accept.into();
                file.requirement.status = Status::Retired {
                    date: file.added,
                    why: "it's \"gone\": really".into(),
                };
                file.requirement.line = 8;
                let text = file.render();
                assert_eq!(parse_requirement_file("COOK-001", &text)?, file, "{text}");
            }
        }
        Ok(())
    }

    #[test]
    fn refuses_a_heading_that_is_not_the_files() {
        let (line, message) = one_error("# COOK-001: A", "# COOK-002: A");
        assert_eq!(line, Some(6));
        assert!(message.contains("doesn't match the file name"), "{message}");
        // `COOK-0011` starts with the ID and is another one.
        assert_eq!(errors(&EXAMPLE.replace("COOK-001:", "COOK-0011:")).len(), 1);
        let (_, message) = one_error(
            "# COOK-001: A recipe is easy to cook from on a phone",
            "# COOK-001:",
        );
        assert!(message.contains("no title"), "{message}");
        let (_, message) = one_error("# COOK-001: A recipe is easy to cook from on a phone\n", "");
        assert!(message.contains("no `# COOK-001: <title>`"), "{message}");
        let bad = parse_requirement_file("cook-1", EXAMPLE).err();
        assert!(bad.is_some_and(|e| e[0].message.contains("not named by")));
    }

    #[test]
    fn refuses_bad_front_matter() {
        for (from, to, line, want) in [
            ("priority: must", "priority: high", 2, "`high`"),
            ("priority: must\n", "", 1, "no priority"),
            ("added: 2026-11-27\n", "", 1, "no added date"),
            ("2026-11-27", "yesterday", 3, "not a date"),
            ("added:", "owner: Jim\nadded:", 3, "unknown front matter"),
            ("added:", "priority: must\nadded:", 3, "given twice"),
            ("added:", "retired: 2026-12-01\nadded:", 3, "both"),
            ("added:", "retired_why: gone\nadded:", 3, "both"),
            ("---\npri", "pri", 1, "starts with `---`"),
            ("27\n---\n", "27\n", 1, "never closed"),
        ] {
            let (at, message) = one_error(from, to);
            assert!(message.contains(want), "{message}");
            assert_eq!(at, Some(line), "{message}");
        }
    }

    #[test]
    fn refuses_anything_but_its_sections() {
        for (from, to, want) in [
            ("## Why\n", "Prose.\n\n## Why\n", "unexpected text"),
            ("## Notes", "## Details", "unexpected heading `## Details`"),
            ("## Notes", "### Notes", "unexpected heading"),
            ("## Notes", "# COOK-002: Another", "unexpected heading"),
            ("## Notes", "## Why", "unexpected heading"),
            ("Anything else", "```", "code blocks"),
            (
                "Jim cooks from his phone,\none hand free.\n",
                "",
                "Why is empty",
            ),
        ] {
            let (_, message) = one_error(from, to);
            assert!(message.contains(want), "{message}");
        }
        let cut = &EXAMPLE[..EXAMPLE.find("## Accept").unwrap_or_default()];
        assert!(errors(cut)[0].1.contains("no `## Accept`"));
    }
}
