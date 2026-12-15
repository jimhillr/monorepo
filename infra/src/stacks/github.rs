//! The `github` stack: this repository's own settings (decision 0007, phase
//! 2) and the rulesets that guard `main` (infra decision 0002).
//!
//! The repository already exists, so it is brought in with an `import` block
//! and every setting the provider would otherwise default is written out with
//! today's value. Code security (secret scanning with push protection,
//! Dependabot alerts and security updates) is what it adds.
//!
//! `main` is deny by default (infra decision 0002). Rulesets add up, and a
//! bypass only lets an actor past the ruleset that lists it, so each ruleset
//! carries its own doors, all from the one [`DOORS`] list:
//!
//! - `Main` restricts updates: nobody may push to, merge into or auto-merge
//!   into `main` except through a door. The only door is the `jimhillr-gate`
//!   App, which lands every change (forge decision 0007).
//! - `Main history` blocks deleting `main` and force pushes, with no doors at
//!   all: the gate only fast-forwards, so it never needs one.
//! - `CI` requires the `CI result` check from GitHub Actions. The gate pushes
//!   a commit that has no checks yet, so it goes through the same doors.
//!
//! The doors are written in code and applied exactly: a bypass someone adds by
//! hand is removed by the next apply, and a ruleset recreated by an apply
//! comes back with its doors (the 2026-12-08 `CI` ruleset stop). Guards
//! IAC-005 (no door outside [`DOORS`]) and IAC-006 (no ruleset that would
//! lock the gate out) check every plan.
//!
//! Every change here is a credential change (decision 0010), so it applies
//! only in `infra-credentials`, after Jim approves the run. Plans read with a
//! token from the read-only infra GitHub App (`GH_INFRA_READ_TOKEN`) and
//! applies use the infra GitHub App (`GH_INFRA_CREDENTIALS_TOKEN`); both are
//! minted per run by `actions/create-github-app-token` and reach the provider
//! as `GITHUB_TOKEN`, never through this code.
//!
//! The `production` environment, which holds the Cloudflare deploy token, is
//! limited to `main` here, so a run from any other branch can't read it.
//!
//! What it never manages (IAC-005): the `infra-credentials` environment. The
//! hand-made `Default` ruleset isn't managed either (provider 6.13.0 can't
//! express its `require_extra_approval_for_unattributed_changes` rule, so an
//! update would silently turn it off); once `Main` is live Jim retires it by
//! hand (`forge/docs/issues/human/github-gate-ruleset.md`).

use crate::declared::{DEFAULT_PATH, Declarations};
use crate::guard::{DOORS, Door};
use crate::synth::Synth;
use crate::tfschema::github::{
    BuildProviderGithub, BuildRepository, BuildRepository_SecurityAndAnalysis,
    BuildRepository_SecurityAndAnalysis_SecretScanning,
    BuildRepository_SecurityAndAnalysis_SecretScanningPushProtection,
    BuildRepositoryDependabotSecurityUpdates, BuildRepositoryEnvironment,
    BuildRepositoryEnvironment_DeploymentBranchPolicy, BuildRepositoryEnvironmentDeploymentPolicy,
    BuildRepositoryRuleset, BuildRepositoryRuleset_BypassActors, BuildRepositoryRuleset_Conditions,
    BuildRepositoryRuleset_Conditions_RefName, BuildRepositoryRuleset_Rules,
    BuildRepositoryRuleset_Rules_RequiredStatusChecks,
    BuildRepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck,
    BuildRepositoryVulnerabilityAlerts, RepositoryRuleset_BypassActors, RepositoryRuleset_Rules,
};
use std::path::Path;
use terrars::{BuildStack, PrimField, Referable};

/// The stack's name, which is also its directory under `out/`.
pub const NAME: &str = "github";

/// The repository's owner, set on the provider.
pub const OWNER: &str = "jimhillr";

/// The repository this stack manages. It is the GitHub name, which we
/// don't change; the resource addresses use [`TF_ID`] instead.
pub const REPOSITORY: &str = "monorepo";

/// The name in the repository's resource addresses, such as
/// `github_repository.jimhillr` (AGENTS.md: name things `jimhillr`).
pub const TF_ID: &str = "jimhillr";

