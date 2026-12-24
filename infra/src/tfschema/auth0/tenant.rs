#![allow(non_camel_case_types)]

use super::provider::ProviderAuth0;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct TenantData_ {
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
    friendly_name: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    picture_url: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    flags: std::option::Option<std::vec::Vec<Tenant_Flags>>,
    dynamic: TenantDynamic,
}

struct Tenant_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<TenantData_>,
}

#[derive(Clone)]
pub struct Tenant(std::rc::Rc<Tenant_>);

impl Tenant {
    fn shared(&self) -> &terrars::StackShared {
        &self.0.shared
    }

    pub fn depends_on(self, dep: &impl terrars::Referable) -> Self {
        self.0.data.borrow_mut().depends_on.push(dep.extract_ref());
        self
    }

    pub fn set_provider(self, provider: &ProviderAuth0) -> Self {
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

    #[doc = "Set the field `friendly_name`.\nFriendly name for the tenant."]
    pub fn set_friendly_name(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().friendly_name = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `picture_url`.\nURL of logo to be shown for the tenant. Recommended size is 150px x 150px. If no URL is provided, the Auth0 logo will be used."]
    pub fn set_picture_url(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().picture_url = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `flags`.\n"]
    pub fn set_flags(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<Tenant_Flags>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().flags = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.flags = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Get a reference to the value of field `friendly_name` after provisioning.\nFriendly name for the tenant."]
    pub fn friendly_name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.friendly_name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `picture_url` after provisioning.\nURL of logo to be shown for the tenant. Recommended size is 150px x 150px. If no URL is provided, the Auth0 logo will be used."]
    pub fn picture_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.picture_url", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `flags` after provisioning.\n"]
    pub fn flags(&self) -> terrars::ListRef<Tenant_FlagsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.flags", self.extract_ref()),
        )
    }
}

impl terrars::Referable for Tenant {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for Tenant {}

impl terrars::ToListMappable for Tenant {
    type O = terrars::ListRef<TenantRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for Tenant_ {
    fn extract_resource_type(&self) -> std::string::String {
        "auth0_tenant".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildTenant {
    pub tf_id: std::string::String,
}

impl BuildTenant {
    pub fn build(self, stack: &mut terrars::Stack) -> Tenant {
        let out = Tenant(std::rc::Rc::new(Tenant_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(TenantData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                friendly_name: core::default::Default::default(),
                picture_url: core::default::Default::default(),
                flags: core::default::Default::default(),
                dynamic: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct TenantRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for TenantRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl TenantRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `friendly_name` after provisioning.\nFriendly name for the tenant."]
    pub fn friendly_name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.friendly_name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `picture_url` after provisioning.\nURL of logo to be shown for the tenant. Recommended size is 150px x 150px. If no URL is provided, the Auth0 logo will be used."]
    pub fn picture_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.picture_url", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `flags` after provisioning.\n"]
    pub fn flags(&self) -> terrars::ListRef<Tenant_FlagsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.flags", self.extract_ref()),
        )
    }
}

#[derive(Serialize, Default)]
struct TenantDynamic {
    flags: std::option::Option<terrars::DynamicBlock<Tenant_Flags>>,
}

#[derive(Serialize)]
pub struct Tenant_Flags {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enable_custom_domain_in_emails: std::option::Option<terrars::PrimField<bool>>,
}

impl Tenant_Flags {
    #[doc = "Set the field `enable_custom_domain_in_emails`.\nIndicates whether the tenant allows custom domains in emails. Before enabling this flag, you must have a custom domain with status: `ready`."]
    pub fn set_enable_custom_domain_in_emails(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.enable_custom_domain_in_emails = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Tenant_Flags {
    type O = terrars::BlockAssignable<Tenant_Flags>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildTenant_Flags {}

impl BuildTenant_Flags {
    pub fn build(self) -> Tenant_Flags {
        Tenant_Flags {
            enable_custom_domain_in_emails: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Tenant_FlagsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Tenant_FlagsRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Tenant_FlagsRef {
        Tenant_FlagsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Tenant_FlagsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `enable_custom_domain_in_emails` after provisioning.\nIndicates whether the tenant allows custom domains in emails. Before enabling this flag, you must have a custom domain with status: `ready`."]
    pub fn enable_custom_domain_in_emails(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.enable_custom_domain_in_emails", self.base),
        )
    }
}
