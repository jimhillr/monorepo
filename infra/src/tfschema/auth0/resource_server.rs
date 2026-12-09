#![allow(non_camel_case_types)]

use super::provider::ProviderAuth0;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct ResourceServerData_ {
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
    allow_offline_access: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enforce_policies: std::option::Option<terrars::PrimField<bool>>,
    identifier: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    name: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    signing_alg: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    skip_consent_for_verifiable_first_party_clients: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    token_dialect: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    token_lifetime: std::option::Option<terrars::PrimField<f64>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    token_lifetime_for_web: std::option::Option<terrars::PrimField<f64>>,
}

struct ResourceServer_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<ResourceServerData_>,
}

#[derive(Clone)]
pub struct ResourceServer(std::rc::Rc<ResourceServer_>);

impl ResourceServer {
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

    #[doc = "Set the field `allow_offline_access`.\nIndicates whether refresh tokens can be issued for this resource server."]
    pub fn set_allow_offline_access(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().allow_offline_access = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `enforce_policies`.\nIf this setting is enabled, RBAC authorization policies will be enforced for this API. Role and permission assignments will be evaluated during the login transaction."]
    pub fn set_enforce_policies(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0.data.borrow_mut().enforce_policies = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `name`.\nFriendly name for the resource server. Cannot include `<` or `>` characters."]
    pub fn set_name(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().name = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `signing_alg`.\nAlgorithm used to sign JWTs. Options include `HS256`, `RS256`, and `PS256`."]
    pub fn set_signing_alg(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().signing_alg = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `skip_consent_for_verifiable_first_party_clients`.\nIndicates whether to skip user consent for applications flagged as first party."]
    pub fn set_skip_consent_for_verifiable_first_party_clients(
        self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.0
            .data
            .borrow_mut()
            .skip_consent_for_verifiable_first_party_clients = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `token_dialect`.\nDialect of access tokens that should be issued for this resource server. Options include `access_token`, `rfc9068_profile`, `access_token_authz`, and `rfc9068_profile_authz`. `access_token` is a JWT containing standard Auth0 claims. `rfc9068_profile` is a JWT conforming to the IETF JWT Access Token Profile. `access_token_authz` is a JWT containing standard Auth0 claims, including RBAC permissions claims. `rfc9068_profile_authz` is a JWT conforming to the IETF JWT Access Token Profile, including RBAC permissions claims. RBAC permissions claims are available if RBAC (`enforce_policies`) is enabled for this API. For more details, refer to [Access Token Profiles](https://auth0.com/docs/secure/tokens/access-tokens/access-token-profiles)."]
    pub fn set_token_dialect(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().token_dialect = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `token_lifetime`.\nNumber of seconds during which access tokens issued for this resource server from the token endpoint remain valid."]
    pub fn set_token_lifetime(self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.0.data.borrow_mut().token_lifetime = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `token_lifetime_for_web`.\nNumber of seconds during which access tokens issued for this resource server via implicit or hybrid flows remain valid. Cannot be greater than the `token_lifetime` value."]
    pub fn set_token_lifetime_for_web(
        self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.0.data.borrow_mut().token_lifetime_for_web = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Get a reference to the value of field `allow_offline_access` after provisioning.\nIndicates whether refresh tokens can be issued for this resource server."]
    pub fn allow_offline_access(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_offline_access", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `enforce_policies` after provisioning.\nIf this setting is enabled, RBAC authorization policies will be enforced for this API. Role and permission assignments will be evaluated during the login transaction."]
    pub fn enforce_policies(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.enforce_policies", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `identifier` after provisioning.\nUnique identifier for the resource server. Used as the audience parameter for authorization calls. Cannot be changed once set."]
    pub fn identifier(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.identifier", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nFriendly name for the resource server. Cannot include `<` or `>` characters."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `signing_alg` after provisioning.\nAlgorithm used to sign JWTs. Options include `HS256`, `RS256`, and `PS256`."]
    pub fn signing_alg(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.signing_alg", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `skip_consent_for_verifiable_first_party_clients` after provisioning.\nIndicates whether to skip user consent for applications flagged as first party."]
    pub fn skip_consent_for_verifiable_first_party_clients(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!(
                "{}.skip_consent_for_verifiable_first_party_clients",
                self.extract_ref()
            ),
        )
    }

    #[doc = "Get a reference to the value of field `token_dialect` after provisioning.\nDialect of access tokens that should be issued for this resource server. Options include `access_token`, `rfc9068_profile`, `access_token_authz`, and `rfc9068_profile_authz`. `access_token` is a JWT containing standard Auth0 claims. `rfc9068_profile` is a JWT conforming to the IETF JWT Access Token Profile. `access_token_authz` is a JWT containing standard Auth0 claims, including RBAC permissions claims. `rfc9068_profile_authz` is a JWT conforming to the IETF JWT Access Token Profile, including RBAC permissions claims. RBAC permissions claims are available if RBAC (`enforce_policies`) is enabled for this API. For more details, refer to [Access Token Profiles](https://auth0.com/docs/secure/tokens/access-tokens/access-token-profiles)."]
    pub fn token_dialect(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.token_dialect", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `token_lifetime` after provisioning.\nNumber of seconds during which access tokens issued for this resource server from the token endpoint remain valid."]
    pub fn token_lifetime(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.token_lifetime", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `token_lifetime_for_web` after provisioning.\nNumber of seconds during which access tokens issued for this resource server via implicit or hybrid flows remain valid. Cannot be greater than the `token_lifetime` value."]
    pub fn token_lifetime_for_web(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.token_lifetime_for_web", self.extract_ref()),
        )
    }
}

impl terrars::Referable for ResourceServer {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for ResourceServer {}

impl terrars::ToListMappable for ResourceServer {
    type O = terrars::ListRef<ResourceServerRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for ResourceServer_ {
    fn extract_resource_type(&self) -> std::string::String {
        "auth0_resource_server".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildResourceServer {
    pub tf_id: std::string::String,
    #[doc = "Unique identifier for the resource server. Used as the audience parameter for authorization calls. Cannot be changed once set."]
    pub identifier: terrars::PrimField<std::string::String>,
}

impl BuildResourceServer {
    pub fn build(self, stack: &mut terrars::Stack) -> ResourceServer {
        let out = ResourceServer(std::rc::Rc::new(ResourceServer_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(ResourceServerData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                allow_offline_access: core::default::Default::default(),
                enforce_policies: core::default::Default::default(),
                identifier: self.identifier,
                name: core::default::Default::default(),
                signing_alg: core::default::Default::default(),
                skip_consent_for_verifiable_first_party_clients: core::default::Default::default(),
                token_dialect: core::default::Default::default(),
                token_lifetime: core::default::Default::default(),
                token_lifetime_for_web: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct ResourceServerRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for ResourceServerRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl ResourceServerRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `allow_offline_access` after provisioning.\nIndicates whether refresh tokens can be issued for this resource server."]
    pub fn allow_offline_access(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.allow_offline_access", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `enforce_policies` after provisioning.\nIf this setting is enabled, RBAC authorization policies will be enforced for this API. Role and permission assignments will be evaluated during the login transaction."]
    pub fn enforce_policies(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.enforce_policies", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `identifier` after provisioning.\nUnique identifier for the resource server. Used as the audience parameter for authorization calls. Cannot be changed once set."]
    pub fn identifier(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.identifier", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nFriendly name for the resource server. Cannot include `<` or `>` characters."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `signing_alg` after provisioning.\nAlgorithm used to sign JWTs. Options include `HS256`, `RS256`, and `PS256`."]
    pub fn signing_alg(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.signing_alg", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `skip_consent_for_verifiable_first_party_clients` after provisioning.\nIndicates whether to skip user consent for applications flagged as first party."]
    pub fn skip_consent_for_verifiable_first_party_clients(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!(
                "{}.skip_consent_for_verifiable_first_party_clients",
                self.extract_ref()
            ),
        )
    }

    #[doc = "Get a reference to the value of field `token_dialect` after provisioning.\nDialect of access tokens that should be issued for this resource server. Options include `access_token`, `rfc9068_profile`, `access_token_authz`, and `rfc9068_profile_authz`. `access_token` is a JWT containing standard Auth0 claims. `rfc9068_profile` is a JWT conforming to the IETF JWT Access Token Profile. `access_token_authz` is a JWT containing standard Auth0 claims, including RBAC permissions claims. `rfc9068_profile_authz` is a JWT conforming to the IETF JWT Access Token Profile, including RBAC permissions claims. RBAC permissions claims are available if RBAC (`enforce_policies`) is enabled for this API. For more details, refer to [Access Token Profiles](https://auth0.com/docs/secure/tokens/access-tokens/access-token-profiles)."]
    pub fn token_dialect(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.token_dialect", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `token_lifetime` after provisioning.\nNumber of seconds during which access tokens issued for this resource server from the token endpoint remain valid."]
    pub fn token_lifetime(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.token_lifetime", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `token_lifetime_for_web` after provisioning.\nNumber of seconds during which access tokens issued for this resource server via implicit or hybrid flows remain valid. Cannot be greater than the `token_lifetime` value."]
    pub fn token_lifetime_for_web(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.token_lifetime_for_web", self.extract_ref()),
        )
    }
}
