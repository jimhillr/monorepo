//! The differences between the two programs that are kept on purpose,
//! as the comparer applies them. The list for people, with each
//! reason, is `docs/parity-differences.md`; a difference is only added
//! here once Jim has agreed to it there.

/// A window title with the version number taken out: the port is
/// version 6 and says so, and nothing else in a title may differ.
#[must_use]
pub fn title(title: &str) -> String {
    const MARK: &str = " - Version ";
    let Some(at) = title.find(MARK) else {
        return title.to_owned();
    };
    let (before, rest) = title.split_at(at);
    let after = rest.get(MARK.len()..).unwrap_or("");
    let tail = after
        .find(' ')
        .map_or("", |space| after.get(space..).unwrap_or(""));
    format!("{before}{MARK}(any){tail}")
}

/// Tables that only one program has, on purpose: the port's own record
/// keeping, and the original's run history, which holds the version
/// and the time of each start.
pub const TABLES_NOT_COMPARED: &[&str] = &["exehistory", "exe_history"];

#[cfg(test)]
mod tests {
    use super::title;

    #[test]
    fn only_the_version_number_is_forgiven_in_a_title() {
        let old = "AV4  (Campaign 5 For 2007) - Version 5.12.8 Registered";
        let new = "AV4  (Campaign 5 For 2007) - Version 6.0.0 Registered";
        assert_eq!(title(old), title(new));
        assert_ne!(
            title(old),
            title("AV4  (Campaign 6 For 2007) - Version 6.0.0 Registered")
        );
        assert_ne!(
            title(old),
            title("AV4  (Campaign 5 For 2007) - Version 6.0.0")
        );
        assert_eq!(title("Customers"), "Customers");
    }
}
