#![allow(non_camel_case_types)]

use super::provider::ProviderGithub;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct RepositoryData_ {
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
    allow_auto_merge: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    allow_merge_commit: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    allow_rebase_merge: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    allow_squash_merge: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    allow_update_branch: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    archive_on_destroy: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    archived: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    delete_branch_on_merge: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    description: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    has_discussions: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    has_issues: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    has_projects: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    has_wiki: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    homepage_url: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    is_template: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    merge_commit_message: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    merge_commit_title: std::option::Option<terrars::PrimField<std::string::String>>,
    name: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    squash_merge_commit_message: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    squash_merge_commit_title: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    visibility: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    web_commit_signoff_required: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    security_and_analysis: std::option::Option<std::vec::Vec<Repository_SecurityAndAnalysis>>,
    dynamic: RepositoryDynamic,
}

struct Repository_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<RepositoryData_>,
}

#[derive(Clone)]
pub struct Repository(std::rc::Rc<Repository_>);

impl Repository {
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

    #[doc = "Set the field `allow_auto_merge`.\nSet to 'true' to allow auto-merging pull requests on the repository."]
    pub fn set_allow_auto_merge(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().allow_auto_merge = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `allow_merge_commit`.\nSet to 'false' to disable merge commits on the repository."]
    pub fn set_allow_merge_commit(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().allow_merge_commit = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `allow_rebase_merge`.\nSet to 'false' to disable rebase merges on the repository."]
    pub fn set_allow_rebase_merge(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().allow_rebase_merge = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `allow_squash_merge`.\nSet to 'false' to disable squash merges on the repository."]
    pub fn set_allow_squash_merge(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().allow_squash_merge = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `allow_update_branch`.\n Set to 'true' to always suggest updating pull request branches."]
    pub fn set_allow_update_branch(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().allow_update_branch = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `archive_on_destroy`.\nSet to 'true' to archive the repository instead of deleting on destroy."]
    pub fn set_archive_on_destroy(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().archive_on_destroy = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `archived`.\nSpecifies if the repository should be archived. Defaults to 'false'. NOTE Currently, the API does not support unarchiving."]
    pub fn set_archived(self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.0.data.borrow_mut().archived = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `delete_branch_on_merge`.\nAutomatically delete head branch after a pull request is merged. Defaults to 'false'."]
    pub fn set_delete_branch_on_merge(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().delete_branch_on_merge = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `description`.\nA description of the repository."]
    pub fn set_description(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().description = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `has_discussions`.\nSet to 'true' to enable GitHub Discussions on the repository. Defaults to 'false'."]
    pub fn set_has_discussions(self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.0.data.borrow_mut().has_discussions = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `has_issues`.\nSet to 'true' to enable the GitHub Issues features on the repository"]
    pub fn set_has_issues(self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.0.data.borrow_mut().has_issues = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `has_projects`.\nSet to 'true' to enable the GitHub Projects features on the repository. Per the GitHub documentation when in an organization that has disabled repository projects it will default to 'false' and will otherwise default to 'true'. If you specify 'true' when it has been disabled it will return an error."]
    pub fn set_has_projects(self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.0.data.borrow_mut().has_projects = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `has_wiki`.\nSet to 'true' to enable the GitHub Wiki features on the repository."]
    pub fn set_has_wiki(self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.0.data.borrow_mut().has_wiki = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `homepage_url`.\nURL of a page describing the project."]
    pub fn set_homepage_url(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().homepage_url = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `is_template`.\nSet to 'true' to tell GitHub that this is a template repository."]
    pub fn set_is_template(self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.0.data.borrow_mut().is_template = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `merge_commit_message`.\nCan be 'PR_BODY', 'PR_TITLE', or 'BLANK' for a default merge commit message."]
    pub fn set_merge_commit_message(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().merge_commit_message = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `merge_commit_title`.\nCan be 'PR_TITLE' or 'MERGE_MESSAGE' for a default merge commit title."]
    pub fn set_merge_commit_title(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().merge_commit_title = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `squash_merge_commit_message`.\nCan be 'PR_BODY', 'COMMIT_MESSAGES', or 'BLANK' for a default squash merge commit message."]
    pub fn set_squash_merge_commit_message(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().squash_merge_commit_message = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `squash_merge_commit_title`.\nCan be 'PR_TITLE' or 'COMMIT_OR_PR_TITLE' for a default squash merge commit title."]
    pub fn set_squash_merge_commit_title(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().squash_merge_commit_title = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `visibility`.\nCan be 'public' or 'private'. If your organization is associated with an enterprise account using GitHub Enterprise Cloud or GitHub Enterprise Server 2.20+, visibility can also be 'internal'."]
    pub fn set_visibility(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().visibility = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `web_commit_signoff_required`.\nRequire contributors to sign off on web-based commits."]
    pub fn set_web_commit_signoff_required(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().web_commit_signoff_required = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `security_and_analysis`.\n"]
    pub fn set_security_and_analysis(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<Repository_SecurityAndAnalysis>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().security_and_analysis = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.security_and_analysis =
                    std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Get a reference to the value of field `allow_auto_merge` after provisioning.\nSet to 'true' to allow auto-merging pull requests on the repository."]
    pub fn allow_auto_merge(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_auto_merge", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `allow_merge_commit` after provisioning.\nSet to 'false' to disable merge commits on the repository."]
    pub fn allow_merge_commit(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_merge_commit", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `allow_rebase_merge` after provisioning.\nSet to 'false' to disable rebase merges on the repository."]
    pub fn allow_rebase_merge(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_rebase_merge", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `allow_squash_merge` after provisioning.\nSet to 'false' to disable squash merges on the repository."]
    pub fn allow_squash_merge(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_squash_merge", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `allow_update_branch` after provisioning.\n Set to 'true' to always suggest updating pull request branches."]
    pub fn allow_update_branch(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_update_branch", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `archive_on_destroy` after provisioning.\nSet to 'true' to archive the repository instead of deleting on destroy."]
    pub fn archive_on_destroy(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.archive_on_destroy", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `archived` after provisioning.\nSpecifies if the repository should be archived. Defaults to 'false'. NOTE Currently, the API does not support unarchiving."]
    pub fn archived(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.archived", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `delete_branch_on_merge` after provisioning.\nAutomatically delete head branch after a pull request is merged. Defaults to 'false'."]
    pub fn delete_branch_on_merge(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.delete_branch_on_merge", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `description` after provisioning.\nA description of the repository."]
    pub fn description(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.description", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `has_discussions` after provisioning.\nSet to 'true' to enable GitHub Discussions on the repository. Defaults to 'false'."]
    pub fn has_discussions(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.has_discussions", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `has_issues` after provisioning.\nSet to 'true' to enable the GitHub Issues features on the repository"]
    pub fn has_issues(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.has_issues", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `has_projects` after provisioning.\nSet to 'true' to enable the GitHub Projects features on the repository. Per the GitHub documentation when in an organization that has disabled repository projects it will default to 'false' and will otherwise default to 'true'. If you specify 'true' when it has been disabled it will return an error."]
    pub fn has_projects(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.has_projects", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `has_wiki` after provisioning.\nSet to 'true' to enable the GitHub Wiki features on the repository."]
    pub fn has_wiki(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.has_wiki", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `homepage_url` after provisioning.\nURL of a page describing the project."]
    pub fn homepage_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.homepage_url", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `is_template` after provisioning.\nSet to 'true' to tell GitHub that this is a template repository."]
    pub fn is_template(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.is_template", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `merge_commit_message` after provisioning.\nCan be 'PR_BODY', 'PR_TITLE', or 'BLANK' for a default merge commit message."]
    pub fn merge_commit_message(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.merge_commit_message", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `merge_commit_title` after provisioning.\nCan be 'PR_TITLE' or 'MERGE_MESSAGE' for a default merge commit title."]
    pub fn merge_commit_title(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.merge_commit_title", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nThe name of the repository."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `squash_merge_commit_message` after provisioning.\nCan be 'PR_BODY', 'COMMIT_MESSAGES', or 'BLANK' for a default squash merge commit message."]
    pub fn squash_merge_commit_message(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.squash_merge_commit_message", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `squash_merge_commit_title` after provisioning.\nCan be 'PR_TITLE' or 'COMMIT_OR_PR_TITLE' for a default squash merge commit title."]
    pub fn squash_merge_commit_title(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.squash_merge_commit_title", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `visibility` after provisioning.\nCan be 'public' or 'private'. If your organization is associated with an enterprise account using GitHub Enterprise Cloud or GitHub Enterprise Server 2.20+, visibility can also be 'internal'."]
    pub fn visibility(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.visibility", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `web_commit_signoff_required` after provisioning.\nRequire contributors to sign off on web-based commits."]
    pub fn web_commit_signoff_required(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.web_commit_signoff_required", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `security_and_analysis` after provisioning.\n"]
    pub fn security_and_analysis(&self) -> terrars::ListRef<Repository_SecurityAndAnalysisRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.security_and_analysis", self.extract_ref()),
        )
    }
}

impl terrars::Referable for Repository {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for Repository {}

impl terrars::ToListMappable for Repository {
    type O = terrars::ListRef<RepositoryRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for Repository_ {
    fn extract_resource_type(&self) -> std::string::String {
        "github_repository".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildRepository {
    pub tf_id: std::string::String,
    #[doc = "The name of the repository."]
    pub name: terrars::PrimField<std::string::String>,
}

impl BuildRepository {
    pub fn build(self, stack: &mut terrars::Stack) -> Repository {
        let out = Repository(std::rc::Rc::new(Repository_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(RepositoryData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                allow_auto_merge: core::default::Default::default(),
                allow_merge_commit: core::default::Default::default(),
                allow_rebase_merge: core::default::Default::default(),
                allow_squash_merge: core::default::Default::default(),
                allow_update_branch: core::default::Default::default(),
                archive_on_destroy: core::default::Default::default(),
                archived: core::default::Default::default(),
                delete_branch_on_merge: core::default::Default::default(),
                description: core::default::Default::default(),
                has_discussions: core::default::Default::default(),
                has_issues: core::default::Default::default(),
                has_projects: core::default::Default::default(),
                has_wiki: core::default::Default::default(),
                homepage_url: core::default::Default::default(),
                is_template: core::default::Default::default(),
                merge_commit_message: core::default::Default::default(),
                merge_commit_title: core::default::Default::default(),
                name: self.name,
                squash_merge_commit_message: core::default::Default::default(),
                squash_merge_commit_title: core::default::Default::default(),
                visibility: core::default::Default::default(),
                web_commit_signoff_required: core::default::Default::default(),
                security_and_analysis: core::default::Default::default(),
                dynamic: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct RepositoryRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RepositoryRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl RepositoryRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `allow_auto_merge` after provisioning.\nSet to 'true' to allow auto-merging pull requests on the repository."]
    pub fn allow_auto_merge(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_auto_merge", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `allow_merge_commit` after provisioning.\nSet to 'false' to disable merge commits on the repository."]
    pub fn allow_merge_commit(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_merge_commit", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `allow_rebase_merge` after provisioning.\nSet to 'false' to disable rebase merges on the repository."]
    pub fn allow_rebase_merge(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_rebase_merge", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `allow_squash_merge` after provisioning.\nSet to 'false' to disable squash merges on the repository."]
    pub fn allow_squash_merge(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_squash_merge", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `allow_update_branch` after provisioning.\n Set to 'true' to always suggest updating pull request branches."]
    pub fn allow_update_branch(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_update_branch", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `archive_on_destroy` after provisioning.\nSet to 'true' to archive the repository instead of deleting on destroy."]
    pub fn archive_on_destroy(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.archive_on_destroy", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `archived` after provisioning.\nSpecifies if the repository should be archived. Defaults to 'false'. NOTE Currently, the API does not support unarchiving."]
    pub fn archived(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.archived", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `delete_branch_on_merge` after provisioning.\nAutomatically delete head branch after a pull request is merged. Defaults to 'false'."]
    pub fn delete_branch_on_merge(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.delete_branch_on_merge", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `description` after provisioning.\nA description of the repository."]
    pub fn description(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.description", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `has_discussions` after provisioning.\nSet to 'true' to enable GitHub Discussions on the repository. Defaults to 'false'."]
    pub fn has_discussions(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.has_discussions", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `has_issues` after provisioning.\nSet to 'true' to enable the GitHub Issues features on the repository"]
    pub fn has_issues(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.has_issues", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `has_projects` after provisioning.\nSet to 'true' to enable the GitHub Projects features on the repository. Per the GitHub documentation when in an organization that has disabled repository projects it will default to 'false' and will otherwise default to 'true'. If you specify 'true' when it has been disabled it will return an error."]
    pub fn has_projects(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.has_projects", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `has_wiki` after provisioning.\nSet to 'true' to enable the GitHub Wiki features on the repository."]
    pub fn has_wiki(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.has_wiki", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `homepage_url` after provisioning.\nURL of a page describing the project."]
    pub fn homepage_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.homepage_url", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `is_template` after provisioning.\nSet to 'true' to tell GitHub that this is a template repository."]
    pub fn is_template(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.is_template", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `merge_commit_message` after provisioning.\nCan be 'PR_BODY', 'PR_TITLE', or 'BLANK' for a default merge commit message."]
    pub fn merge_commit_message(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.merge_commit_message", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `merge_commit_title` after provisioning.\nCan be 'PR_TITLE' or 'MERGE_MESSAGE' for a default merge commit title."]
    pub fn merge_commit_title(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.merge_commit_title", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nThe name of the repository."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `squash_merge_commit_message` after provisioning.\nCan be 'PR_BODY', 'COMMIT_MESSAGES', or 'BLANK' for a default squash merge commit message."]
    pub fn squash_merge_commit_message(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.squash_merge_commit_message", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `squash_merge_commit_title` after provisioning.\nCan be 'PR_TITLE' or 'COMMIT_OR_PR_TITLE' for a default squash merge commit title."]
    pub fn squash_merge_commit_title(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.squash_merge_commit_title", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `visibility` after provisioning.\nCan be 'public' or 'private'. If your organization is associated with an enterprise account using GitHub Enterprise Cloud or GitHub Enterprise Server 2.20+, visibility can also be 'internal'."]
    pub fn visibility(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.visibility", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `web_commit_signoff_required` after provisioning.\nRequire contributors to sign off on web-based commits."]
    pub fn web_commit_signoff_required(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.web_commit_signoff_required", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `security_and_analysis` after provisioning.\n"]
    pub fn security_and_analysis(&self) -> terrars::ListRef<Repository_SecurityAndAnalysisRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.security_and_analysis", self.extract_ref()),
        )
    }
}

#[derive(Serialize, Default)]
struct RepositoryDynamic {
    security_and_analysis:
        std::option::Option<terrars::DynamicBlock<Repository_SecurityAndAnalysis>>,
}

#[derive(Serialize)]
pub struct Repository_SecurityAndAnalysis_SecretScanning {
    status: terrars::PrimField<std::string::String>,
}

impl Repository_SecurityAndAnalysis_SecretScanning {}

impl terrars::ToListMappable for Repository_SecurityAndAnalysis_SecretScanning {
    type O = terrars::BlockAssignable<Repository_SecurityAndAnalysis_SecretScanning>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRepository_SecurityAndAnalysis_SecretScanning {
    #[doc = "Set to 'enabled' to enable secret scanning on the repository. Can be 'enabled' or 'disabled'. If set to 'enabled', the repository's visibility must be 'public', 'security_and_analysis[0].advanced_security[0].status' must also be set to 'enabled', or your Organization must have split licensing for Advanced security."]
    pub status: terrars::PrimField<std::string::String>,
}

impl BuildRepository_SecurityAndAnalysis_SecretScanning {
    pub fn build(self) -> Repository_SecurityAndAnalysis_SecretScanning {
        Repository_SecurityAndAnalysis_SecretScanning {
            status: self.status,
        }
    }
}

#[allow(dead_code)]
pub struct Repository_SecurityAndAnalysis_SecretScanningRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Repository_SecurityAndAnalysis_SecretScanningRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Repository_SecurityAndAnalysis_SecretScanningRef {
        Repository_SecurityAndAnalysis_SecretScanningRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Repository_SecurityAndAnalysis_SecretScanningRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `status` after provisioning.\nSet to 'enabled' to enable secret scanning on the repository. Can be 'enabled' or 'disabled'. If set to 'enabled', the repository's visibility must be 'public', 'security_and_analysis[0].advanced_security[0].status' must also be set to 'enabled', or your Organization must have split licensing for Advanced security."]
    pub fn status(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.status", self.base))
    }
}

#[derive(Serialize)]
pub struct Repository_SecurityAndAnalysis_SecretScanningPushProtection {
    status: terrars::PrimField<std::string::String>,
}

impl Repository_SecurityAndAnalysis_SecretScanningPushProtection {}

impl terrars::ToListMappable for Repository_SecurityAndAnalysis_SecretScanningPushProtection {
    type O = terrars::BlockAssignable<Repository_SecurityAndAnalysis_SecretScanningPushProtection>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRepository_SecurityAndAnalysis_SecretScanningPushProtection {
    #[doc = "Set to 'enabled' to enable secret scanning push protection on the repository. Can be 'enabled' or 'disabled'. If set to 'enabled', the repository's visibility must be 'public', 'security_and_analysis[0].advanced_security[0].status' must also be set to 'enabled', or your Organization must have split licensing for Advanced security."]
    pub status: terrars::PrimField<std::string::String>,
}

impl BuildRepository_SecurityAndAnalysis_SecretScanningPushProtection {
    pub fn build(self) -> Repository_SecurityAndAnalysis_SecretScanningPushProtection {
        Repository_SecurityAndAnalysis_SecretScanningPushProtection {
            status: self.status,
        }
    }
}

#[allow(dead_code)]
pub struct Repository_SecurityAndAnalysis_SecretScanningPushProtectionRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Repository_SecurityAndAnalysis_SecretScanningPushProtectionRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Repository_SecurityAndAnalysis_SecretScanningPushProtectionRef {
        Repository_SecurityAndAnalysis_SecretScanningPushProtectionRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Repository_SecurityAndAnalysis_SecretScanningPushProtectionRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `status` after provisioning.\nSet to 'enabled' to enable secret scanning push protection on the repository. Can be 'enabled' or 'disabled'. If set to 'enabled', the repository's visibility must be 'public', 'security_and_analysis[0].advanced_security[0].status' must also be set to 'enabled', or your Organization must have split licensing for Advanced security."]
    pub fn status(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.status", self.base))
    }
}

#[derive(Serialize, Default)]
struct Repository_SecurityAndAnalysisDynamic {
    secret_scanning:
        std::option::Option<terrars::DynamicBlock<Repository_SecurityAndAnalysis_SecretScanning>>,
    secret_scanning_push_protection: std::option::Option<
        terrars::DynamicBlock<Repository_SecurityAndAnalysis_SecretScanningPushProtection>,
    >,
}

#[derive(Serialize)]
pub struct Repository_SecurityAndAnalysis {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    secret_scanning:
        std::option::Option<std::vec::Vec<Repository_SecurityAndAnalysis_SecretScanning>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    secret_scanning_push_protection: std::option::Option<
        std::vec::Vec<Repository_SecurityAndAnalysis_SecretScanningPushProtection>,
    >,
    dynamic: Repository_SecurityAndAnalysisDynamic,
}

impl Repository_SecurityAndAnalysis {
    #[doc = "Set the field `secret_scanning`.\n"]
    pub fn set_secret_scanning(
        mut self,
        v: impl std::convert::Into<
            terrars::BlockAssignable<Repository_SecurityAndAnalysis_SecretScanning>,
        >,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.secret_scanning = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.secret_scanning = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `secret_scanning_push_protection`.\n"]
    pub fn set_secret_scanning_push_protection(
        mut self,
        v: impl std::convert::Into<
            terrars::BlockAssignable<Repository_SecurityAndAnalysis_SecretScanningPushProtection>,
        >,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.secret_scanning_push_protection = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.secret_scanning_push_protection = std::option::Option::Some(d);
            }
        }
        self
    }
}

impl terrars::ToListMappable for Repository_SecurityAndAnalysis {
    type O = terrars::BlockAssignable<Repository_SecurityAndAnalysis>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRepository_SecurityAndAnalysis {}

impl BuildRepository_SecurityAndAnalysis {
    pub fn build(self) -> Repository_SecurityAndAnalysis {
        Repository_SecurityAndAnalysis {
            secret_scanning: core::default::Default::default(),
            secret_scanning_push_protection: core::default::Default::default(),
            dynamic: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Repository_SecurityAndAnalysisRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Repository_SecurityAndAnalysisRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Repository_SecurityAndAnalysisRef {
        Repository_SecurityAndAnalysisRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Repository_SecurityAndAnalysisRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `secret_scanning` after provisioning.\n"]
    pub fn secret_scanning(
        &self,
    ) -> terrars::ListRef<Repository_SecurityAndAnalysis_SecretScanningRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.secret_scanning", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `secret_scanning_push_protection` after provisioning.\n"]
    pub fn secret_scanning_push_protection(
        &self,
    ) -> terrars::ListRef<Repository_SecurityAndAnalysis_SecretScanningPushProtectionRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.secret_scanning_push_protection", self.base),
        )
    }
}
