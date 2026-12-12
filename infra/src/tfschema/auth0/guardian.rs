#![allow(non_camel_case_types)]

use super::provider::ProviderAuth0;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct GuardianData_ {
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
    otp: std::option::Option<terrars::PrimField<bool>>,
    policy: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    recovery_code: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    webauthn_platform: std::option::Option<std::vec::Vec<Guardian_WebauthnPlatform>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    webauthn_roaming: std::option::Option<std::vec::Vec<Guardian_WebauthnRoaming>>,
    dynamic: GuardianDynamic,
}

struct Guardian_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<GuardianData_>,
}

#[derive(Clone)]
pub struct Guardian(std::rc::Rc<Guardian_>);

impl Guardian {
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

    #[doc = "Set the field `otp`.\nIndicates whether one time password MFA is enabled."]
    pub fn set_otp(self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.0.data.borrow_mut().otp = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `recovery_code`.\nIndicates whether recovery code MFA is enabled."]
    pub fn set_recovery_code(self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.0.data.borrow_mut().recovery_code = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `webauthn_platform`.\n"]
    pub fn set_webauthn_platform(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<Guardian_WebauthnPlatform>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().webauthn_platform = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.webauthn_platform = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `webauthn_roaming`.\n"]
    pub fn set_webauthn_roaming(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<Guardian_WebauthnRoaming>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().webauthn_roaming = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.webauthn_roaming = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Get a reference to the value of field `otp` after provisioning.\nIndicates whether one time password MFA is enabled."]
    pub fn otp(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.otp", self.extract_ref()))
    }

    #[doc = "Get a reference to the value of field `policy` after provisioning.\nPolicy to use. Available options are `never`, `all-applications` and `confidence-score`."]
    pub fn policy(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.policy", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `recovery_code` after provisioning.\nIndicates whether recovery code MFA is enabled."]
    pub fn recovery_code(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.recovery_code", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `webauthn_platform` after provisioning.\n"]
    pub fn webauthn_platform(&self) -> terrars::ListRef<Guardian_WebauthnPlatformRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.webauthn_platform", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `webauthn_roaming` after provisioning.\n"]
    pub fn webauthn_roaming(&self) -> terrars::ListRef<Guardian_WebauthnRoamingRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.webauthn_roaming", self.extract_ref()),
        )
    }
}

impl terrars::Referable for Guardian {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for Guardian {}

impl terrars::ToListMappable for Guardian {
    type O = terrars::ListRef<GuardianRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for Guardian_ {
    fn extract_resource_type(&self) -> std::string::String {
        "auth0_guardian".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildGuardian {
    pub tf_id: std::string::String,
    #[doc = "Policy to use. Available options are `never`, `all-applications` and `confidence-score`."]
    pub policy: terrars::PrimField<std::string::String>,
}

impl BuildGuardian {
    pub fn build(self, stack: &mut terrars::Stack) -> Guardian {
        let out = Guardian(std::rc::Rc::new(Guardian_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(GuardianData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                otp: core::default::Default::default(),
                policy: self.policy,
                recovery_code: core::default::Default::default(),
                webauthn_platform: core::default::Default::default(),
                webauthn_roaming: core::default::Default::default(),
                dynamic: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct GuardianRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for GuardianRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl GuardianRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `otp` after provisioning.\nIndicates whether one time password MFA is enabled."]
    pub fn otp(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.otp", self.extract_ref()))
    }

    #[doc = "Get a reference to the value of field `policy` after provisioning.\nPolicy to use. Available options are `never`, `all-applications` and `confidence-score`."]
    pub fn policy(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.policy", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `recovery_code` after provisioning.\nIndicates whether recovery code MFA is enabled."]
    pub fn recovery_code(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.recovery_code", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `webauthn_platform` after provisioning.\n"]
    pub fn webauthn_platform(&self) -> terrars::ListRef<Guardian_WebauthnPlatformRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.webauthn_platform", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `webauthn_roaming` after provisioning.\n"]
    pub fn webauthn_roaming(&self) -> terrars::ListRef<Guardian_WebauthnRoamingRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.webauthn_roaming", self.extract_ref()),
        )
    }
}

#[derive(Serialize, Default)]
struct GuardianDynamic {
    webauthn_platform: std::option::Option<terrars::DynamicBlock<Guardian_WebauthnPlatform>>,
    webauthn_roaming: std::option::Option<terrars::DynamicBlock<Guardian_WebauthnRoaming>>,
}

#[derive(Serialize)]
pub struct Guardian_WebauthnPlatform {
    enabled: terrars::PrimField<bool>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    override_relying_party: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    relying_party_identifier: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl Guardian_WebauthnPlatform {
    #[doc = "Set the field `override_relying_party`.\nThe Relying Party is the domain for which the WebAuthn keys will be issued, set to `true` if you are customizing the identifier."]
    pub fn set_override_relying_party(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.override_relying_party = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `relying_party_identifier`.\nThe Relying Party should be a suffix of the custom domain."]
    pub fn set_relying_party_identifier(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.relying_party_identifier = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Guardian_WebauthnPlatform {
    type O = terrars::BlockAssignable<Guardian_WebauthnPlatform>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildGuardian_WebauthnPlatform {
    #[doc = "Indicates whether WebAuthn with FIDO Device Biometrics MFA is enabled."]
    pub enabled: terrars::PrimField<bool>,
}

impl BuildGuardian_WebauthnPlatform {
    pub fn build(self) -> Guardian_WebauthnPlatform {
        Guardian_WebauthnPlatform {
            enabled: self.enabled,
            override_relying_party: core::default::Default::default(),
            relying_party_identifier: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Guardian_WebauthnPlatformRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Guardian_WebauthnPlatformRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Guardian_WebauthnPlatformRef {
        Guardian_WebauthnPlatformRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Guardian_WebauthnPlatformRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `enabled` after provisioning.\nIndicates whether WebAuthn with FIDO Device Biometrics MFA is enabled."]
    pub fn enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.enabled", self.base))
    }

    #[doc = "Get a reference to the value of field `override_relying_party` after provisioning.\nThe Relying Party is the domain for which the WebAuthn keys will be issued, set to `true` if you are customizing the identifier."]
    pub fn override_relying_party(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.override_relying_party", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `relying_party_identifier` after provisioning.\nThe Relying Party should be a suffix of the custom domain."]
    pub fn relying_party_identifier(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.relying_party_identifier", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct Guardian_WebauthnRoaming {
    enabled: terrars::PrimField<bool>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    override_relying_party: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    relying_party_identifier: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    user_verification: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl Guardian_WebauthnRoaming {
    #[doc = "Set the field `override_relying_party`.\nThe Relying Party is the domain for which the WebAuthn keys will be issued, set to `true` if you are customizing the identifier."]
    pub fn set_override_relying_party(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.override_relying_party = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `relying_party_identifier`.\nThe Relying Party should be a suffix of the custom domain."]
    pub fn set_relying_party_identifier(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.relying_party_identifier = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `user_verification`.\nUser verification, one of `discouraged`, `preferred` or `required`."]
    pub fn set_user_verification(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.user_verification = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Guardian_WebauthnRoaming {
    type O = terrars::BlockAssignable<Guardian_WebauthnRoaming>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildGuardian_WebauthnRoaming {
    #[doc = "Indicates whether WebAuthn with FIDO Security Keys MFA is enabled."]
    pub enabled: terrars::PrimField<bool>,
}

impl BuildGuardian_WebauthnRoaming {
    pub fn build(self) -> Guardian_WebauthnRoaming {
        Guardian_WebauthnRoaming {
            enabled: self.enabled,
            override_relying_party: core::default::Default::default(),
            relying_party_identifier: core::default::Default::default(),
            user_verification: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Guardian_WebauthnRoamingRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Guardian_WebauthnRoamingRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Guardian_WebauthnRoamingRef {
        Guardian_WebauthnRoamingRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Guardian_WebauthnRoamingRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `enabled` after provisioning.\nIndicates whether WebAuthn with FIDO Security Keys MFA is enabled."]
    pub fn enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.enabled", self.base))
    }

    #[doc = "Get a reference to the value of field `override_relying_party` after provisioning.\nThe Relying Party is the domain for which the WebAuthn keys will be issued, set to `true` if you are customizing the identifier."]
    pub fn override_relying_party(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.override_relying_party", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `relying_party_identifier` after provisioning.\nThe Relying Party should be a suffix of the custom domain."]
    pub fn relying_party_identifier(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.relying_party_identifier", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `user_verification` after provisioning.\nUser verification, one of `discouraged`, `preferred` or `required`."]
    pub fn user_verification(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.user_verification", self.base),
        )
    }
}
