//! Where a recipe came from, split so its web address can be a link.

/// A recipe's `Source:` text around the first web address in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit<'a> {
    /// The words before the address, or all of them when there is none.
    pub before: &'a str,
    /// The address, when the source has one.
    pub link: Option<Link<'a>>,
    /// The words after the address.
    pub after: &'a str,
}

/// A web address in a source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link<'a> {
    /// The whole address.
    pub url: &'a str,
    /// The site's name, without `www.`, such as `seriouseats.com`.
    pub site: &'a str,
}

/// Splits `source` at its first `https://` address, which ends at a space or
/// a closing bracket. Anything else, `http://` included, stays as words.
#[must_use]
pub fn credit(source: &str) -> Credit<'_> {
    const SCHEME: &str = "https://";
    let source = source.trim();
    let none = Credit {
        before: source,
        link: None,
        after: "",
    };
    let Some(start) = source.find(SCHEME) else {
        return none;
    };
    let (before, rest) = source.split_at(start);
    let end = rest
        .find(|c: char| c.is_whitespace() || matches!(c, ')' | '>' | ';' | ','))
        .unwrap_or(rest.len());
    let (url, after) = rest.split_at(end);
    let host = url[SCHEME.len()..].split(['/', '?', '#']).next();
    let Some(host) = host.filter(|host| !host.is_empty()) else {
        return none;
    };
    Credit {
        before,
        link: Some(Link {
            url,
            site: host.strip_prefix("www.").unwrap_or(host),
        }),
        after,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_becomes_a_link_named_for_its_site() {
        let credit = credit(
            "Inspired by Ann Lee, Pie (https://www.example.com/pie?x=1); written in our own words",
        );
        assert_eq!(credit.before, "Inspired by Ann Lee, Pie (");
        assert_eq!(
            credit.link,
            Some(Link {
                url: "https://www.example.com/pie?x=1",
                site: "example.com"
            })
        );
        assert_eq!(credit.after, "); written in our own words");
    }

    #[test]
    fn a_source_with_no_safe_address_is_only_words() {
        for source in [
            "Grandma Hill's recipe card, about 1972",
            "http://example.com/pie",
            "javascript:alert(1)",
            "https://",
        ] {
            let credit = credit(source);
            assert_eq!((credit.before, credit.link), (source, None));
            assert_eq!(credit.after, "");
        }
    }
}