/// The name those addresses had before, which `moved` blocks map to
/// [`TF_ID`] so nothing is recreated.
const OLD_TF_ID: &str = "monorepo";

/// The checks every PR into `main` must pass: `CI result` from PR CI
/// (`pull-request-ci.yml`). A PR with a red attention tag or a cost change
/// is held by the `human-review` label and the approval rule instead, not by
/// a required check (Jim, 2026-11-28: a pending status "shows CI as red").
pub const REQUIRED_CHECKS: [&str; 1] = ["CI result"];

/// The environment that holds the Cloudflare deploy token
/// (`CLOUDFLARE_API_TOKEN`), which only `main` may use, so a workflow run
/// from any other branch can't read it
/// (`standards/docs/runbooks/move-deploy-token-to-production.md`).
pub const PRODUCTION_ENVIRONMENT: &str = "production";

/// The only branch [`PRODUCTION_ENVIRONMENT`] may deploy from.
pub const PRODUCTION_BRANCH: &str = "main";

/// The GitHub Actions app's ID, so only a check from Actions counts.
pub const GITHUB_ACTIONS_APP_ID: f64 = 15368.0;

fn enabled<T>(build: impl FnOnce(PrimField<String>) -> T) -> Vec<T> {
    vec![build("enabled".into())]
}

/// Synthesize the stack.
pub fn synth() -> anyhow::Result<Synth> {
    let mut stack = BuildStack {}.build();
    stack.set_command("tofu");
    BuildProviderGithub {}.build(&mut stack).set_owner(OWNER);
    let mut synth = Synth::new(NAME);

    let security = BuildRepository_SecurityAndAnalysis {}
        .build()
        .set_secret_scanning(enabled(|status| {
            BuildRepository_SecurityAndAnalysis_SecretScanning { status }.build()
        }))
        .set_secret_scanning_push_protection(enabled(|status| {
            BuildRepository_SecurityAndAnalysis_SecretScanningPushProtection { status }.build()
        }));
    // Today's settings, as `GET /repos/jimhillr/monorepo` returned them on
    // 2026-11-27, written out so the import changes only code security.
    let repository = BuildRepository {
        tf_id: TF_ID.into(),
        name: REPOSITORY.into(),
    }
    .build(&mut stack)
    .set_description("Monorepo for all projects")
    .set_homepage_url("")
    .set_visibility("public")
    .set_has_issues(false)
    .set_has_projects(false)
    .set_has_wiki(false)
    .set_has_discussions(false)
    .set_is_template(false)
    .set_archived(false)
    .set_allow_merge_commit(false)
    .set_allow_rebase_merge(false)
    .set_allow_squash_merge(true)
    // Off: the merge gate is main's only writer (#1130 merged around it).
    .set_allow_auto_merge(false)
    .set_allow_update_branch(true)
    .set_delete_branch_on_merge(true)
    .set_squash_merge_commit_title("PR_TITLE")
    .set_squash_merge_commit_message("BLANK")
    .set_merge_commit_title("MERGE_MESSAGE")
    .set_merge_commit_message("PR_TITLE")
    .set_web_commit_signoff_required(false)
    .set_security_and_analysis(vec![security])
    // If anything ever tried to destroy it, archive instead of deleting.
    .set_archive_on_destroy(true)
    // Holds history and issues: never deleted by IaC (infra decision 0003).
    .set_prevent_destroy(true);
    synth.import(repository.extract_ref(), REPOSITORY);
    synth.moved(
        &format!("github_repository.{OLD_TF_ID}"),
        repository.extract_ref(),
    );

    let alerts = BuildRepositoryVulnerabilityAlerts {
        tf_id: TF_ID.into(),
        repository: REPOSITORY.into(),
    }
    .build(&mut stack)
    .set_enabled(true)
    .set_prevent_destroy(true);
    synth.moved(
        &format!("github_repository_vulnerability_alerts.{OLD_TF_ID}"),
        alerts.extract_ref(),
    );

    let updates = BuildRepositoryDependabotSecurityUpdates {
        tf_id: TF_ID.into(),
        enabled: true.into(),
        repository: REPOSITORY.into(),
    }
    .build(&mut stack)
    .set_prevent_destroy(true);
    synth.moved(
        &format!("github_repository_dependabot_security_updates.{OLD_TF_ID}"),
        updates.extract_ref(),
    );

    main_rulesets(&mut stack);
    production_environment(&mut stack, &mut synth);
    let declared = Declarations::load(Path::new(DEFAULT_PATH))?;
    for c in declared.project_deploys() {
        deploy_environment(&mut stack, &c.targets[0]);
    }

    synth.finish(&stack)
}

