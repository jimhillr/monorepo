//! Planes and kinds: two of the facets every project has
//! (`standards/docs/planes.md`).

use crate::concept::concept;

concept! {
    /// Who a project serves and who depends on it. Every project is in
    /// exactly one plane (`plane` in its own `docs/project.toml`, which the
    /// merge gate reads from main; `[planes.*]` in `standards/reviewers.toml`
    /// sets each plane's protection).
    Plane, "Who a project serves and who depends on it; every project is in exactly one." {
        Dev = "dev": "How we build, check, deploy and guard software (forge, gate, deploy, pane, chores, standards). Strict review.",
        Shared = "shared": "What many products reuse: libraries first, a service only for a good engineering reason.",
        Product = "product": "Each product, run as its own company.",
    }
}

impl Plane {
    /// Whether a service in this plane may call a service in `callee`.
    /// Dev-plane services are never called by shared-plane or product-plane
    /// services (planes.md).
    #[must_use]
    pub fn may_call(self, callee: Self) -> bool {
        callee != Self::Dev || self == Self::Dev
    }
}

concept! {
    /// What a project, or a part of one, is, separate from its plane
    /// (`kind` in `docs/project.toml`).
    Kind, "What a project, or a part of one, is, separate from its plane." {
        App = "app": "A UI a person opens: a web or mobile app.",
        Service = "service": "Something running: a Worker API, a scheduled job.",
        Library = "library": "Code others import.",
        Tooling = "tooling": "Run by hand or by CI, such as chores. Never \"tool\".",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Concept;

    #[test]
    fn nothing_outside_the_dev_plane_calls_into_it() {
        assert!(Plane::Dev.may_call(Plane::Dev));
        assert!(!Plane::Shared.may_call(Plane::Dev));
        assert!(!Plane::Product.may_call(Plane::Dev));
        assert!(Plane::Product.may_call(Plane::Shared));
    }

    #[test]
    fn unknown_kind_lists_the_valid_ones() {
        let err = Kind::parse("tool").unwrap_err();
        assert_eq!(
            err.to_string(),
            "unknown kind `tool`; expected one of: app, service, library, tooling"
        );
    }
}
