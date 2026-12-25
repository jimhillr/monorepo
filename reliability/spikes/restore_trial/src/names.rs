//! Which databases the trial may make and delete.

use serde_json::Value;

/// The trial only ever touches staging databases: a name that isn't a
/// `jhr-db-s1-<id>` resource ID is refused, so a wrong edit can't point its
/// delete at something live.
pub fn is_throwaway(name: &str) -> bool {
    name.strip_prefix("jhr-db-s1-").is_some_and(|id| {
        id.len() == 8
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

/// The `database_name` of the binding `binding` in a wrangler.toml.
pub fn database_name<'a>(toml: &'a str, binding: &str) -> Option<&'a str> {
    let value = |line: &'a str, key: &str| {
        let (k, v) = line.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches('"'))
    };
    toml.split("[[d1_databases]]")
        .skip(1)
        .find(|table| table.lines().find_map(|l| value(l, "binding")) == Some(binding))?
        .lines()
        .find_map(|l| value(l, "database_name"))
}

/// Name and ID of every database in `wrangler d1 list --json`.
pub fn listed(json: &str) -> Option<Vec<(String, String)>> {
    let all: Value = serde_json::from_str(json).ok()?;
    all.as_array()?
        .iter()
        .map(|db| {
            let field = |key: &str| db[key].as_str().map(str::to_string);
            Some((field("name")?, field("uuid")?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOML: &str = include_str!("../wrangler.toml");

    #[test]
    fn only_staging_databases_pass() {
        assert!(is_throwaway("jhr-db-s1-44r20c9x"));
        for name in [
            "",
            "jimhillr-blue-eel",
            "jhr-db-p1-1c5nk0j4",
            "jhr-sv-s1-m4k7t2wq",
            "jhr-db-s1-",
            "jhr-db-s1-44r20c9x-x",
            "jhr-db-s1-44R20C9X",
        ] {
            assert!(!is_throwaway(name), "{name}");
        }
    }

    #[test]
    fn the_committed_config_names_two_throwaway_databases() {
        let live = database_name(TOML, "LIVE");
        let copy = database_name(TOML, "COPY");
        assert!(live.is_some_and(is_throwaway), "{live:?}");
        assert!(copy.is_some_and(is_throwaway), "{copy:?}");
        assert_ne!(live, copy);
        assert_eq!(database_name(TOML, "OTHER"), None);
    }

    #[test]
    fn lists_names_with_their_ids() {
        let json = r#"[{"uuid":"u1","name":"a"},{"uuid":"u2","name":"b"}]"#;
        assert_eq!(
            listed(json),
            Some(vec![("a".into(), "u1".into()), ("b".into(), "u2".into())])
        );
        assert_eq!(listed("oops"), None);
        assert_eq!(listed(r#"[{"name":"a"}]"#), None, "an entry with no ID");
    }
}
