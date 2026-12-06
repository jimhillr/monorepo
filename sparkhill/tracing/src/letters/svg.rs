//! Reading and writing the letter files. A file is an SVG document whose
//! `<path>` elements are the strokes, in order. A path's `d` is one "move
//! to" (`M x y`) and then one or more cubic segments (`C x1 y1 x2 y2 x y`),
//! absolute coordinates only, with `C` written before every segment.

use super::{Cubic, Letter, Xy};
use std::fmt;
#[cfg(test)]
use std::fmt::Write as _;

/// Why a letter file doesn't parse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The file has no `<path>` with a `d`.
    NoStrokes,
    /// A path's data uses a command other than `M` and `C`, or `M` other
    /// than first; holds the command.
    Command(String),
    /// A path's data has a number that doesn't parse, or the wrong count.
    Numbers,
    /// A path has a move but no segment.
    NoSegments,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoStrokes => write!(f, "no <path d=\"...\"> strokes"),
            Self::Command(c) => write!(f, "command {c:?}: only M first, then C"),
            Self::Numbers => write!(f, "a coordinate is missing or not a number"),
            Self::NoSegments => write!(f, "a stroke has no C segment"),
        }
    }
}

/// The letter in an SVG file's text.
pub fn parse(file: &str) -> Result<Letter, ParseError> {
    let strokes = path_data(file).map(stroke).collect::<Result<Vec<_>, _>>()?;
    if strokes.is_empty() {
        return Err(ParseError::NoStrokes);
    }
    Ok(Letter { strokes })
}

/// The `d` of every `<path` element, in order.
fn path_data(file: &str) -> impl Iterator<Item = &str> {
    file.split("<path").skip(1).filter_map(|element| {
        let tag = element.split('>').next()?;
        let start = tag.find(" d=\"")? + 4;
        let len = tag[start..].find('"')?;
        Some(&tag[start..start + len])
    })
}

/// One stroke from a path's `d`.
fn stroke(d: &str) -> Result<Vec<Cubic>, ParseError> {
    let mut groups = d.split_inclusive(['M', 'C']).peekable();
    // `split_inclusive` keeps each command at the end of the piece before
    // it, so the text before the first command must be blank.
    let lead = groups.next().unwrap_or_default();
    if lead.trim() != "M" {
        return Err(ParseError::Command(lead.trim().to_owned()));
    }
    let mut segments: Vec<Cubic> = Vec::new();
    let mut at: Option<Xy> = None;
    for group in groups {
        let (numbers, next) = match group.strip_suffix(['M', 'C']) {
            Some(rest) => (rest, group.chars().last()),
            None => (group, None),
        };
        let n = numbers_in(numbers)?;
        match (at, n.as_slice()) {
            (None, [x, y]) => at = Some((*x, *y)),
            (Some(from), [x1, y1, x2, y2, x, y]) => {
                segments.push([from, (*x1, *y1), (*x2, *y2), (*x, *y)]);
                at = Some((*x, *y));
            }
            _ => return Err(ParseError::Numbers),
        }
        if next == Some('M') {
            return Err(ParseError::Command("M".to_owned()));
        }
    }
    if segments.is_empty() {
        return Err(ParseError::NoSegments);
    }
    Ok(segments)
}

/// The numbers in a run of path data, separated by spaces or commas.
fn numbers_in(text: &str) -> Result<Vec<f64>, ParseError> {
    if let Some(c) = text.chars().find(char::is_ascii_alphabetic) {
        return Err(ParseError::Command(c.to_string()));
    }
    text.split([' ', ',', '\n', '\t'])
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or(ParseError::Numbers)
        })
        .collect()
}

#[cfg(test)]
/// `letter` as the text of its file, coordinates to one decimal place.
/// `title` names it for a person opening the file.
pub fn write(letter: &Letter, title: &str) -> String {
    let max_x = letter
        .strokes
        .iter()
        .flatten()
        .flatten()
        .map(|p| p.0)
        .fold(0.0, f64::max);
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-10 -10 {} 180\" \
         fill=\"none\" stroke=\"black\" stroke-width=\"3\" \
         stroke-linecap=\"round\" stroke-linejoin=\"round\">\n  <title>{title}</title>\n",
        number(max_x + 20.0)
    );
    for segments in &letter.strokes {
        let Some(first) = segments.first() else {
            continue;
        };
        let mut d = format!("M {} {}", number(first[0].0), number(first[0].1));
        for seg in segments {
            let _ = write!(d, " C");
            for p in &seg[1..] {
                let _ = write!(d, " {} {}", number(p.0), number(p.1));
            }
        }
        let _ = writeln!(out, "  <path d=\"{d}\"/>");
    }
    out.push_str("</svg>\n");
    out
}

#[cfg(test)]
/// `v` to one decimal place, without a trailing `.0` or a `-0`.
pub fn number(v: f64) -> String {
    let rounded = (v * 10.0).round() / 10.0;
    let text = format!("{rounded:.1}");
    let text = text.strip_suffix(".0").unwrap_or(&text).to_owned();
    if text == "-0" { "0".to_owned() } else { text }
}
