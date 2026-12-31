//! The little Markdown a requirement's sections need: a text without its
//! line wraps, and that text wrapped again.

/// Where a line is wrapped, in characters.
const WIDTH: usize = 72;

/// Joins wrapped lines with a space, and keeps the breaks that mean
/// something: a new list item, and the blank line between paragraphs.
pub fn join_lines(lines: &[&str]) -> String {
    let mut out = String::new();
    let mut blank = false;
    for line in lines {
        if line.trim().is_empty() {
            blank = true;
            continue;
        }
        let item = starts_item(line.trim_start());
        if !out.is_empty() {
            out.push_str(match (blank, item) {
                (true, _) => "\n\n",
                (false, true) => "\n",
                (false, false) => " ",
            });
        }
        // An item's indent says which list it is in.
        out.push_str(if item || blank {
            line
        } else {
            line.trim_start()
        });
        blank = false;
    }
    out.trim().to_string()
}

/// Wraps each line of a text [`join_lines`] made, so it joins back the same.
pub(crate) fn wrap(text: &str) -> String {
    text.lines().map(wrap_line).collect::<Vec<_>>().join("\n")
}

fn wrap_line(line: &str) -> String {
    let content = line.trim_start();
    let mut indent = " ".repeat(line.len() - content.len());
    let mut out = indent.clone();
    if starts_item(content) {
        let marker = content.find(' ').map_or(0, |i| i + 1);
        indent.push_str(&" ".repeat(marker));
    }
    let mut width = out.len();
    for (index, word) in content.split(' ').enumerate() {
        let length = word.chars().count();
        // A word that would start a list, a heading or a quote stays put.
        let may_break = index > 0 && !out.ends_with(' ') && !starts_block(word);
        if may_break && width + 1 + length > WIDTH {
            out.push('\n');
            out.push_str(&indent);
            width = indent.len();
        } else if index > 0 {
            out.push(' ');
            width += 1;
        }
        out.push_str(word);
        width += length;
    }
    out
}

/// A `-`, `*`, `+` or `1.` list item.
fn starts_item(line: &str) -> bool {
    line.split_once(' ')
        .is_some_and(|(word, _)| is_marker(word))
}

fn is_marker(word: &str) -> bool {
    matches!(word, "-" | "*" | "+")
        || word
            .strip_suffix(['.', ')'])
            .is_some_and(|n| !n.is_empty() && n.len() <= 9 && n.chars().all(|c| c.is_ascii_digit()))
}

/// Whether Markdown, or our parser, would read a line that starts with this
/// word as something else than text.
fn starts_block(word: &str) -> bool {
    word.is_empty()
        || is_marker(word)
        || word.starts_with(['#', '>', '|', '='])
        || word.starts_with("---")
        || word.starts_with("```")
        || word.starts_with("~~~")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn join(text: &str) -> String {
        join_lines(&text.lines().collect::<Vec<_>>())
    }

    #[test]
    fn joins_wraps_and_keeps_lists_and_paragraphs() {
        assert_eq!(join("\none\ntwo\n\n"), "one two");
        assert_eq!(join("one\n\n\ntwo"), "one\n\ntwo");
        assert_eq!(
            join("- one\n  more\n- two\n  - in"),
            "- one more\n- two\n  - in"
        );
        assert_eq!(join("1. one\n2. two"), "1. one\n2. two");
        assert_eq!(join("-5 degrees\n-6 too"), "-5 degrees -6 too");
    }

    #[test]
    fn wraps_so_it_joins_back() {
        let filler = "x".repeat(68);
        for text in [
            "short".to_string(),
            format!("{filler} - not a list item # nor a heading"),
            format!("{filler} 12. not a number either"),
            format!("- {filler} item goes on here\n- two"),
            format!("a\n\n  - {filler} nested item"),
            format!("{filler} two  spaces"),
        ] {
            let wrapped = wrap(&text);
            assert_eq!(join(&wrapped), text, "{wrapped}");
            assert!(wrapped.lines().all(|l| l.len() < 90), "{wrapped}");
        }
        assert_eq!(
            wrap(&format!("- {filler} more")),
            format!("- {filler}\n  more")
        );
    }
}
