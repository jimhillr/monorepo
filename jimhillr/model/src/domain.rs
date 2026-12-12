//! Domains (areas of responsibility) and review domains (what a change
//! needs approval for), jimhillr decision 0001 points 5 and 6.

use crate::concept::concept;

concept! {
    /// An area of responsibility, with its owners, its rules and its docs
    /// in the project that owns it (glossary "Domain"). Not a DNS domain.
    Domain, "An area of responsibility with its own owners, rules and docs; never a DNS name." {
        Build = "build": "From a branch to a merge: CI, merge checks and the merge gate, on each forge.",
        Review = "review": "Who approves what: review roles, approvals and the reviewer account (decision 0019).",
        Deploy = "deploy": "From the merge until the change is live and verified, and rolling it back.",
        Operate = "operate": "Everything after deploy: logs, monitoring, alerts, paging and incidents.",
        Reliability = "reliability": "Uptime targets, vendor seats, failure domains, backups and drills.",
        Performance = "performance": "Speed budgets and load tests for what we ship.",
        Risk = "risk": "Protecting end users: privacy, their data, security, CVEs and the bug bounty. A threat is one item inside it.",
        Secrets = "secrets": "Where secrets live, who mints and rotates them, and where jobs that need them may run.",
        Iam = "iam": "Who and what may do what: the scopes, roles and Access policies of every token and account, their approval gate in pane and their regular reviews.",
        Infra = "infra": "Vendor settings written as code, with plans, applies, guards and drift checks.",
        Cost = "cost": "What we spend and earn: free tiers, budgets, the financial ledger and royalties.",
        Requirements = "requirements": "What each project must do, and the evals that prove it in production.",
        Quality = "quality": "A maintainable code base: lints, complexity limits, coverage and the ratchet.",
        Docs = "docs": "User docs, standards, decisions, plans and runbooks, and where each one lives.",
        Data = "data": "The data our products and tools keep: tenant-scoped tables, exports and feedback data.",
        Work = "work": "Issue files, human tasks, and the threads and PRs that work them.",
        Genai = "genai": "Agent orchestration, multi-vendor agent rules, thread budgets, usage ceilings and skills.",
    }
}

impl Domain {
    /// The project folder that owns the domain's docs and rules.
    #[must_use]
    pub fn owner(self) -> &'static str {
        match self {
            Self::Build | Self::Review => "forge",
            Self::Deploy => "deploy",
            Self::Operate => "operate",
            Self::Reliability => "reliability",
            Self::Performance => "performance",
            Self::Risk => "risk",
            Self::Secrets => "secrets",
            Self::Iam => "iam",
            Self::Infra => "infra",
            Self::Cost => "cost",
            Self::Requirements => "evals",
            Self::Quality | Self::Docs | Self::Data => "standards",
            Self::Work => "issues",
            Self::Genai => "genai",
        }
    }

    /// Whether pane shows a scorecard for the domain (pane's nine areas,
    /// accepted by Jim on 2026-11-29, named as domains).
    #[must_use]
    pub fn has_scorecard(self) -> bool {
        matches!(
            self,
            Self::Build
                | Self::Quality
                | Self::Risk
                | Self::Review
                | Self::Infra
                | Self::Data
                | Self::Requirements
                | Self::Cost
                | Self::Work
        )
    }
}

concept! {
    /// What a change needs approval for: each has a `<id>-reviewer` role
    /// (decision 0019, `standards/reviewers.toml`).
    ReviewDomain, "What a change needs approval for; each has a `<id>-reviewer` role." {
        Change = "change": "Any file in a project. Named per plane in decision 0019.",
        Requirements = "requirements": "A `docs/requirements.md` changes.",
        Cost = "cost": "The `cost-changed` tag or the `cost` label.",
        Risk = "risk": "Something that protects end users changes (was `threat`).",
        Quality = "quality": "A quality baseline goes up or a limit is loosened (decision 0015).",
        Credential = "credential": "Infra code that creates a credential (the `credential-change` label).",
        Minting = "minting": "Something that can mint other credentials, or who approves what.",
        Docs = "docs": "Every changed file is docs, plans included (the `docs-only` tag).",
        Performance = "performance": "A speed budget is loosened (performance rules).",
    }
}

impl ReviewDomain {
    /// The approval role, such as `cost-reviewer`.
    #[must_use]
    pub fn role(self) -> String {
        format!("{}-reviewer", crate::Concept::id(self))
    }

    /// The domain this review belongs to.
    #[must_use]
    pub fn domain(self) -> Domain {
        match self {
            Self::Change => Domain::Review,
            Self::Requirements => Domain::Requirements,
            Self::Cost => Domain::Cost,
            Self::Risk => Domain::Risk,
            Self::Quality => Domain::Quality,
            Self::Credential | Self::Minting => Domain::Secrets,
            Self::Docs => Domain::Docs,
            Self::Performance => Domain::Performance,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Concept;

    #[test]
    fn pane_has_nine_scorecards() {
        let ids: Vec<_> = Domain::all()
            .iter()
            .filter(|d| d.has_scorecard())
            .map(|d| d.id())
            .collect();
        assert_eq!(
            ids,
            [
                "build",
                "review",
                "risk",
                "infra",
                "cost",
                "requirements",
                "quality",
                "data",
                "work"
            ]
        );
    }

    #[test]
    fn review_roles_are_named_after_their_review_domain() {
        assert_eq!(ReviewDomain::Cost.role(), "cost-reviewer");
        assert_eq!(ReviewDomain::Minting.domain(), Domain::Secrets);
    }

    #[test]
    fn genai_domain_owner_and_scorecard() {
        assert_eq!(Domain::Genai.id(), "genai");
        assert_eq!(Domain::Genai.owner(), "genai");
        assert!(!Domain::Genai.has_scorecard());
    }

    #[test]
    fn iam_domain_owner_and_scorecard() {
        assert_eq!(Domain::Iam.id(), "iam");
        assert_eq!(Domain::Iam.owner(), "iam");
        assert!(!Domain::Iam.has_scorecard());
    }

    #[test]
    fn ids_round_trip_through_serde() {
        #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
        struct Row {
            domain: Domain,
        }
        let text = toml::to_string(&Row {
            domain: Domain::Risk,
        })
        .unwrap();
        assert_eq!(text.trim(), "domain = \"risk\"");
        assert_eq!(
            toml::from_str::<Row>(&text).unwrap(),
            Row {
                domain: Domain::Risk
            }
        );
        assert!(toml::from_str::<Row>("domain = \"threats\"").is_err());
    }
}
