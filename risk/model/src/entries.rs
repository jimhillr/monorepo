//! A project's risk model as text: `docs/threat.toml` plus one file per
//! entry in `docs/risks/`, so two changes that each add an entry don't edit
//! the same lines. An ID or name listed twice, in either place, is THR-015.
//! The format is in `standards/docs/security.md` ("One file per entry").

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::{
    Access, Code, Data, Endpoint, Finding, Surface, THREAT_FILE, Threat, ThreatFile,
    parse_threat_file,
};

/// Where a project keeps the entries that have their own file.
pub const RISKS_DIR: &str = "docs/risks";

/// One file under [`RISKS_DIR`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryText {
    /// Relative to [`RISKS_DIR`], such as `surfaces/api.toml`.
    pub name: String,
    pub text: String,
}

/// A project's whole risk model, unparsed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModelText {
    /// `docs/threat.toml`, or `None` when there is none.
    pub main: Option<String>,
    pub entries: Vec<EntryText>,
}

/// One endpoint in its own file: an [`Endpoint`] that names its surface.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EndpointEntry {
    surface: String,
    path: String,
    #[serde(default)]
    methods: Vec<String>,
    #[serde(default)]
    access: Option<Access>,
    #[serde(default)]
    data: Option<Data>,
    #[serde(default)]
    notes: Option<String>,
}

/// What a file under [`RISKS_DIR`] holds, by where it is.
enum Entry<'a> {
    /// `<ID>.toml`, with the ID.
    Threat(&'a str),
    /// `surfaces/<slug>.toml`.
    Surface,
    /// `endpoints/<slug>.toml`.
    Endpoint,
}

fn entry_kind(name: &str) -> Option<Entry<'_>> {
    let stem = name.strip_suffix(".toml").filter(|s| !s.is_empty())?;
    match stem.split_once('/') {
        None => Some(Entry::Threat(stem)),
        Some(("surfaces", slug)) if !slug.contains('/') => Some(Entry::Surface),
        Some(("endpoints", slug)) if !slug.contains('/') => Some(Entry::Endpoint),
        Some(_) => None,
    }
}

/// Whether a repo-relative path is part of a project's risk model:
/// `<project>/docs/threat.toml`, or a TOML file in `<project>/docs/risks/`.
/// Keep in step with `is_threat_file` in `chores/src/badges.rs`.
#[must_use]
pub fn is_model_file(path: &str) -> bool {
    let Some((project, rest)) = path.split_once('/') else {
        return false;
    };
    let entry = rest
        .strip_prefix(RISKS_DIR)
        .is_some_and(|r| r.starts_with('/') && r.ends_with(".toml"));
    !project.is_empty() && (rest == THREAT_FILE || entry)
}

fn parse<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, String> {
    toml::from_str(text).map_err(|e| e.message().trim().to_string())
}

/// Whether two endpoints of one surface answer the same request. No
/// methods means any.
fn same_route(a: &Endpoint, b: &Endpoint) -> bool {
    a.path == b.path
        && (a.methods.is_empty()
            || b.methods.is_empty()
            || a.methods.iter().any(|m| b.methods.contains(m)))
}

/// Builds the model, remembering which file each entry came from.
struct Assembly<'a> {
    project: &'a str,
    file: ThreatFile,
    findings: Vec<Finding>,
    /// Surface name to file.
    surfaces: BTreeMap<String, String>,
}

impl Assembly<'_> {
    fn add(&mut self, entry: &EntryText, code: Code, message: String) {
        self.findings.push(Finding {
            code,
            path: format!("{}/{RISKS_DIR}/{}", self.project, entry.name),
            message,
        });
    }

    fn surface(&mut self, entry: &EntryText) -> Result<(), String> {
        let surface: Surface = parse(&entry.text)?;
        if let Some(other) = self.surfaces.get(&surface.name) {
            let message = format!("surface `{}` is also in {other}", surface.name);
            self.add(entry, Code::Thr015, message);
            return Ok(());
        }
        self.surfaces.insert(
            surface.name.clone(),
            format!("{}/{RISKS_DIR}/{}", self.project, entry.name),
        );
        self.file.surface.push(surface);
        Ok(())
    }

    fn endpoint(&mut self, entry: &EntryText) -> Result<(), String> {
        let e: EndpointEntry = parse(&entry.text)?;
        let endpoint = Endpoint {
            path: e.path,
            methods: e.methods,
            access: e.access,
            data: e.data,
            notes: e.notes,
        };
        let surface = self.file.surface.iter_mut().find(|s| s.name == e.surface);
        let Some(surface) = surface else {
            return Err(format!(
                "endpoint `{}` is on surface `{}`, which the risk model doesn't list",
                endpoint.path, e.surface
            ));
        };
        if surface.endpoint.iter().any(|o| same_route(o, &endpoint)) {
            let message = format!(
                "endpoint `{}` of surface `{}` is listed twice",
                endpoint.path, e.surface
            );
            self.add(entry, Code::Thr015, message);
        } else {
            surface.endpoint.push(endpoint);
        }
        Ok(())
    }

    fn threat(&mut self, entry: &EntryText, id: &str) -> Result<(), String> {
        let threat: Threat = parse(&entry.text)?;
        if threat.id != id {
            return Err(format!(
                "id `{}` doesn't match the file name; name the file `{}.toml`",
                threat.id, threat.id
            ));
        }
        // File names are IDs, so only threat.toml can hold the other one.
        if self.file.threat.iter().any(|t| t.id == id) {
            let message = format!(
                "threat id `{id}` is also in {}/{THREAT_FILE}; take the next free ID",
                self.project
            );
            self.add(entry, Code::Thr015, message);
        } else {
            self.file.threat.push(threat);
        }
        Ok(())
    }
}

