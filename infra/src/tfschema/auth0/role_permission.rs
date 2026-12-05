#![allow(non_camel_case_types)]

use super::provider::ProviderAuth0;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct RolePermissionData_ {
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
    id: std::option::Option<terrars::PrimField<std::string::String>>,
    permission: terrars::PrimField<std::string::String>,
    resource_server_identifier: terrars::PrimField<std::string::String>,
    role_id: terrars::PrimField<std::string::String>,
}

struct RolePermission_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<RolePermissionData_>,
}

#[derive(Clone)]
pub struct RolePermission(std::rc::Rc<RolePermission_>);

impl RolePermission {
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

    #[doc = "Set the field `id`.\n"]
    pub fn set_id(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().id = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Get a reference to the value of field `description` after provisioning."]
    pub fn description(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.description", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `id` after provisioning."]
    pub fn id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.id", self.extract_ref()))
    }

    #[doc = "Get a reference to the value of field `permission` after provisioning."]
    pub fn permission(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.permission", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `resource_server_identifier` after provisioning."]
    pub fn resource_server_identifier(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.resource_server_identifier", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `resource_server_name` after provisioning."]
    pub fn resource_server_name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.resource_server_name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `role_id` after provisioning."]
    pub fn role_id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.role_id", self.extract_ref()),
        )
    }
}

impl terrars::Referable for RolePermission {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for RolePermission {}

impl terrars::ToListMappable for RolePermission {
    type O = terrars::ListRef<RolePermissionRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for RolePermission_ {
    fn extract_resource_type(&self) -> std::string::String {
        "auth0_role_permission".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildRolePermission {
    pub tf_id: std::string::String,
    #[doc = "Name of the permission."]
    pub permission: terrars::PrimField<std::string::String>,
    #[doc = "Identifier of the resource server that the permission is associated with."]
    pub resource_server_identifier: terrars::PrimField<std::string::String>,
    #[doc = "ID of the role to associate the permission to."]
    pub role_id: terrars::PrimField<std::string::String>,
}

impl BuildRolePermission {
    pub fn build(self, stack: &mut terrars::Stack) -> RolePermission {
        let out = RolePermission(std::rc::Rc::new(RolePermission_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(RolePermissionData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                id: core::default::Default::default(),
                permission: self.permission,
                resource_server_identifier: self.resource_server_identifier,
                role_id: self.role_id,
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct RolePermissionRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RolePermissionRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self { shared, base }
    }
}

impl RolePermissionRef {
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

    #[doc = "Get a reference to the value of field `permission` after provisioning."]
    pub fn permission(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.permission", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `resource_server_identifier` after provisioning."]
    pub fn resource_server_identifier(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.resource_server_identifier", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `role_id` after provisioning."]
    pub fn role_id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.role_id", self.extract_ref()),
        )
    }
}
