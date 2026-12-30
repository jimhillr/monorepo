//! Keeps a link's query, such as `?practice=b,c&tech=Freeform` (SPRK-008,
//! SPRK-009), in the address bar. Dioxus 0.7's router replaces the address
//! with the route it parsed when the two differ, and Blue Eel's routes have
//! no query, so a reload or a bookmarked practice link lost its letters.
//! This history hands the router the path alone, so it finds nothing to
//! replace; going to another page still drops the query, as it always did.

use dioxus::history::History;
use std::rc::Rc;
use std::sync::Arc;

/// Whether this load of the app came back from a sign-in, whose answer is
/// still in the address (`session.boot` in `device.js` takes it out).
#[derive(Clone, Copy)]
pub struct CameBack(pub bool);

impl CameBack {
    /// From the whole address the app was opened at, such as
    /// `/?code=...&state=...`. `public/assets/first-paint.js` asks the same.
    #[must_use]
    pub fn read(route: &str) -> CameBack {
        let query = route.split('#').next().and_then(|r| r.split_once('?'));
        let has = |name: &str| {
            query.is_some_and(|(_, q)| q.split('&').any(|p| p.split('=').next() == Some(name)))
        };
        CameBack(has("state") && (has("code") || has("error")))
    }
}

/// The renderer's own history, with the query and fragment hidden from the
/// router.
pub struct QueryKeeping(pub Rc<dyn History>);

/// `route` without its query or fragment: `/letter?practice=b` is `/letter`.
/// Help keeps its fragment, the section to open (`/help#blue-eel-getting-help`,
/// `src/pages/help.rs`), and Agent access the code in an agent's approve
/// link (`src/experts/agents.rs`), since their routes read it.
pub fn without_query(route: &str) -> String {
    let (rest, fragment) = route
        .split_once('#')
        .map_or((route, None), |(r, f)| (r, Some(f)));
    let path = match rest.split('?').next() {
        Some(path) if !path.is_empty() => path,
        _ => "/",
    };
    match fragment {
        Some(kept) if matches!(path, "/help" | "/agent-access") => format!("{path}#{kept}"),
        _ => path.to_string(),
    }
}

impl History for QueryKeeping {
    fn current_route(&self) -> String {
        without_query(&self.0.current_route())
    }
    fn current_prefix(&self) -> Option<String> {
        self.0.current_prefix()
    }
    fn can_go_back(&self) -> bool {
        self.0.can_go_back()
    }
    fn go_back(&self) {
        self.0.go_back();
    }
    fn can_go_forward(&self) -> bool {
        self.0.can_go_forward()
    }
    fn go_forward(&self) {
        self.0.go_forward();
    }
    fn push(&self, route: String) {
        self.0.push(route);
    }
    fn replace(&self, path: String) {
        self.0.replace(path);
    }
    fn external(&self, url: String) -> bool {
        self.0.external(url)
    }
    fn updater(&self, callback: Arc<dyn Fn() + Send + Sync>) {
        self.0.updater(callback);
    }
    fn include_prevent_default(&self) -> bool {
        self.0.include_prevent_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::history::MemoryHistory;

    #[test]
    fn a_sign_ins_answer_in_the_address_is_known() {
        for back in ["/?code=c&state=s", "/?state=s&error=access_denied"] {
            assert!(CameBack::read(back).0, "{back}");
        }
        for other in [
            "/",
            "/?practice=b,c",
            "/?state=s",
            "/?code=c",
            "/?practice=code&state=s",
            "/#code=c&state=s",
        ] {
            assert!(!CameBack::read(other).0, "{other}");
        }
    }

    #[test]
    fn the_router_sees_the_path_alone() {
        assert_eq!(without_query("/letter?practice=b&tech=Freeform"), "/letter");
        assert_eq!(without_query("/word#top"), "/word");
        assert_eq!(without_query("/?practice=b"), "/");
        assert_eq!(without_query("/capital"), "/capital");
        assert_eq!(
            without_query("/help#blue-eel-getting-help"),
            "/help#blue-eel-getting-help"
        );
        assert_eq!(
            without_query("/help?x=1#getting-help"),
            "/help#getting-help"
        );
        assert_eq!(
            without_query("/agent-access#K7QF-92MP"),
            "/agent-access#K7QF-92MP"
        );
    }

    #[test]
    fn the_address_keeps_its_query_until_the_learner_moves_on() {
        let inner: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path(
            "/letter?practice=b&tech=Freeform",
        ));
        let history = QueryKeeping(inner.clone());
        assert_eq!(history.current_route(), "/letter");
        assert_eq!(inner.current_route(), "/letter?practice=b&tech=Freeform");
        history.push("/word".to_string());
        assert_eq!(history.current_route(), "/word");
        assert!(history.can_go_back());
        history.go_back();
        assert_eq!(inner.current_route(), "/letter?practice=b&tech=Freeform");
    }
}
