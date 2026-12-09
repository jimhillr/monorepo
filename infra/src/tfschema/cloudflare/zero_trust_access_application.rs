#![allow(non_camel_case_types)]

use super::provider::ProviderCloudflare;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct ZeroTrustAccessApplicationData_ {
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
    account_id: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    app_launcher_visible: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    destinations: std::option::Option<std::vec::Vec<ZeroTrustAccessApplication_Destinations>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    domain: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enable_binding_cookie: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    http_only_cookie_attribute: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    name: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    policies: std::option::Option<std::vec::Vec<ZeroTrustAccessApplication_Policies>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    same_site_cookie_attribute: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    session_duration: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(rename = "type", skip_serializing_if = "std::option::Option::is_none")]
    type_: std::option::Option<terrars::PrimField<std::string::String>>,
}

struct ZeroTrustAccessApplication_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<ZeroTrustAccessApplicationData_>,
}

#[derive(Clone)]
pub struct ZeroTrustAccessApplication(std::rc::Rc<ZeroTrustAccessApplication_>);

impl ZeroTrustAccessApplication {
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

    #[doc = "Set the field `account_id`.\nThe Account ID to use for this endpoint. Mutually exclusive with the Zone ID."]
    pub fn set_account_id(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().account_id = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `app_launcher_visible`.\nDisplays the application in the App Launcher."]
    pub fn set_app_launcher_visible(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().app_launcher_visible = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `destinations`.\nList of destinations secured by Access. This supersedes `self_hosted_domains` to allow for more flexibility in defining different types of domains. If `destinations` are provided, then `self_hosted_domains` will be ignored."]
    pub fn set_destinations(
        self,
        v: impl std::convert::Into<std::vec::Vec<ZeroTrustAccessApplication_Destinations>>,
    ) -> Self {
        self.0.data.borrow_mut().destinations = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `domain`.\nThe primary hostname and path secured by Access. This domain will be displayed if the app is visible in the App Launcher."]
    pub fn set_domain(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().domain = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `enable_binding_cookie`.\nEnables the binding cookie, which increases security against compromised authorization tokens and CSRF attacks."]
    pub fn set_enable_binding_cookie(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().enable_binding_cookie = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `http_only_cookie_attribute`.\nEnables the HttpOnly cookie attribute, which increases security against XSS attacks."]
    pub fn set_http_only_cookie_attribute(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().http_only_cookie_attribute = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `name`.\nThe name of the application."]
    pub fn set_name(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().name = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `policies`.\nThe policies that Access applies to the application, in ascending order of precedence. Items can reference existing policies or create new policies exclusive to the application."]
    pub fn set_policies(
        self,
        v: impl std::convert::Into<std::vec::Vec<ZeroTrustAccessApplication_Policies>>,
    ) -> Self {
        self.0.data.borrow_mut().policies = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `same_site_cookie_attribute`.\nSets the SameSite cookie setting, which provides increased security against CSRF attacks."]
    pub fn set_same_site_cookie_attribute(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().same_site_cookie_attribute = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `session_duration`.\nThe amount of time that tokens issued for this application will be valid. Must be in the format `300ms` or `2h45m`. Valid time units are: ns, us (or µs), ms, s, m, h. For infrastructure applications, this is the maximum connection duration; connections are terminated once it elapses. Infrastructure durations must use s, m, or h and resolve to whole seconds. Defaults to `24h` for supported application types."]
    pub fn set_session_duration(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().session_duration = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `type_`.\nThe application type.\nAvailable values: \"self_hosted\", \"saas\", \"ssh\", \"vnc\", \"app_launcher\", \"warp\", \"biso\", \"bookmark\", \"dash_sso\", \"infrastructure\", \"rdp\", \"mcp\", \"mcp_portal\", \"proxy_endpoint\"."]
    pub fn set_type(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().type_ = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Get a reference to the value of field `account_id` after provisioning.\nThe Account ID to use for this endpoint. Mutually exclusive with the Zone ID."]
    pub fn account_id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.account_id", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `app_launcher_visible` after provisioning.\nDisplays the application in the App Launcher."]
    pub fn app_launcher_visible(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.app_launcher_visible", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `aud` after provisioning.\nAudience tag."]
    pub fn aud(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.aud", self.extract_ref()))
    }

    #[doc = "Get a reference to the value of field `destinations` after provisioning.\nList of destinations secured by Access. This supersedes `self_hosted_domains` to allow for more flexibility in defining different types of domains. If `destinations` are provided, then `self_hosted_domains` will be ignored."]
    pub fn destinations(&self) -> terrars::ListRef<ZeroTrustAccessApplication_DestinationsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.destinations", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `domain` after provisioning.\nThe primary hostname and path secured by Access. This domain will be displayed if the app is visible in the App Launcher."]
    pub fn domain(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.domain", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `enable_binding_cookie` after provisioning.\nEnables the binding cookie, which increases security against compromised authorization tokens and CSRF attacks."]
    pub fn enable_binding_cookie(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.enable_binding_cookie", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `http_only_cookie_attribute` after provisioning.\nEnables the HttpOnly cookie attribute, which increases security against XSS attacks."]
    pub fn http_only_cookie_attribute(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.http_only_cookie_attribute", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nThe name of the application."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `policies` after provisioning.\nThe policies that Access applies to the application, in ascending order of precedence. Items can reference existing policies or create new policies exclusive to the application."]
    pub fn policies(&self) -> terrars::ListRef<ZeroTrustAccessApplication_PoliciesRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.policies", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `same_site_cookie_attribute` after provisioning.\nSets the SameSite cookie setting, which provides increased security against CSRF attacks."]
    pub fn same_site_cookie_attribute(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.same_site_cookie_attribute", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `session_duration` after provisioning.\nThe amount of time that tokens issued for this application will be valid. Must be in the format `300ms` or `2h45m`. Valid time units are: ns, us (or µs), ms, s, m, h. For infrastructure applications, this is the maximum connection duration; connections are terminated once it elapses. Infrastructure durations must use s, m, or h and resolve to whole seconds. Defaults to `24h` for supported application types."]
    pub fn session_duration(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.session_duration", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `type_` after provisioning.\nThe application type.\nAvailable values: \"self_hosted\", \"saas\", \"ssh\", \"vnc\", \"app_launcher\", \"warp\", \"biso\", \"bookmark\", \"dash_sso\", \"infrastructure\", \"rdp\", \"mcp\", \"mcp_portal\", \"proxy_endpoint\"."]
    pub fn type_(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.type", self.extract_ref()),
        )
    }
}

impl terrars::Referable for ZeroTrustAccessApplication {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for ZeroTrustAccessApplication {}

impl terrars::ToListMappable for ZeroTrustAccessApplication {
    type O = terrars::ListRef<ZeroTrustAccessApplicationRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for ZeroTrustAccessApplication_ {
    fn extract_resource_type(&self) -> std::string::String {
        "cloudflare_zero_trust_access_application".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildZeroTrustAccessApplication {
    pub tf_id: std::string::String,
}

impl BuildZeroTrustAccessApplication {
    pub fn build(self, stack: &mut terrars::Stack) -> ZeroTrustAccessApplication {
        let out = ZeroTrustAccessApplication(std::rc::Rc::new(ZeroTrustAccessApplication_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(ZeroTrustAccessApplicationData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                account_id: core::default::Default::default(),
                app_launcher_visible: core::default::Default::default(),
                destinations: core::default::Default::default(),
                domain: core::default::Default::default(),
                enable_binding_cookie: core::default::Default::default(),
                http_only_cookie_attribute: core::default::Default::default(),
                name: core::default::Default::default(),
                policies: core::default::Default::default(),
                same_site_cookie_attribute: core::default::Default::default(),
                session_duration: core::default::Default::default(),
                type_: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct ZeroTrustAccessApplicationRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for ZeroTrustAccessApplicationRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl ZeroTrustAccessApplicationRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `account_id` after provisioning.\nThe Account ID to use for this endpoint. Mutually exclusive with the Zone ID."]
    pub fn account_id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.account_id", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `app_launcher_visible` after provisioning.\nDisplays the application in the App Launcher."]
    pub fn app_launcher_visible(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.app_launcher_visible", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `aud` after provisioning.\nAudience tag."]
    pub fn aud(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.aud", self.extract_ref()))
    }

    #[doc = "Get a reference to the value of field `destinations` after provisioning.\nList of destinations secured by Access. This supersedes `self_hosted_domains` to allow for more flexibility in defining different types of domains. If `destinations` are provided, then `self_hosted_domains` will be ignored."]
    pub fn destinations(&self) -> terrars::ListRef<ZeroTrustAccessApplication_DestinationsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.destinations", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `domain` after provisioning.\nThe primary hostname and path secured by Access. This domain will be displayed if the app is visible in the App Launcher."]
    pub fn domain(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.domain", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `enable_binding_cookie` after provisioning.\nEnables the binding cookie, which increases security against compromised authorization tokens and CSRF attacks."]
    pub fn enable_binding_cookie(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.enable_binding_cookie", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `http_only_cookie_attribute` after provisioning.\nEnables the HttpOnly cookie attribute, which increases security against XSS attacks."]
    pub fn http_only_cookie_attribute(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.http_only_cookie_attribute", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nThe name of the application."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `policies` after provisioning.\nThe policies that Access applies to the application, in ascending order of precedence. Items can reference existing policies or create new policies exclusive to the application."]
    pub fn policies(&self) -> terrars::ListRef<ZeroTrustAccessApplication_PoliciesRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.policies", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `same_site_cookie_attribute` after provisioning.\nSets the SameSite cookie setting, which provides increased security against CSRF attacks."]
    pub fn same_site_cookie_attribute(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.same_site_cookie_attribute", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `session_duration` after provisioning.\nThe amount of time that tokens issued for this application will be valid. Must be in the format `300ms` or `2h45m`. Valid time units are: ns, us (or µs), ms, s, m, h. For infrastructure applications, this is the maximum connection duration; connections are terminated once it elapses. Infrastructure durations must use s, m, or h and resolve to whole seconds. Defaults to `24h` for supported application types."]
    pub fn session_duration(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.session_duration", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `type_` after provisioning.\nThe application type.\nAvailable values: \"self_hosted\", \"saas\", \"ssh\", \"vnc\", \"app_launcher\", \"warp\", \"biso\", \"bookmark\", \"dash_sso\", \"infrastructure\", \"rdp\", \"mcp\", \"mcp_portal\", \"proxy_endpoint\"."]
    pub fn type_(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.type", self.extract_ref()),
        )
    }
}

#[derive(Serialize)]
pub struct ZeroTrustAccessApplication_Destinations {
    #[serde(rename = "type", skip_serializing_if = "std::option::Option::is_none")]
    type_: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    uri: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl ZeroTrustAccessApplication_Destinations {
    #[doc = "Set the field `type_`.\nAvailable values: \"public\", \"private\", \"via_mcp_server_portal\", \"worker\", \"preview_worker\", \"all_workers\", \"all_preview_workers\"."]
    pub fn set_type(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.type_ = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `uri`.\nThe URI of the destination. Public destinations' URIs can include a domain and path with [wildcards](https://developers.cloudflare.com/cloudflare-one/policies/access/app-paths/)."]
    pub fn set_uri(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.uri = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for ZeroTrustAccessApplication_Destinations {
    type O = terrars::BlockAssignable<ZeroTrustAccessApplication_Destinations>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildZeroTrustAccessApplication_Destinations {}

impl BuildZeroTrustAccessApplication_Destinations {
    pub fn build(self) -> ZeroTrustAccessApplication_Destinations {
        ZeroTrustAccessApplication_Destinations {
            type_: core::default::Default::default(),
            uri: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct ZeroTrustAccessApplication_DestinationsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for ZeroTrustAccessApplication_DestinationsRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> ZeroTrustAccessApplication_DestinationsRef {
        ZeroTrustAccessApplication_DestinationsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl ZeroTrustAccessApplication_DestinationsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `type_` after provisioning.\nAvailable values: \"public\", \"private\", \"via_mcp_server_portal\", \"worker\", \"preview_worker\", \"all_workers\", \"all_preview_workers\"."]
    pub fn type_(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.type", self.base))
    }

    #[doc = "Get a reference to the value of field `uri` after provisioning.\nThe URI of the destination. Public destinations' URIs can include a domain and path with [wildcards](https://developers.cloudflare.com/cloudflare-one/policies/access/app-paths/)."]
    pub fn uri(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.uri", self.base))
    }
}

#[derive(Serialize)]
pub struct ZeroTrustAccessApplication_Policies {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    id: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    precedence: std::option::Option<terrars::PrimField<f64>>,
}

impl ZeroTrustAccessApplication_Policies {
    #[doc = "Set the field `id`.\nThe UUID of the policy"]
    pub fn set_id(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.id = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `precedence`.\nThe order of execution for this policy. Must be unique for each policy within an app."]
    pub fn set_precedence(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.precedence = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for ZeroTrustAccessApplication_Policies {
    type O = terrars::BlockAssignable<ZeroTrustAccessApplication_Policies>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildZeroTrustAccessApplication_Policies {}

impl BuildZeroTrustAccessApplication_Policies {
    pub fn build(self) -> ZeroTrustAccessApplication_Policies {
        ZeroTrustAccessApplication_Policies {
            id: core::default::Default::default(),
            precedence: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct ZeroTrustAccessApplication_PoliciesRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for ZeroTrustAccessApplication_PoliciesRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> ZeroTrustAccessApplication_PoliciesRef {
        ZeroTrustAccessApplication_PoliciesRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl ZeroTrustAccessApplication_PoliciesRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `id` after provisioning.\nThe UUID of the policy"]
    pub fn id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.id", self.base))
    }

    #[doc = "Get a reference to the value of field `precedence` after provisioning.\nThe order of execution for this policy. Must be unique for each policy within an app."]
    pub fn precedence(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.precedence", self.base))
    }
}