/// The `production` environment, limited to `main`. GitHub made it the first
/// time a deploy job named it, so it is imported. It has no reviewers or wait
/// timer: every push to main deploys, and the gate already holds what lands.
/// The branch policy is what matters: an environment secret is handed only
/// to a job whose run is on a branch the policy allows, so a branch's own
/// copy of a workflow can't read the deploy token. A run started from main
/// with another `ref` (a rollback or a break-glass deploy) still runs on
/// main, so it keeps the token and the `guard` job decides.
fn production_environment(stack: &mut terrars::Stack, synth: &mut Synth) {
    let environment = BuildRepositoryEnvironment {
        tf_id: PRODUCTION_ENVIRONMENT.into(),
        environment: PRODUCTION_ENVIRONMENT.into(),
        repository: REPOSITORY.into(),
    }
    .build(stack)
    .set_can_admins_bypass(false)
    .set_prevent_self_review(false)
    .set_wait_timer(0.0)
    .set_deployment_branch_policy(vec![
        BuildRepositoryEnvironment_DeploymentBranchPolicy {
            custom_branch_policies: true.into(),
            protected_branches: false.into(),
        }
        .build(),
    ])
    .set_prevent_destroy(true);
    synth.import(
        environment.extract_ref(),
        &format!("{REPOSITORY}:{PRODUCTION_ENVIRONMENT}"),
    );
    BuildRepositoryEnvironmentDeploymentPolicy {
        tf_id: format!("{PRODUCTION_ENVIRONMENT}_{PRODUCTION_BRANCH}"),
        environment: environment.environment().into(),
        repository: REPOSITORY.into(),
    }
    .build(stack)
    .set_branch_pattern(PRODUCTION_BRANCH)
    .set_prevent_destroy(true);
}

/// A project's own deploy environment (`deploy-<project>`, iam decision
/// 0002), which holds only that project's Cloudflare deploy token and,
/// like `production`, only `main` may use. GitHub hands a job just the
/// secrets of the environment it names, so one project's build never
/// holds another's token. New, so made here rather than imported.
fn deploy_environment(stack: &mut terrars::Stack, name: &str) {
    let tf_id = name.replace('-', "_");
    let environment = BuildRepositoryEnvironment {
        tf_id: tf_id.clone(),
        environment: name.into(),
        repository: REPOSITORY.into(),
    }
    .build(stack)
    .set_can_admins_bypass(false)
    .set_prevent_self_review(false)
    .set_wait_timer(0.0)
    .set_deployment_branch_policy(vec![
        BuildRepositoryEnvironment_DeploymentBranchPolicy {
            custom_branch_policies: true.into(),
            protected_branches: false.into(),
        }
        .build(),
    ]);
    BuildRepositoryEnvironmentDeploymentPolicy {
        tf_id: format!("{tf_id}_{PRODUCTION_BRANCH}"),
        environment: environment.environment().into(),
        repository: REPOSITORY.into(),
    }
    .build(stack)
    .set_branch_pattern(PRODUCTION_BRANCH);
}

/// The bypass list every ruleset that can stop a push to `main` carries:
/// exactly [`DOORS`], nobody else (infra decision 0002).
fn doors() -> Vec<RepositoryRuleset_BypassActors> {
    DOORS
        .iter()
        .map(
            |Door {
                 actor_type,
                 actor_id,
                 bypass_mode,
                 ..
             }| {
                BuildRepositoryRuleset_BypassActors {
                    actor_type: (*actor_type).into(),
                    bypass_mode: (*bypass_mode).into(),
                }
                .build()
                .set_actor_id(*actor_id)
            },
        )
        .collect()
}

