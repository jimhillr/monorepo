//! The build-time list of an app's flags for the browser reader
//! ([decision 0007](../../docs/decisions/0007-per-user-flags-and-personas.md)
//! item 2, standards decision 0018 amendment of 2026-12-13 item 4).
//!
//! An app rendered in the browser calls [`rust_for`] from its `build.rs`
//! with the text of its `authz/flags.toml` (or `None` when it has none)
//! and `include!`s the result. It defines two items:
//!
//! - `DECLARED`, a `&[auth_sdk::flags::Declared]` with each flag's key,
//!   choices and default, in the file's order;
//! - `READER`, an `auth_sdk::flags::ApiReader` when the app declares a
//!   flag, else `auth_sdk::flags::NoFlags`, which never calls anything.
//!   So a flagless app never instantiates the reader's request code and
//!   makes zero calls.
//!
//! ```ignore
//! // build.rs
//! let text = std::fs::read_to_string("authz/flags.toml").ok();
//! let code = auth_sdk_authz::flags::codegen::rust_for(text.as_deref())?;
//! std::fs::write(out_dir.join("flags.rs"), code)?;
//! println!("cargo::rerun-if-changed=authz/flags.toml");
//! ```

use std::fmt::Write as _;

use super::decl::Flags;
use crate::Error;

/// The Rust source for `flags`. Keys and choices are plain identifiers
/// (PER-001), so they go in string literals as they are.
#[must_use]
pub fn rust(flags: &Flags) -> String {
    let mut out = String::from(
        "// Generated from authz/flags.toml by auth_sdk_authz::flags::codegen. Don't edit.\n",
    );
    out.push_str("pub const DECLARED: &[::auth_sdk::flags::Declared] = &[");
    for flag in flags.flags() {
        let _ = write!(
            out,
            "\n    ::auth_sdk::flags::Declared {{ key: \"{}\", choices: &[",
            flag.key
        );
        for (i, choice) in flag.choices.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "\"{choice}\"");
        }
        let _ = write!(out, "], default: \"{}\" }},", flag.default);
    }
    if !flags.is_empty() {
        out.push('\n');
    }
    out.push_str("];\n");
    if flags.is_empty() {
        out.push_str(
            "pub static READER: ::auth_sdk::flags::NoFlags = ::auth_sdk::flags::NoFlags;\n",
        );
    } else {
        out.push_str(
            "pub static READER: ::auth_sdk::flags::ApiReader = ::auth_sdk::flags::ApiReader::new(DECLARED);\n",
        );
    }
    out
}

/// [`rust`] for the text of `flags.toml`; `None` (no file) is no flags.
///
/// # Errors
///
/// [`Error::Levels`] with PER-001 when the file breaks a rule.
pub fn rust_for(text: Option<&str>) -> Result<String, Error> {
    let flags = match text {
        Some(text) => Flags::parse(text)?,
        None => Flags::default(),
    };
    Ok(rust(&flags))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_file_and_an_empty_file_give_the_reader_that_never_calls() {
        for text in [None, Some(""), Some("# nothing yet\n")] {
            let code = rust_for(text).unwrap_or_default();
            assert!(code.contains("DECLARED: &[::auth_sdk::flags::Declared] = &[];"));
            assert!(code.contains("READER: ::auth_sdk::flags::NoFlags"));
            assert!(!code.contains("ApiReader"));
        }
    }

    #[test]
    fn declared_flags_list_choices_and_defaults_in_order() {
        let text = r#"
            [[flag]]
            key = "sponsor"
            description = "The sponsor buttons."

            [[flag]]
            key = "theme"
            description = "The colors."
            choices = ["classic", "earthy"]
            default = "earthy"
        "#;
        let code = rust_for(Some(text)).unwrap_or_default();
        assert!(code.contains(
            "Declared { key: \"sponsor\", choices: &[\"off\", \"on\"], default: \"off\" },\n    ::auth_sdk::flags::Declared { key: \"theme\", choices: &[\"classic\", \"earthy\"], default: \"earthy\" },"
        ));
        assert!(code.contains("ApiReader::new(DECLARED)"));
        assert!(!code.contains("NoFlags"));
    }

    #[test]
    fn a_broken_file_is_refused() {
        let err = rust_for(Some("[[flag]]\nkey = \"Bad Key\"\ndescription = \"x\"\n"));
        assert!(err.is_err());
    }
}
