#![allow(non_camel_case_types)]

use super::provider::ProviderGithub;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct RepositoryRulesetData_ {
    #[serde(skip_serializing_if = "std::vec::Vec::is_empty")]
    depends_on: std::vec::Vec<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    provider: std::option::Option<std::string::String>,
    #[serde(skip_serializing_if = "terrars::SerdeSkipDefault::is_default")]
    lifecycle: terrars::ResourceLifecycle,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    for_each: std::option::Option<std::string::String>,
    #[serde(skip_serializing_if = "std::vec::Vec::is_empty")]
    provisioner: std::vec::Vec<terrars::Provisioner>,
    enforcement: terrars::PrimField<std::string::String>,
    name: terrars::PrimField<std::string::String>,
    repository: terrars::PrimField<std::string::String>,
    target: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    bypass_actors: std::option::Option<std::vec::Vec<RepositoryRuleset_BypassActors>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    conditions: std::option::Option<std::vec::Vec<RepositoryRuleset_Conditions>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    rules: std::option::Option<std::vec::Vec<RepositoryRuleset_Rules>>,
    dynamic: RepositoryRulesetDynamic,
}

struct RepositoryRuleset_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<RepositoryRulesetData_>,
}

#[derive(Clone)]
pub struct RepositoryRuleset(std::rc::Rc<RepositoryRuleset_>);

impl RepositoryRuleset {
    fn shared(&self) -> &terrars::StackShared {
        &self.0.shared
    }

    pub fn depends_on(self, dep: &impl terrars::Referable) -> Self {
        self.0.data.borrow_mut().depends_on.push(dep.extract_ref());
        self
    }

    pub fn set_provider(self, provider: &ProviderGithub) -> Self {
        self.0.data.borrow_mut().provider = std::option::Option::Some(provider.provider_ref());
        self
    }

    pub fn set_create_before_destroy(self, v: bool) -> Self {
        self.0.data.borrow_mut().lifecycle.create_before_destroy = v;
        self
    }

    pub fn set_prevent_destroy(self, v: bool) -> Self {
        self.0.data.borrow_mut().lifecycle.prevent_destroy = v;
        self
    }

    pub fn ignore_changes_to_all(self) -> Self {
        self.0.data.borrow_mut().lifecycle.ignore_changes =
            std::option::Option::Some(terrars::IgnoreChanges::All(terrars::IgnoreChangesAll::All));
        self
    }

    pub fn ignore_changes_to_attr(self, attr: impl std::string::ToString) -> Self {
        {
            let mut d = self.0.data.borrow_mut();
            if match &mut d.lifecycle.ignore_changes {
                std::option::Option::Some(i) => match i {
                    terrars::IgnoreChanges::All(_) => true,
                    terrars::IgnoreChanges::Refs(r) => {
                        r.push(attr.to_string());
                        false
                    }
                },
                std::option::Option::None => true,
            } {
                d.lifecycle.ignore_changes =
                    std::option::Option::Some(terrars::IgnoreChanges::Refs(vec![attr.to_string()]));
            }
        }
        self
    }

    pub fn replace_triggered_by_resource(self, r: &impl terrars::Resource) -> Self {
        self.0
            .data
            .borrow_mut()
            .lifecycle
            .replace_triggered_by
            .push(r.extract_ref());
        self
    }

    pub fn replace_triggered_by_attr(self, attr: impl std::string::ToString) -> Self {
        self.0
            .data
            .borrow_mut()
            .lifecycle
            .replace_triggered_by
            .push(attr.to_string());
        self
    }

    #[doc = r" Add a provisioner (ex: `local-exec`, `remote-exec`, `file`) to this resource."]
    #[doc = r" Provisioners run in the order they're added."]
    pub fn add_provisioner(self, v: impl std::convert::Into<terrars::Provisioner>) -> Self {
        self.0.data.borrow_mut().provisioner.push(v.into());
        self
    }

    pub fn add_lifecycle_precondition(
        self,
        condition: impl std::convert::Into<terrars::PrimField<bool>>,
        error_message: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0
            .data
            .borrow_mut()
            .lifecycle
            .precondition
            .push(terrars::LifecycleCondition {
                condition: condition.into(),
                error_message: error_message.into(),
            });
        self
    }

    pub fn add_lifecycle_postcondition(
        self,
        condition: impl std::convert::Into<terrars::PrimField<bool>>,
        error_message: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0
            .data
            .borrow_mut()
            .lifecycle
            .postcondition
            .push(terrars::LifecycleCondition {
                condition: condition.into(),
                error_message: error_message.into(),
            });
        self
    }

