#![allow(non_camel_case_types)]

use super::provider::ProviderGithub;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct RepositoryEnvironmentData_ {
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
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    can_admins_bypass: std::option::Option<terrars::PrimField<bool>>,
    environment: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    prevent_self_review: std::option::Option<terrars::PrimField<bool>>,
    repository: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    wait_timer: std::option::Option<terrars::PrimField<f64>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    deployment_branch_policy:
        std::option::Option<std::vec::Vec<RepositoryEnvironment_DeploymentBranchPolicy>>,
    dynamic: RepositoryEnvironmentDynamic,
}

struct RepositoryEnvironment_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<RepositoryEnvironmentData_>,
}

#[derive(Clone)]
pub struct RepositoryEnvironment(std::rc::Rc<RepositoryEnvironment_>);

impl RepositoryEnvironment {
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

    #[doc = "Set the field `can_admins_bypass`.\nCan Admins bypass deployment protections"]
    pub fn set_can_admins_bypass(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().can_admins_bypass = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `prevent_self_review`.\nPrevent users from approving workflows runs that they triggered."]
    pub fn set_prevent_self_review(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().prevent_self_review = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `wait_timer`.\nAmount of time to delay a job after the job is initially triggered."]
    pub fn set_wait_timer(self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.0.data.borrow_mut().wait_timer = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `deployment_branch_policy`.\n"]
    pub fn set_deployment_branch_policy(
        self,
        v: impl std::convert::Into<
            terrars::BlockAssignable<RepositoryEnvironment_DeploymentBranchPolicy>,
        >,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().deployment_branch_policy = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.deployment_branch_policy =
                    std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Get a reference to the value of field `can_admins_bypass` after provisioning.\nCan Admins bypass deployment protections"]
    pub fn can_admins_bypass(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.can_admins_bypass", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `environment` after provisioning.\nThe name of the environment."]
    pub fn environment(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.environment", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `prevent_self_review` after provisioning.\nPrevent users from approving workflows runs that they triggered."]
    pub fn prevent_self_review(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.prevent_self_review", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `repository` after provisioning.\nThe repository of the environment."]
    pub fn repository(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.repository", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `wait_timer` after provisioning.\nAmount of time to delay a job after the job is initially triggered."]
    pub fn wait_timer(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.wait_timer", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `deployment_branch_policy` after provisioning.\n"]
    pub fn deployment_branch_policy(
        &self,
    ) -> terrars::ListRef<RepositoryEnvironment_DeploymentBranchPolicyRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.deployment_branch_policy", self.extract_ref()),
        )
    }
}

impl terrars::Referable for RepositoryEnvironment {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for RepositoryEnvironment {}

impl terrars::ToListMappable for RepositoryEnvironment {
    type O = terrars::ListRef<RepositoryEnvironmentRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for RepositoryEnvironment_ {
    fn extract_resource_type(&self) -> std::string::String {
        "github_repository_environment".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildRepositoryEnvironment {
    pub tf_id: std::string::String,
    #[doc = "The name of the environment."]
    pub environment: terrars::PrimField<std::string::String>,
    #[doc = "The repository of the environment."]
    pub repository: terrars::PrimField<std::string::String>,
}

impl BuildRepositoryEnvironment {
    pub fn build(self, stack: &mut terrars::Stack) -> RepositoryEnvironment {
        let out = RepositoryEnvironment(std::rc::Rc::new(RepositoryEnvironment_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(RepositoryEnvironmentData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                can_admins_bypass: core::default::Default::default(),
                environment: self.environment,
                prevent_self_review: core::default::Default::default(),
                repository: self.repository,
                wait_timer: core::default::Default::default(),
                deployment_branch_policy: core::default::Default::default(),
                dynamic: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct RepositoryEnvironmentRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RepositoryEnvironmentRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl RepositoryEnvironmentRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `can_admins_bypass` after provisioning.\nCan Admins bypass deployment protections"]
    pub fn can_admins_bypass(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.can_admins_bypass", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `environment` after provisioning.\nThe name of the environment."]
    pub fn environment(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.environment", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `prevent_self_review` after provisioning.\nPrevent users from approving workflows runs that they triggered."]
    pub fn prevent_self_review(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.prevent_self_review", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `repository` after provisioning.\nThe repository of the environment."]
    pub fn repository(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.repository", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `wait_timer` after provisioning.\nAmount of time to delay a job after the job is initially triggered."]
    pub fn wait_timer(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.wait_timer", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `deployment_branch_policy` after provisioning.\n"]
    pub fn deployment_branch_policy(
        &self,
    ) -> terrars::ListRef<RepositoryEnvironment_DeploymentBranchPolicyRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.deployment_branch_policy", self.extract_ref()),
        )
    }
}

#[derive(Serialize, Default)]
struct RepositoryEnvironmentDynamic {
    deployment_branch_policy:
        std::option::Option<terrars::DynamicBlock<RepositoryEnvironment_DeploymentBranchPolicy>>,
}

#[derive(Serialize)]
pub struct RepositoryEnvironment_DeploymentBranchPolicy {
    custom_branch_policies: terrars::PrimField<bool>,
    protected_branches: terrars::PrimField<bool>,
}

impl RepositoryEnvironment_DeploymentBranchPolicy {}

impl terrars::ToListMappable for RepositoryEnvironment_DeploymentBranchPolicy {
    type O = terrars::BlockAssignable<RepositoryEnvironment_DeploymentBranchPolicy>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRepositoryEnvironment_DeploymentBranchPolicy {
    #[doc = "Whether only branches that match the specified name patterns can deploy to this environment."]
    pub custom_branch_policies: terrars::PrimField<bool>,
    #[doc = "Whether only branches with branch protection rules can deploy to this environment."]
    pub protected_branches: terrars::PrimField<bool>,
}

impl BuildRepositoryEnvironment_DeploymentBranchPolicy {
    pub fn build(self) -> RepositoryEnvironment_DeploymentBranchPolicy {
        RepositoryEnvironment_DeploymentBranchPolicy {
            custom_branch_policies: self.custom_branch_policies,
            protected_branches: self.protected_branches,
        }
    }
}

#[allow(dead_code)]
pub struct RepositoryEnvironment_DeploymentBranchPolicyRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RepositoryEnvironment_DeploymentBranchPolicyRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> RepositoryEnvironment_DeploymentBranchPolicyRef {
        RepositoryEnvironment_DeploymentBranchPolicyRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl RepositoryEnvironment_DeploymentBranchPolicyRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `custom_branch_policies` after provisioning.\nWhether only branches that match the specified name patterns can deploy to this environment."]
    pub fn custom_branch_policies(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.custom_branch_policies", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `protected_branches` after provisioning.\nWhether only branches with branch protection rules can deploy to this environment."]
    pub fn protected_branches(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.protected_branches", self.base),
        )
    }
}
