//! The paths that say how the Worker is, which anyone can read. They say
//! what was deployed and whether it works, and never why not.

use serde_json::json;

/// What the deploy says about itself (`[vars]`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deployed {
    pub commit: String,
    pub at: String,
}

/// A health path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    /// The Worker runs.
    Live,
    /// It can also read its database.
    Ready,
    /// What it is.
    Info,
}

/// The probe at `path`, if it is one.
#[must_use]
pub fn probe(path: &str) -> Option<Probe> {
    match path {
        "/livez" => Some(Probe::Live),
        "/readyz" | "/startupz" | "/healthz" => Some(Probe::Ready),
        "/infoz" => Some(Probe::Info),
        _ => None,
    }
}

/// The status and body for `probe`, given whether the database answered.
#[must_use]
pub fn answer(probe: Probe, database: bool, deployed: &Deployed) -> (u16, String) {
    let ok = database || probe == Probe::Live;
    let status = if ok || probe == Probe::Info { 200 } else { 503 };
    let mut body = json!({ "status": if ok { "ok" } else { "degraded" } });
    if probe == Probe::Info {
        body["project"] = "cued".into();
        body["commit"] = deployed.commit.as_str().into();
        body["deployed_at"] = deployed.at.as_str().into();
    }
    (status, body.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_readiness_fails_without_the_database() {
        let deployed = Deployed {
            commit: "abc".into(),
            at: "2026-12-31T00:00:00Z".into(),
        };
        let status =
            |path: &str, database| probe(path).map(|probe| answer(probe, database, &deployed).0);
        assert_eq!(status("/livez", false), Some(200));
        for path in ["/readyz", "/startupz", "/healthz"] {
            assert_eq!(status(path, true), Some(200), "{path}");
            assert_eq!(status(path, false), Some(503), "{path}");
        }
        let (code, body) = answer(Probe::Info, false, &deployed);
        assert_eq!(code, 200);
        assert!(body.contains(r#""commit":"abc""#) && body.contains("degraded"));
        assert_eq!(probe("/api/watchlist"), None);
    }
}