    #[doc = "Set the field `bypass_actors`.\n"]
    pub fn set_bypass_actors(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<RepositoryRuleset_BypassActors>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().bypass_actors = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.bypass_actors = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `conditions`.\n"]
    pub fn set_conditions(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<RepositoryRuleset_Conditions>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().conditions = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.conditions = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `rules`.\n"]
    pub fn set_rules(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<RepositoryRuleset_Rules>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().rules = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.rules = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Get a reference to the value of field `enforcement` after provisioning.\nPossible values for Enforcement are `disabled`, `active`, `evaluate`. Note: `evaluate` is currently only supported for owners of type `organization`."]
    pub fn enforcement(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.enforcement", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nThe name of the ruleset."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `repository` after provisioning.\nName of the repository to apply ruleset to."]
    pub fn repository(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.repository", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `target` after provisioning.\nPossible values are branch, push and tag"]
    pub fn target(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.target", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `bypass_actors` after provisioning.\n"]
    pub fn bypass_actors(&self) -> terrars::ListRef<RepositoryRuleset_BypassActorsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.bypass_actors", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `conditions` after provisioning.\n"]
    pub fn conditions(&self) -> terrars::ListRef<RepositoryRuleset_ConditionsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.conditions", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `rules` after provisioning.\n"]
    pub fn rules(&self) -> terrars::ListRef<RepositoryRuleset_RulesRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.rules", self.extract_ref()),
        )
    }
}

