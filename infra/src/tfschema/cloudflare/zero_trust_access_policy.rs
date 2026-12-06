#![allow(non_camel_case_types)]

use super::provider::ProviderCloudflare;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct ZeroTrustAccessPolicyData_ {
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
    account_id: terrars::PrimField<std::string::String>,
    decision: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    exclude: std::option::Option<std::vec::Vec<ZeroTrustAccessPolicyRule>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    include: std::option::Option<std::vec::Vec<ZeroTrustAccessPolicyRule>>,
    name: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    require: std::option::Option<std::vec::Vec<ZeroTrustAccessPolicyRule>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    session_duration: std::option::Option<terrars::PrimField<std::string::String>>,
}

struct ZeroTrustAccessPolicy_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<ZeroTrustAccessPolicyData_>,
}

#[derive(Clone)]
pub struct ZeroTrustAccessPolicy(std::rc::Rc<ZeroTrustAccessPolicy_>);

impl ZeroTrustAccessPolicy {
    fn shared(&self) -> &terrars::StackShared {
        &self.0.shared
    }

    pub fn depends_on(self, dep: &impl terrars::Referable) -> Self {
        self.0.data.borrow_mut().depends_on.push(dep.extract_ref());
        self
    }

    pub fn set_provider(self, provider: &ProviderCloudflare) -> Self {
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

    #[doc = "Set the field `exclude`.\nRules evaluated with a NOT logical operator."]
    pub fn set_exclude(
        self,
        v: impl std::convert::Into<std::vec::Vec<ZeroTrustAccessPolicyRule>>,
    ) -> Self {
        self.0.data.borrow_mut().exclude = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `include`.\nRules evaluated with an OR logical operator."]
    pub fn set_include(
        self,
        v: impl std::convert::Into<std::vec::Vec<ZeroTrustAccessPolicyRule>>,
    ) -> Self {
        self.0.data.borrow_mut().include = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `require`.\nRules evaluated with an AND logical operator."]
    pub fn set_require(
        self,
        v: impl std::convert::Into<std::vec::Vec<ZeroTrustAccessPolicyRule>>,
    ) -> Self {
        self.0.data.borrow_mut().require = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `session_duration`.\nThe amount of time that tokens issued for the application will be valid."]
    pub fn set_session_duration(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().session_duration = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Get a reference to the value of field `account_id` after provisioning."]
    pub fn account_id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.account_id", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `decision` after provisioning."]
    pub fn decision(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.decision", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `id` after provisioning.\nThe UUID of the policy."]
    pub fn id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.id", self.extract_ref()))
    }

    #[doc = "Get a reference to the value of field `name` after provisioning."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `reusable` after provisioning."]
    pub fn reusable(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.reusable", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `session_duration` after provisioning."]
    pub fn session_duration(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.session_duration", self.extract_ref()),
        )
    }
}

impl terrars::Referable for ZeroTrustAccessPolicy {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for ZeroTrustAccessPolicy {}

impl terrars::ToListMappable for ZeroTrustAccessPolicy {
    type O = terrars::ListRef<ZeroTrustAccessPolicyRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for ZeroTrustAccessPolicy_ {
    fn extract_resource_type(&self) -> std::string::String {
        "cloudflare_zero_trust_access_policy".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildZeroTrustAccessPolicy {
    pub tf_id: std::string::String,
    #[doc = "Identifier."]
    pub account_id: terrars::PrimField<std::string::String>,
    #[doc = "The action Access will take if a user matches this policy (`allow`, `deny`, `non_identity`, `bypass`)."]
    pub decision: terrars::PrimField<std::string::String>,
    #[doc = "The name of the Access policy."]
    pub name: terrars::PrimField<std::string::String>,
}

impl BuildZeroTrustAccessPolicy {
    pub fn build(self, stack: &mut terrars::Stack) -> ZeroTrustAccessPolicy {
        let out = ZeroTrustAccessPolicy(std::rc::Rc::new(ZeroTrustAccessPolicy_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(ZeroTrustAccessPolicyData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                account_id: self.account_id,
                decision: self.decision,
                exclude: core::default::Default::default(),
                include: core::default::Default::default(),
                name: self.name,
                require: core::default::Default::default(),
                session_duration: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct ZeroTrustAccessPolicyRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for ZeroTrustAccessPolicyRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self { shared, base }
    }
}

impl ZeroTrustAccessPolicyRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `id` after provisioning."]
    pub fn id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.id", self.extract_ref()))
    }
}

#[derive(Serialize, Default)]
pub struct ZeroTrustAccessPolicyRule {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    any_valid_service_token: std::option::Option<ZeroTrustAccessPolicyRuleAnyValidServiceToken>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    cloudflare_account_member:
        std::option::Option<ZeroTrustAccessPolicyRuleCloudflareAccountMember>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    email: std::option::Option<ZeroTrustAccessPolicyRuleEmail>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    email_domain: std::option::Option<ZeroTrustAccessPolicyRuleEmailDomain>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    everyone: std::option::Option<ZeroTrustAccessPolicyRuleEveryone>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    group: std::option::Option<ZeroTrustAccessPolicyRuleGroup>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    login_method: std::option::Option<ZeroTrustAccessPolicyRuleLoginMethod>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    service_token: std::option::Option<ZeroTrustAccessPolicyRuleServiceToken>,
}

impl ZeroTrustAccessPolicyRule {
    pub fn set_any_valid_service_token(mut self) -> Self {
        self.any_valid_service_token =
            std::option::Option::Some(ZeroTrustAccessPolicyRuleAnyValidServiceToken {});
        self
    }

    pub fn set_cloudflare_account_member(
        mut self,
        v: ZeroTrustAccessPolicyRuleCloudflareAccountMember,
    ) -> Self {
        self.cloudflare_account_member = std::option::Option::Some(v);
        self
    }

    pub fn set_email(mut self, v: ZeroTrustAccessPolicyRuleEmail) -> Self {
        self.email = std::option::Option::Some(v);
        self
    }

    pub fn set_email_domain(mut self, v: ZeroTrustAccessPolicyRuleEmailDomain) -> Self {
        self.email_domain = std::option::Option::Some(v);
        self
    }

    pub fn set_everyone(mut self) -> Self {
        self.everyone = std::option::Option::Some(ZeroTrustAccessPolicyRuleEveryone {});
        self
    }

    pub fn set_group(mut self, v: ZeroTrustAccessPolicyRuleGroup) -> Self {
        self.group = std::option::Option::Some(v);
        self
    }

    pub fn set_login_method(mut self, v: ZeroTrustAccessPolicyRuleLoginMethod) -> Self {
        self.login_method = std::option::Option::Some(v);
        self
    }

    pub fn set_service_token(mut self, v: ZeroTrustAccessPolicyRuleServiceToken) -> Self {
        self.service_token = std::option::Option::Some(v);
        self
    }
}

#[derive(Serialize, Default)]
pub struct ZeroTrustAccessPolicyRuleAnyValidServiceToken {}

#[derive(Serialize, Default)]
pub struct ZeroTrustAccessPolicyRuleEveryone {}

#[derive(Serialize)]
pub struct ZeroTrustAccessPolicyRuleCloudflareAccountMember {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    pub account_id: std::option::Option<terrars::PrimField<std::string::String>>,
}

#[derive(Serialize)]
pub struct ZeroTrustAccessPolicyRuleEmail {
    pub email: terrars::PrimField<std::string::String>,
}

#[derive(Serialize)]
pub struct ZeroTrustAccessPolicyRuleEmailDomain {
    pub domain: terrars::PrimField<std::string::String>,
}

#[derive(Serialize)]
pub struct ZeroTrustAccessPolicyRuleGroup {
    pub id: terrars::PrimField<std::string::String>,
}

#[derive(Serialize)]
pub struct ZeroTrustAccessPolicyRuleLoginMethod {
    pub id: terrars::PrimField<std::string::String>,
}

#[derive(Serialize)]
pub struct ZeroTrustAccessPolicyRuleServiceToken {
    pub token_id: terrars::PrimField<std::string::String>,
}
