//! THR-010 and THR-011: each reachable Worker or API surface lists the
//! endpoints it answers, and no endpoint serves non-public data publicly
//! (security rule 1, one route at a time). The inventory that prints them
//! is in `surfaces.rs`.

use crate::{Access, Code, Data, Kind, ThreatFile};

/// The endpoint rules for one file, as `(code, message)` pairs.
pub fn check_endpoints(file: &ThreatFile) -> Vec<(Code, String)> {
    let mut out = Vec::new();
    for s in &file.surface {
        let served = matches!(s.kind, Kind::Worker | Kind::Api);
        if served && s.access != Access::None && s.endpoint.is_empty() {
            out.push((
                Code::Thr010,
                format!(
                    "surface `{}` lists no [[surface.endpoint]]; list every route it answers, with its methods, access and data",
                    s.name
                ),
            ));
        }
        for e in &s.endpoint {
            if !e.path.starts_with('/') {
                out.push((
                    Code::Thr002,
                    format!(
                        "surface `{}`: endpoint path `{}` must start with `/`",
                        s.name, e.path
                    ),
                ));
            }
            if e.access_in(s) == Access::Public && e.data_in(s) != Data::Public {
                out.push((
                    Code::Thr011,
                    format!(
                        "surface `{}`: endpoint `{}` serves {} data with access = \"public\"; put it behind a token, auth0 or cloudflare-access",
                        s.name,
                        e.path,
                        e.data_in(s).as_str()
                    ),
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_threat_file;

    fn codes(text: &str) -> Vec<Code> {
        let file = parse_threat_file(text).unwrap_or_else(|e| panic!("{e}"));
        check_endpoints(&file).into_iter().map(|(c, _)| c).collect()
    }

    const HEAD: &str = "reviewed = \"2026-12-09\"\nsummary = \"s\"\n";

    #[test]
    fn worker_without_endpoints_is_thr010() {
        let text = format!(
            "{HEAD}[[surface]]\nname = \"api\"\nkind = \"worker\"\naccess = \"token\"\ndata = \"private\"\n"
        );
        assert_eq!(codes(&text), vec![Code::Thr010]);
    }

    #[test]
    fn unreachable_or_pages_needs_no_endpoints() {
        let text = format!(
            "{HEAD}[[surface]]\nname = \"a\"\nkind = \"api\"\naccess = \"none\"\ndata = \"public\"\n\
             [[surface]]\nname = \"b\"\nkind = \"pages\"\naccess = \"public\"\ndata = \"public\"\npreviews = \"public\"\n"
        );
        assert_eq!(codes(&text), Vec::<Code>::new());
    }

    #[test]
    fn public_endpoint_with_private_data_is_thr011() {
        let text = format!(
            "{HEAD}[[surface]]\nname = \"api\"\nkind = \"worker\"\naccess = \"cloudflare-access\"\ndata = \"private\"\n\
             [[surface.endpoint]]\npath = \"/version.json\"\naccess = \"public\"\ndata = \"public\"\n\
             [[surface.endpoint]]\npath = \"/v1/state\"\nmethods = [\"GET\"]\naccess = \"public\"\n"
        );
        assert_eq!(codes(&text), vec![Code::Thr011]);
    }

    #[test]
    fn relative_path_is_thr002() {
        let text = format!(
            "{HEAD}[[surface]]\nname = \"api\"\nkind = \"api\"\naccess = \"token\"\ndata = \"private\"\n\
             [[surface.endpoint]]\npath = \"states\"\n"
        );
        assert_eq!(codes(&text), vec![Code::Thr002]);
    }
}