impl terrars::Referable for RepositoryRuleset {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for RepositoryRuleset {}

impl terrars::ToListMappable for RepositoryRuleset {
    type O = terrars::ListRef<RepositoryRulesetRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for RepositoryRuleset_ {
    fn extract_resource_type(&self) -> std::string::String {
        "github_repository_ruleset".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildRepositoryRuleset {
    pub tf_id: std::string::String,
    #[doc = "Possible values for Enforcement are `disabled`, `active`, `evaluate`. Note: `evaluate` is currently only supported for owners of type `organization`."]
    pub enforcement: terrars::PrimField<std::string::String>,
    #[doc = "The name of the ruleset."]
    pub name: terrars::PrimField<std::string::String>,
    #[doc = "Name of the repository to apply ruleset to."]
    pub repository: terrars::PrimField<std::string::String>,
    #[doc = "Possible values are branch, push and tag"]
    pub target: terrars::PrimField<std::string::String>,
}

impl BuildRepositoryRuleset {
    pub fn build(self, stack: &mut terrars::Stack) -> RepositoryRuleset {
        let out = RepositoryRuleset(std::rc::Rc::new(RepositoryRuleset_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(RepositoryRulesetData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                enforcement: self.enforcement,
                name: self.name,
                repository: self.repository,
                target: self.target,
                bypass_actors: core::default::Default::default(),
                conditions: core::default::Default::default(),
                rules: core::default::Default::default(),
                dynamic: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct RepositoryRulesetRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RepositoryRulesetRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl RepositoryRulesetRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `enforcement` after provisioning.\nPossible values for Enforcement are `disabled`, `active`, `evaluate`. Note: `evaluate` is currently only supported for owners of type `organization`."]
    pub fn enforcement(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.enforcement", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nThe name of the ruleset."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `repository` after provisioning.\nName of the repository to apply ruleset to."]
    pub fn repository(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.repository", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `target` after provisioning.\nPossible values are branch, push and tag"]
    pub fn target(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.target", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `bypass_actors` after provisioning.\n"]
    pub fn bypass_actors(&self) -> terrars::ListRef<RepositoryRuleset_BypassActorsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.bypass_actors", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `conditions` after provisioning.\n"]
    pub fn conditions(&self) -> terrars::ListRef<RepositoryRuleset_ConditionsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.conditions", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `rules` after provisioning.\n"]
    pub fn rules(&self) -> terrars::ListRef<RepositoryRuleset_RulesRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.rules", self.extract_ref()),
        )
    }
}

#[derive(Serialize, Default)]
struct RepositoryRulesetDynamic {
    bypass_actors: std::option::Option<terrars::DynamicBlock<RepositoryRuleset_BypassActors>>,
    conditions: std::option::Option<terrars::DynamicBlock<RepositoryRuleset_Conditions>>,
    rules: std::option::Option<terrars::DynamicBlock<RepositoryRuleset_Rules>>,
}

#[derive(Serialize)]
pub struct RepositoryRuleset_BypassActors {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    actor_id: std::option::Option<terrars::PrimField<f64>>,
    actor_type: terrars::PrimField<std::string::String>,
    bypass_mode: terrars::PrimField<std::string::String>,
}

impl RepositoryRuleset_BypassActors {
    #[doc = "Set the field `actor_id`.\nThe ID of the actor that can bypass a ruleset. If `actor_type` is `Integration`, `actor_id` is a GitHub App ID. When `actor_type` is `User`, this should be set to the numeric GitHub user ID. Some actor types such as `OrganizationAdmin`, `EnterpriseOwner`, and `DeployKey` do not have an ID — this argument should not be set in those cases as the GitHub API will ignore it."]
    pub fn set_actor_id(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.actor_id = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for RepositoryRuleset_BypassActors {
    type O = terrars::BlockAssignable<RepositoryRuleset_BypassActors>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRepositoryRuleset_BypassActors {
    #[doc = "The type of actor that can bypass a ruleset. Can be one of: `RepositoryRole`, `Team`, `Integration`, `OrganizationAdmin`, `DeployKey`, `EnterpriseOwner`, or `User`. See https://docs.github.com/en/rest/repos/rules for more information."]
    pub actor_type: terrars::PrimField<std::string::String>,
    #[doc = "When the specified actor can bypass the ruleset. pull_request means that an actor can only bypass rules on pull requests. Can be one of: `always`, `pull_request`, `exempt`."]
    pub bypass_mode: terrars::PrimField<std::string::String>,
}

impl BuildRepositoryRuleset_BypassActors {
    pub fn build(self) -> RepositoryRuleset_BypassActors {
        RepositoryRuleset_BypassActors {
            actor_id: core::default::Default::default(),
            actor_type: self.actor_type,
            bypass_mode: self.bypass_mode,
        }
    }
}

#[allow(dead_code)]
pub struct RepositoryRuleset_BypassActorsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RepositoryRuleset_BypassActorsRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> RepositoryRuleset_BypassActorsRef {
        RepositoryRuleset_BypassActorsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl RepositoryRuleset_BypassActorsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `actor_id` after provisioning.\nThe ID of the actor that can bypass a ruleset. If `actor_type` is `Integration`, `actor_id` is a GitHub App ID. When `actor_type` is `User`, this should be set to the numeric GitHub user ID. Some actor types such as `OrganizationAdmin`, `EnterpriseOwner`, and `DeployKey` do not have an ID — this argument should not be set in those cases as the GitHub API will ignore it."]
    pub fn actor_id(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.actor_id", self.base))
    }

    #[doc = "Get a reference to the value of field `actor_type` after provisioning.\nThe type of actor that can bypass a ruleset. Can be one of: `RepositoryRole`, `Team`, `Integration`, `OrganizationAdmin`, `DeployKey`, `EnterpriseOwner`, or `User`. See https://docs.github.com/en/rest/repos/rules for more information."]
    pub fn actor_type(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.actor_type", self.base))
    }

    #[doc = "Get a reference to the value of field `bypass_mode` after provisioning.\nWhen the specified actor can bypass the ruleset. pull_request means that an actor can only bypass rules on pull requests. Can be one of: `always`, `pull_request`, `exempt`."]
    pub fn bypass_mode(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.bypass_mode", self.base))
    }
}

#[derive(Serialize)]
pub struct RepositoryRuleset_Conditions_RefName {
    exclude: terrars::ListField<terrars::PrimField<std::string::String>>,
    include: terrars::ListField<terrars::PrimField<std::string::String>>,
}

impl RepositoryRuleset_Conditions_RefName {}

impl terrars::ToListMappable for RepositoryRuleset_Conditions_RefName {
    type O = terrars::BlockAssignable<RepositoryRuleset_Conditions_RefName>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRepositoryRuleset_Conditions_RefName {
    #[doc = "Array of ref names or patterns to exclude. The condition will not pass if any of these patterns match."]
    pub exclude: terrars::ListField<terrars::PrimField<std::string::String>>,
    #[doc = "Array of ref names or patterns to include. One of these patterns must match for the condition to pass. Also accepts `~DEFAULT_BRANCH` to include the default branch or `~ALL` to include all branches."]
    pub include: terrars::ListField<terrars::PrimField<std::string::String>>,
}

impl BuildRepositoryRuleset_Conditions_RefName {
    pub fn build(self) -> RepositoryRuleset_Conditions_RefName {
        RepositoryRuleset_Conditions_RefName {
            exclude: self.exclude,
            include: self.include,
        }
    }
}

#[allow(dead_code)]
pub struct RepositoryRuleset_Conditions_RefNameRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RepositoryRuleset_Conditions_RefNameRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> RepositoryRuleset_Conditions_RefNameRef {
        RepositoryRuleset_Conditions_RefNameRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl RepositoryRuleset_Conditions_RefNameRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `exclude` after provisioning.\nArray of ref names or patterns to exclude. The condition will not pass if any of these patterns match."]
    pub fn exclude(&self) -> terrars::ListRef<terrars::PrimExpr<std::string::String>> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.exclude", self.base))
    }

    #[doc = "Get a reference to the value of field `include` after provisioning.\nArray of ref names or patterns to include. One of these patterns must match for the condition to pass. Also accepts `~DEFAULT_BRANCH` to include the default branch or `~ALL` to include all branches."]
    pub fn include(&self) -> terrars::ListRef<terrars::PrimExpr<std::string::String>> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.include", self.base))
    }
}

#[derive(Serialize, Default)]
struct RepositoryRuleset_ConditionsDynamic {
    ref_name: std::option::Option<terrars::DynamicBlock<RepositoryRuleset_Conditions_RefName>>,
}

#[derive(Serialize)]
pub struct RepositoryRuleset_Conditions {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    ref_name: std::option::Option<std::vec::Vec<RepositoryRuleset_Conditions_RefName>>,
    dynamic: RepositoryRuleset_ConditionsDynamic,
}

impl RepositoryRuleset_Conditions {
    #[doc = "Set the field `ref_name`.\n"]
    pub fn set_ref_name(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<RepositoryRuleset_Conditions_RefName>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.ref_name = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.ref_name = std::option::Option::Some(d);
            }
        }
        self
    }
}

impl terrars::ToListMappable for RepositoryRuleset_Conditions {
    type O = terrars::BlockAssignable<RepositoryRuleset_Conditions>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRepositoryRuleset_Conditions {}

impl BuildRepositoryRuleset_Conditions {
    pub fn build(self) -> RepositoryRuleset_Conditions {
        RepositoryRuleset_Conditions {
            ref_name: core::default::Default::default(),
            dynamic: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct RepositoryRuleset_ConditionsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RepositoryRuleset_ConditionsRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> RepositoryRuleset_ConditionsRef {
        RepositoryRuleset_ConditionsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl RepositoryRuleset_ConditionsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `ref_name` after provisioning.\n"]
    pub fn ref_name(&self) -> terrars::ListRef<RepositoryRuleset_Conditions_RefNameRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.ref_name", self.base))
    }
}

#[derive(Serialize)]
pub struct RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck {
    context: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    integration_id: std::option::Option<terrars::PrimField<f64>>,
}

impl RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck {
    #[doc = "Set the field `integration_id`.\nThe optional integration ID that this status check must originate from."]
    pub fn set_integration_id(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.integration_id = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck {
    type O = terrars::BlockAssignable<RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck {
    #[doc = "The status check context name that must be present on the commit."]
    pub context: terrars::PrimField<std::string::String>,
}

impl BuildRepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck {
    pub fn build(self) -> RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck {
        RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck {
            context: self.context,
            integration_id: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheckRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheckRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheckRef {
        RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheckRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheckRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `context` after provisioning.\nThe status check context name that must be present on the commit."]
    pub fn context(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.context", self.base))
    }

    #[doc = "Get a reference to the value of field `integration_id` after provisioning.\nThe optional integration ID that this status check must originate from."]
    pub fn integration_id(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.integration_id", self.base),
        )
    }
}

#[derive(Serialize, Default)]
struct RepositoryRuleset_Rules_RequiredStatusChecksDynamic {
    required_check: std::option::Option<
        terrars::DynamicBlock<RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck>,
    >,
}

#[derive(Serialize)]
pub struct RepositoryRuleset_Rules_RequiredStatusChecks {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    do_not_enforce_on_create: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    strict_required_status_checks_policy: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    required_check: std::option::Option<
        std::vec::Vec<RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck>,
    >,
    dynamic: RepositoryRuleset_Rules_RequiredStatusChecksDynamic,
}

impl RepositoryRuleset_Rules_RequiredStatusChecks {
    #[doc = "Set the field `do_not_enforce_on_create`.\nAllow repositories and branches to be created if a check would otherwise prohibit it."]
    pub fn set_do_not_enforce_on_create(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.do_not_enforce_on_create = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `strict_required_status_checks_policy`.\nWhether pull requests targeting a matching branch must be tested with the latest code. This setting will not take effect unless at least one status check is enabled. Defaults to `false`."]
    pub fn set_strict_required_status_checks_policy(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.strict_required_status_checks_policy = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `required_check`.\n"]
    pub fn set_required_check(
        mut self,
        v: impl std::convert::Into<
            terrars::BlockAssignable<RepositoryRuleset_Rules_RequiredStatusChecks_RequiredCheck>,
        >,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.required_check = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.required_check = std::option::Option::Some(d);
            }
        }
        self
    }
}

impl terrars::ToListMappable for RepositoryRuleset_Rules_RequiredStatusChecks {
    type O = terrars::BlockAssignable<RepositoryRuleset_Rules_RequiredStatusChecks>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRepositoryRuleset_Rules_RequiredStatusChecks {}

impl BuildRepositoryRuleset_Rules_RequiredStatusChecks {
    pub fn build(self) -> RepositoryRuleset_Rules_RequiredStatusChecks {
        RepositoryRuleset_Rules_RequiredStatusChecks {
            do_not_enforce_on_create: core::default::Default::default(),
            strict_required_status_checks_policy: core::default::Default::default(),
            required_check: core::default::Default::default(),
            dynamic: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct RepositoryRuleset_Rules_RequiredStatusChecksRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RepositoryRuleset_Rules_RequiredStatusChecksRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> RepositoryRuleset_Rules_RequiredStatusChecksRef {
        RepositoryRuleset_Rules_RequiredStatusChecksRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl RepositoryRuleset_Rules_RequiredStatusChecksRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `do_not_enforce_on_create` after provisioning.\nAllow repositories and branches to be created if a check would otherwise prohibit it."]
    pub fn do_not_enforce_on_create(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.do_not_enforce_on_create", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `strict_required_status_checks_policy` after provisioning.\nWhether pull requests targeting a matching branch must be tested with the latest code. This setting will not take effect unless at least one status check is enabled. Defaults to `false`."]
    pub fn strict_required_status_checks_policy(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.strict_required_status_checks_policy", self.base),
        )
    }
}

#[derive(Serialize, Default)]
struct RepositoryRuleset_RulesDynamic {
    required_status_checks:
        std::option::Option<terrars::DynamicBlock<RepositoryRuleset_Rules_RequiredStatusChecks>>,
}

#[derive(Serialize)]
pub struct RepositoryRuleset_Rules {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    deletion: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    non_fast_forward: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    update: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    required_status_checks:
        std::option::Option<std::vec::Vec<RepositoryRuleset_Rules_RequiredStatusChecks>>,
    dynamic: RepositoryRuleset_RulesDynamic,
}

impl RepositoryRuleset_Rules {
    #[doc = "Set the field `deletion`.\nOnly allow users with bypass permissions to delete matching refs."]
    pub fn set_deletion(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.deletion = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `non_fast_forward`.\nPrevent users with push access from force pushing to branches."]
    pub fn set_non_fast_forward(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.non_fast_forward = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `update`.\nOnly allow users with bypass permission to update matching refs."]
    pub fn set_update(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.update = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `required_status_checks`.\n"]
    pub fn set_required_status_checks(
        mut self,
        v: impl std::convert::Into<
            terrars::BlockAssignable<RepositoryRuleset_Rules_RequiredStatusChecks>,
        >,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.required_status_checks = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.required_status_checks = std::option::Option::Some(d);
            }
        }
        self
    }
}

impl terrars::ToListMappable for RepositoryRuleset_Rules {
    type O = terrars::BlockAssignable<RepositoryRuleset_Rules>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRepositoryRuleset_Rules {}

impl BuildRepositoryRuleset_Rules {
    pub fn build(self) -> RepositoryRuleset_Rules {
        RepositoryRuleset_Rules {
            deletion: core::default::Default::default(),
            non_fast_forward: core::default::Default::default(),
            update: core::default::Default::default(),
            required_status_checks: core::default::Default::default(),
            dynamic: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct RepositoryRuleset_RulesRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RepositoryRuleset_RulesRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> RepositoryRuleset_RulesRef {
        RepositoryRuleset_RulesRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl RepositoryRuleset_RulesRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `deletion` after provisioning.\nOnly allow users with bypass permissions to delete matching refs."]
    pub fn deletion(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.deletion", self.base))
    }

    #[doc = "Get a reference to the value of field `non_fast_forward` after provisioning.\nPrevent users with push access from force pushing to branches."]
    pub fn non_fast_forward(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.non_fast_forward", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `update` after provisioning.\nOnly allow users with bypass permission to update matching refs."]
    pub fn update(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.update", self.base))
    }

    #[doc = "Get a reference to the value of field `required_status_checks` after provisioning.\n"]
    pub fn required_status_checks(
        &self,
    ) -> terrars::ListRef<RepositoryRuleset_Rules_RequiredStatusChecksRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.required_status_checks", self.base),
        )
    }
}
