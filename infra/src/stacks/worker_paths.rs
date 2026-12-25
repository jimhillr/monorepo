//! Workers routes that send one path of a Pages host to a Worker, while
//! Pages keeps serving the rest of the host. For a product whose pages are
//! on Pages and whose forms must post to the page's own origin (standards
//! decision 0020 point 6). A host whose every request goes to a Worker is a
//! `Target::WorkerRoute` in `zones.rs` instead.

use super::zones::{Zone, worker_service};
use crate::tfschema::cloudflare::BuildWorkersRoute;

/// One path of a host, served by a Worker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerPath {
    /// The host's label in the zone (see `zones.rs`).
    pub label: &'static str,
    /// The path's prefix, from `/` to `/`: `/api/` sends `/api/*`.
    pub prefix: &'static str,
    /// The Worker, as `Target::Worker` names it.
    pub worker: &'static str,
}

/// The Worker paths of each zone, by the zone's name.
pub fn worker_paths(zone: &str) -> &'static [WorkerPath] {
    match zone {
        // Bear Down's feedback and A/B exposures (user feedback phase 7),
        // answered by its live Worker (bear_down/live/src/fans.rs).
        "jimhillr.com" => &[WorkerPath {
            label: "bear-down",
            prefix: "/api/",
            worker: "jhr-sv-p1-q190wfq5",
        }],
        _ => &[],
    }
}

/// Add the zone's Worker path routes.
pub fn add(stack: &mut terrars::Stack, zone: &Zone) {
    for path in worker_paths(zone.name) {
        BuildWorkersRoute {
            tf_id: format!(
                "path_{}_{}{}",
                zone.tf_name(),
                path.label.replace(['-', '.'], "_"),
                path.prefix.trim_end_matches('/').replace(['/', '-'], "_")
            ),
            pattern: format!("{}{}*", zone.fqdn(path.label), path.prefix).into(),
            zone_id: zone.id.into(),
        }
        .build(stack)
        .set_script(worker_service(path.worker))
        .set_prevent_destroy(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::zones::{Target, zones};

    #[test]
    fn each_path_is_on_a_pages_host_and_a_worker_the_zone_serves() {
        for zone in zones() {
            for path in worker_paths(zone.name) {
                assert!(
                    zone.hosts
                        .iter()
                        .any(|h| h.label == path.label && matches!(h.target, Target::Pages(_))),
                    "{} isn't a Pages host of {}",
                    path.label,
                    zone.name
                );
                assert!(
                    zone.hosts
                        .iter()
                        .any(|h| h.target == Target::Worker(path.worker)),
                    "no host of {} serves the Worker {}",
                    zone.name,
                    path.worker
                );
                assert!(path.prefix.len() > 2, "a whole host is Target::WorkerRoute");
                assert!(path.prefix.starts_with('/') && path.prefix.ends_with('/'));
            }
        }
    }

    #[test]
    fn bear_down_sends_only_its_api_paths_to_its_worker() -> anyhow::Result<()> {
        let synth = crate::stacks::cloudflare::synth(&[], &[])?;
        let routes = &synth.json["resource"]["cloudflare_workers_route"];
        let route = &routes["path_jimhillr_com_bear_down_api"];
        assert_eq!(route["pattern"], "bear-down.jimhillr.com/api/*");
        assert_eq!(route["script"], "jhr-sv-p1-q190wfq5");
        Ok(())
    }
}