impl ModelText {
    /// A model with only a `docs/threat.toml`.
    #[must_use]
    pub fn from_main(text: &str) -> Self {
        Self {
            main: Some(text.to_string()),
            entries: Vec::new(),
        }
    }

    /// The whole model, and what is wrong with its files. `None` when
    /// `docs/threat.toml` is missing (THR-001) or doesn't parse (THR-002).
    /// A bad entry is a finding and is left out, so the rest still counts.
    #[must_use]
    pub fn parse(&self, project: &str) -> (Option<ThreatFile>, Vec<Finding>) {
        let main = |code, message| {
            let path = format!("{project}/{THREAT_FILE}");
            let finding = Finding {
                code,
                path,
                message,
            };
            (None, vec![finding])
        };
        let Some(text) = &self.main else {
            return main(
                Code::Thr001,
                "no threat model; write one (format in standards/docs/security.md)".into(),
            );
        };
        let file = match parse_threat_file(text) {
            Ok(file) => file,
            Err(e) => return main(Code::Thr002, e),
        };
        let surfaces = file
            .surface
            .iter()
            .map(|s| (s.name.clone(), format!("{project}/{THREAT_FILE}")))
            .collect();
        let mut out = Assembly {
            project,
            file,
            findings: Vec::new(),
            surfaces,
        };
        // Endpoints last: the surface one names may have its own file.
        let mut entries: Vec<&EntryText> = self.entries.iter().collect();
        entries.sort_by_key(|e| (e.name.starts_with("endpoints/"), e.name.as_str()));
        for entry in entries {
            let result = match entry_kind(&entry.name) {
                Some(Entry::Threat(id)) => out.threat(entry, id),
                Some(Entry::Surface) => out.surface(entry),
                Some(Entry::Endpoint) => out.endpoint(entry),
                None => Err(format!(
                    "not a risk model file; use {RISKS_DIR}/<ID>.toml, {RISKS_DIR}/surfaces/<name>.toml or {RISKS_DIR}/endpoints/<name>.toml"
                )),
            };
            if let Err(message) = result {
                out.add(entry, Code::Thr002, message);
            }
        }
        (Some(out.file), out.findings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: &str = "reviewed = \"2026-12-23\"\nsummary = \"x\"\n\
        [[surface]]\nname = \"api\"\nkind = \"worker\"\naccess = \"auth0\"\ndata = \"personal\"\n\
        [[surface.endpoint]]\npath = \"/a\"\nmethods = [\"GET\"]\n\
        [[threat]]\nid = \"APP-T1\"\nstride = \"tampering\"\nwhat = \"x\"\nmitigation = \"y\"\n";

    fn threat(id: &str) -> String {
        format!("id = \"{id}\"\nstride = \"spoofing\"\nwhat = \"x\"\nmitigation = \"y\"\n")
    }

    fn run(entries: &[(&str, &str)]) -> (ThreatFile, Vec<(&'static str, String, String)>) {
        let mut model = ModelText::from_main(MAIN);
        for (name, text) in entries {
            model.entries.push(EntryText {
                name: (*name).to_string(),
                text: (*text).to_string(),
            });
        }
        let (file, findings) = model.parse("app");
        let findings = findings
            .into_iter()
            .map(|f| (f.code.as_str(), f.path, f.message))
            .collect();
        (file.expect("main parses"), findings)
    }

    #[test]
    fn test_entries_join_the_main_file() {
        let site = "name = \"site\"\nkind = \"pages\"\naccess = \"public\"\ndata = \"public\"\npreviews = \"public\"\n[[endpoint]]\npath = \"/\"\n";
        let (file, findings) = run(&[
            // On a surface that has its own file, listed before it.
            (
                "endpoints/site-b.toml",
                "surface = \"site\"\npath = \"/b\"\n",
            ),
            (
                "endpoints/api-b.toml",
                "surface = \"api\"\npath = \"/b\"\ndata = \"public\"\n",
            ),
            ("surfaces/site.toml", site),
            ("APP-T2.toml", &threat("APP-T2")),
        ]);
        assert_eq!(findings, []);
        let ids: Vec<&str> = file.threat.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["APP-T1", "APP-T2"]);
        let routes: Vec<(&str, usize)> = file
            .surface
            .iter()
            .map(|s| (s.name.as_str(), s.endpoint.len()))
            .collect();
        assert_eq!(routes, [("api", 2), ("site", 2)]);
    }

    #[test]
    fn test_thr015_the_same_id_in_both_places() {
        let api = "name = \"api\"\nkind = \"api\"\naccess = \"none\"\ndata = \"public\"\n";
        let web = "name = \"web\"\nkind = \"api\"\naccess = \"none\"\ndata = \"public\"\n";
        let (file, findings) = run(&[
            ("APP-T1.toml", &threat("APP-T1")),
            ("surfaces/api.toml", api),
            ("surfaces/web.toml", web),
            ("surfaces/web2.toml", web),
            ("endpoints/a.toml", "surface = \"api\"\npath = \"/a\"\n"),
        ]);
        let found: Vec<(&str, &str, &str)> = findings
            .iter()
            .map(|(c, p, m)| (*c, p.as_str(), m.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                (
                    "THR-015",
                    "app/docs/risks/APP-T1.toml",
                    "threat id `APP-T1` is also in app/docs/threat.toml; take the next free ID"
                ),
                (
                    "THR-015",
                    "app/docs/risks/surfaces/api.toml",
                    "surface `api` is also in app/docs/threat.toml"
                ),
                (
                    "THR-015",
                    "app/docs/risks/surfaces/web2.toml",
                    "surface `web` is also in app/docs/risks/surfaces/web.toml"
                ),
                (
                    "THR-015",
                    "app/docs/risks/endpoints/a.toml",
                    "endpoint `/a` of surface `api` is listed twice"
                ),
            ]
        );
        assert_eq!((file.threat.len(), file.surface.len()), (1, 2));
    }

    #[test]
    fn test_one_path_may_differ_by_method() {
        let post = "surface = \"api\"\npath = \"/a\"\nmethods = [\"POST\"]\n";
        assert_eq!(run(&[("endpoints/a.toml", post)]).1, []);
    }

    #[test]
    fn test_thr002_bad_entries() {
        for (name, text, want) in [
            ("APP-T3.toml", threat("APP-T2"), "doesn't match"),
            ("APP-T3.toml", "nope".to_string(), "expected"),
            (
                "APP-T3.toml",
                format!("{}color = 1\n", threat("APP-T3")),
                "unknown field",
            ),
            (
                "endpoints/x.toml",
                "surface = \"gone\"\npath = \"/x\"\n".to_string(),
                "doesn't list",
            ),
            ("other/x.toml", String::new(), "not a risk model file"),
            ("surfaces/a/b.toml", String::new(), "not a risk model file"),
        ] {
            let (file, findings) = run(&[(name, &text)]);
            assert_eq!(findings.len(), 1, "{name}");
            assert_eq!(findings[0].0, "THR-002", "{name}");
            assert!(findings[0].2.contains(want), "{name}: {}", findings[0].2);
            assert_eq!(file.threat.len(), 1, "{name}");
        }
    }

    #[test]
    fn test_entries_need_a_main_file() {
        let mut model = ModelText::default();
        assert_eq!(model.parse("app").1[0].code, Code::Thr001);
        model.main = Some("nope".into());
        let (file, findings) = model.parse("app");
        assert!(file.is_none());
        assert_eq!(findings[0].code, Code::Thr002);
    }

    #[test]
    fn test_model_files() {
        for p in [
            "app/docs/threat.toml",
            "app/docs/risks/APP-T1.toml",
            "app/docs/risks/surfaces/api.toml",
        ] {
            assert!(is_model_file(p), "{p}");
        }
        for p in [
            "docs/threat.toml",
            "app/web/docs/threat.toml",
            "app/docs/risks/README.md",
            "app/docs/risksy/a.toml",
            "app/docs/other.toml",
        ] {
            assert!(!is_model_file(p), "{p}");
        }
    }
}