/// One active ruleset on the default branch with `rules` and exactly
/// `bypass` as its bypass list. Nothing is ignored: a bypass added by hand
/// is taken off by the next apply. `prevent_destroy` stops an accidental
/// replace (infra decision 0003).
fn main_ruleset(
    stack: &mut terrars::Stack,
    tf_id: &str,
    name: &str,
    rules: RepositoryRuleset_Rules,
    bypass: Vec<RepositoryRuleset_BypassActors>,
) {
    let ref_name = BuildRepositoryRuleset_Conditions_RefName {
        exclude: Vec::<PrimField<String>>::new().into(),
        include: vec![PrimField::from("~DEFAULT_BRANCH")].into(),
    }
    .build();
    BuildRepositoryRuleset {
        tf_id: tf_id.into(),
        enforcement: "active".into(),
        name: name.into(),
        repository: REPOSITORY.into(),
        target: "branch".into(),
    }
    .build(stack)
    .set_conditions(vec![
        BuildRepositoryRuleset_Conditions {}
            .build()
            .set_ref_name(vec![ref_name]),
    ])
    .set_rules(vec![rules])
    .set_bypass_actors(bypass)
    .set_prevent_destroy(true);
}

/// The three rulesets on `main` (infra decision 0002).
fn main_rulesets(stack: &mut terrars::Stack) {
    // Deny by default: only a door may update main, so the merge button,
    // auto-merge and every other push fail for everyone but the gate.
    main_ruleset(
        stack,
        "main",
        "Main",
        BuildRepositoryRuleset_Rules {}.build().set_update(true),
        doors(),
    );
    // No doors: the gate only fast-forwards and never deletes main, so
    // nobody, the gate included, may rewrite or delete it.
    main_ruleset(
        stack,
        "main_history",
        "Main history",
        BuildRepositoryRuleset_Rules {}
            .build()
            .set_deletion(true)
            .set_non_fast_forward(true),
        Vec::new(),
    );
    // The gate pushes each landing as a new commit with no checks yet, so it
    // goes through the doors; it won't land a pull request without a green
    // `CI result` on its head (2026-12-08: this ruleset came back with no
    // bypass and GitHub refused every landing).
    let checks: Vec<_> = REQUIRED_CHECKS
        .iter()
        .map(|context| {
            BuildRepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck {
                context: (*context).into(),
            }
            .build()
            .set_integration_id(GITHUB_ACTIONS_APP_ID)
        })
        .collect();
    let status_checks = BuildRepositoryRuleset_Rules_RequiredStatusChecks {}
        .build()
        // A PR need not be up to date with `main`, only green.
        .set_strict_required_status_checks_policy(false)
        .set_required_check(checks);
    main_ruleset(
        stack,
        "ci",
        "CI",
        BuildRepositoryRuleset_Rules {}
            .build()
            .set_required_status_checks(vec![status_checks]),
        doors(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_repository_is_imported_with_todays_settings() -> anyhow::Result<()> {
        let synth = synth()?;
        assert_eq!(
            synth.json["import"],
            json!([
                { "id": "monorepo", "to": "github_repository.jimhillr" },
                { "id": "monorepo:production", "to": "github_repository_environment.production" },
            ])
        );
        let repo = &synth.json["resource"]["github_repository"]["jimhillr"];
        assert_eq!(repo["name"], "monorepo");
        assert_eq!(repo["visibility"], "public");
        assert_eq!(repo["delete_branch_on_merge"], true);
        assert_eq!(repo["allow_squash_merge"], true);
        assert_eq!(repo["allow_merge_commit"], false);
        assert_eq!(repo["allow_rebase_merge"], false);
        assert_eq!(repo["allow_auto_merge"], false);
        assert_eq!(repo["has_issues"], false);
        assert_eq!(repo["archive_on_destroy"], true);
        assert_eq!(repo["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    #[test]
    fn the_old_monorepo_addresses_move_to_jimhillr() -> anyhow::Result<()> {
        let synth = synth()?;
        assert_eq!(
            synth.json["moved"],
            json!([
                {
                    "from": "github_repository.monorepo",
                    "to": "github_repository.jimhillr"
                },
                {
                    "from": "github_repository_vulnerability_alerts.monorepo",
                    "to": "github_repository_vulnerability_alerts.jimhillr"
                },
                {
                    "from": "github_repository_dependabot_security_updates.monorepo",
                    "to": "github_repository_dependabot_security_updates.jimhillr"
                }
            ])
        );
        Ok(())
    }

    #[test]
    fn secret_scanning_and_push_protection_are_on() -> anyhow::Result<()> {
        let synth = synth()?;
        let security =
            &synth.json["resource"]["github_repository"]["jimhillr"]["security_and_analysis"][0];
        assert_eq!(security["secret_scanning"][0]["status"], "enabled");
        assert_eq!(
            security["secret_scanning_push_protection"][0]["status"],
            "enabled"
        );
        // A public repo always has advanced security; the API refuses it.
        assert!(security["advanced_security"].is_null());
        Ok(())
    }

    #[test]
    fn dependabot_alerts_and_security_updates_are_on() -> anyhow::Result<()> {
        let synth = synth()?;
        let resources = &synth.json["resource"];
        let alerts = &resources["github_repository_vulnerability_alerts"]["jimhillr"];
        assert_eq!(alerts["enabled"], true);
        assert_eq!(alerts["repository"], "monorepo");
        let updates = &resources["github_repository_dependabot_security_updates"]["jimhillr"];
        assert_eq!(updates["enabled"], true);
        assert_eq!(updates["lifecycle"]["prevent_destroy"], true);
        Ok(())
    }

    #[test]
    fn main_requires_ci_result_and_jim_review_from_actions() -> anyhow::Result<()> {
        let synth = synth()?;
        let ruleset = &synth.json["resource"]["github_repository_ruleset"]["ci"];
        assert_eq!(ruleset["name"], "CI");
        assert_eq!(ruleset["enforcement"], "active");
        assert_eq!(ruleset["target"], "branch");
        assert_eq!(
            ruleset["conditions"][0]["ref_name"][0]["include"],
            json!(["~DEFAULT_BRANCH"])
        );
        let checks = &ruleset["rules"][0]["required_status_checks"][0];
        assert_eq!(
            checks["required_check"],
            json!([
                { "context": "CI result", "integration_id": 15368.0 }
            ])
        );
        assert_eq!(checks["strict_required_status_checks_policy"], false);
        Ok(())
    }

    #[test]
    fn main_has_exactly_three_rulesets_and_default_is_not_managed() -> anyhow::Result<()> {
        let synth = synth()?;
        let rulesets = synth.json["resource"]["github_repository_ruleset"]
            .as_object()
            .map(|m| m.keys().cloned().collect::<Vec<_>>());
        assert_eq!(
            rulesets,
            Some(vec!["ci".into(), "main".into(), "main_history".into()])
        );
        Ok(())
    }

    #[test]
    fn main_is_deny_by_default_with_only_the_gate_as_a_door() -> anyhow::Result<()> {
        let synth = synth()?;
        let ruleset = &synth.json["resource"]["github_repository_ruleset"]["main"];
        assert_eq!(ruleset["name"], "Main");
        assert_eq!(ruleset["enforcement"], "active");
        assert_eq!(
            ruleset["conditions"][0]["ref_name"][0]["include"],
            json!(["~DEFAULT_BRANCH"])
        );
        assert_eq!(ruleset["rules"][0]["update"], true);
        assert_eq!(
            ruleset["bypass_actors"],
            json!([{ "actor_id": 5_981_137.0, "actor_type": "Integration", "bypass_mode": "always" }])
        );
        Ok(())
    }

    #[test]
    fn nobody_may_rewrite_or_delete_main() -> anyhow::Result<()> {
        let synth = synth()?;
        let ruleset = &synth.json["resource"]["github_repository_ruleset"]["main_history"];
        assert_eq!(ruleset["name"], "Main history");
        assert_eq!(ruleset["rules"][0]["deletion"], true);
        assert_eq!(ruleset["rules"][0]["non_fast_forward"], true);
        assert_eq!(ruleset["bypass_actors"], json!([]));
        Ok(())
    }

    #[test]
    fn every_ruleset_carries_its_doors_and_nothing_is_ignored() -> anyhow::Result<()> {
        let synth = synth()?;
        let rulesets = synth.json["resource"]["github_repository_ruleset"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        for (name, ruleset) in &rulesets {
            assert!(
                ruleset["lifecycle"]["ignore_changes"].is_null(),
                "{name} must not ignore its bypass list"
            );
            assert_eq!(ruleset["lifecycle"]["prevent_destroy"], true, "{name}");
        }
        assert_eq!(
            rulesets["ci"]["bypass_actors"],
            rulesets["main"]["bypass_actors"]
        );
        Ok(())
    }

    #[test]
    fn the_synthesized_rulesets_pass_the_ruleset_guards() -> anyhow::Result<()> {
        // Each ruleset as a plan would create it, through IAC-005 and IAC-006.
        let synth = synth()?;
        let rulesets = synth.json["resource"]["github_repository_ruleset"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        let changes: Vec<_> = rulesets
            .iter()
            // terrars writes an empty `dynamic` block, which no plan has.
            .map(|(name, after)| {
                let mut after = after.clone();
                if let Some(rules) = after["rules"][0].as_object_mut() {
                    rules.remove("dynamic");
                }
                json!({
                    "address": format!("github_repository_ruleset.{name}"),
                    "mode": "managed",
                    "type": "github_repository_ruleset",
                    "change": { "actions": ["create"], "before": null, "after": after },
                })
            })
            .collect();
        let findings = crate::guard::ruleset_findings(&json!({ "resource_changes": changes }));
        assert!(findings.is_empty(), "{findings:?}");
        Ok(())
    }

    #[test]
    fn production_deploys_only_from_main() -> anyhow::Result<()> {
        let synth = synth()?;
        let env = &synth.json["resource"]["github_repository_environment"]["production"];
        assert_eq!(env["environment"], "production");
        assert_eq!(env["can_admins_bypass"], false);
        assert_eq!(
            env["deployment_branch_policy"],
            json!([{ "custom_branch_policies": true, "protected_branches": false }])
        );
        assert_eq!(env["lifecycle"]["prevent_destroy"], true);
        let policies = &synth.json["resource"]["github_repository_environment_deployment_policy"];
        let main = &policies["production_main"];
        assert_eq!(main["branch_pattern"], "main");
        assert_eq!(
            main["environment"],
            "${github_repository_environment.production.environment}"
        );
        assert!(
            synth.contents()?.contains("monorepo:production"),
            "the environment GitHub already made is imported"
        );
        Ok(())
    }

    #[test]
    fn each_project_deploy_token_has_its_own_main_only_environment() -> anyhow::Result<()> {
        let synth = synth()?;
        let declared = Declarations::load(Path::new(DEFAULT_PATH))?;
        let envs = &synth.json["resource"]["github_repository_environment"];
        let policies = &synth.json["resource"]["github_repository_environment_deployment_policy"];
        let mut count = 0;
        for c in declared.project_deploys() {
            let name = &c.targets[0];
            let id = name.replace('-', "_");
            assert_eq!(envs[&id]["environment"], json!(name), "{name}");
            assert_eq!(
                policies[format!("{id}_main")]["branch_pattern"],
                "main",
                "{name}"
            );
            count += 1;
        }
        assert!(count > 0, "the declarations have project deploy tokens");
        Ok(())
    }

    #[test]
    fn the_infra_credentials_environment_is_not_managed() -> anyhow::Result<()> {
        let synth = synth()?;
        let environments = synth.json["resource"]["github_repository_environment"]
            .as_object()
            .map(|m| m.keys().cloned().collect::<Vec<_>>());
        assert!(
            !environments
                .iter()
                .flatten()
                .any(|e| e == "infra-credentials")
        );
        assert!(environments.iter().flatten().any(|e| e == "production"));
        assert!(!synth.contents()?.contains("infra-credentials"));
        Ok(())
    }

    #[test]
    fn provider_is_pinned_and_has_no_token() -> anyhow::Result<()> {
        let synth = synth()?;
        let provider = &synth.json["terraform"]["required_providers"]["github"];
        assert_eq!(provider["source"], "integrations/github");
        assert_eq!(
            provider["version"],
            crate::tfschema::GITHUB_PROVIDER_VERSION
        );
        assert_eq!(
            synth.json["provider"]["github"],
            json!([{ "owner": "jimhillr" }])
        );
        Ok(())
    }
}
