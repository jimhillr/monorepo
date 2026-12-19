//! The managed block of the effect list inside a project's clippy.toml.

use anyhow::{Result, bail};

pub const BEGIN: &str = "# effects:begin";
pub const END: &str = "# effects:end";

/// The block to copy into a clippy.toml, from the shared list's text: its
/// two lists without the header comment.
pub fn render_block(list: &str) -> String {
    let start = list
        .lines()
        .position(|l| l.starts_with("disallowed-"))
        .unwrap_or(0);
    let body: Vec<&str> = list.lines().skip(start).collect();
    format!(
        "{BEGIN}\n\
         # The effect list, copied from standards/effects/clippy.toml by\n\
         # `chores effects --sync`. Edit that file, not this block.\n\
         {}\n{END}\n",
        body.join("\n").trim_end()
    )
}

/// The block inside a clippy.toml, markers included, if it has one.
pub fn extract(text: &str) -> Option<&str> {
    let start = text.find(BEGIN)?;
    let end = text[start..].find(END)? + start + END.len();
    let end = if text[end..].starts_with('\n') {
        end + 1
    } else {
        end
    };
    Some(&text[start..end])
}

/// `old` with its block replaced by `block`, or the block appended.
pub fn merge(old: &str, block: &str) -> Result<String> {
    let new = if let Some(current) = extract(old) {
        old.replacen(current, block, 1)
    } else {
        for line in old.lines() {
            let key = line.trim_start();
            if key.starts_with("disallowed-methods") || key.starts_with("disallowed-types") {
                bail!(
                    "it has its own `{}`: move those entries into standards/effects/clippy.toml",
                    key.split('=').next().unwrap_or(key).trim()
                );
            }
        }
        let rest = old.trim_end();
        if rest.is_empty() {
            block.to_string()
        } else {
            format!("{rest}\n\n{block}")
        }
    };
    if let Err(e) = toml::from_str::<toml::Table>(&new) {
        bail!("the result isn't valid TOML: {e}");
    }
    Ok(new)
}
