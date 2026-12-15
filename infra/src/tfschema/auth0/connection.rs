#![allow(non_camel_case_types)]

use super::provider::ProviderAuth0;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct ConnectionData_ {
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
    name: terrars::PrimField<std::string::String>,
    strategy: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    options: std::option::Option<std::vec::Vec<Connection_Options>>,
    dynamic: ConnectionDynamic,
}

struct Connection_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<ConnectionData_>,
}

#[derive(Clone)]
pub struct Connection(std::rc::Rc<Connection_>);

impl Connection {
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

    #[doc = "Set the field `options`.\n"]
    pub fn set_options(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<Connection_Options>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().options = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.options = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nName of the connection. This value is immutable and changing it requires the creation of a new resource."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `strategy` after provisioning.\nType of the connection, which indicates the identity provider."]
    pub fn strategy(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.strategy", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `options` after provisioning.\n"]
    pub fn options(&self) -> terrars::ListRef<Connection_OptionsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.options", self.extract_ref()),
        )
    }
}

impl terrars::Referable for Connection {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for Connection {}

impl terrars::ToListMappable for Connection {
    type O = terrars::ListRef<ConnectionRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for Connection_ {
    fn extract_resource_type(&self) -> std::string::String {
        "auth0_connection".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildConnection {
    pub tf_id: std::string::String,
    #[doc = "Name of the connection. This value is immutable and changing it requires the creation of a new resource."]
    pub name: terrars::PrimField<std::string::String>,
    #[doc = "Type of the connection, which indicates the identity provider."]
    pub strategy: terrars::PrimField<std::string::String>,
}

impl BuildConnection {
    pub fn build(self, stack: &mut terrars::Stack) -> Connection {
        let out = Connection(std::rc::Rc::new(Connection_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(ConnectionData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                name: self.name,
                strategy: self.strategy,
                options: core::default::Default::default(),
                dynamic: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct ConnectionRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for ConnectionRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl ConnectionRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nName of the connection. This value is immutable and changing it requires the creation of a new resource."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `strategy` after provisioning.\nType of the connection, which indicates the identity provider."]
    pub fn strategy(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.strategy", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `options` after provisioning.\n"]
    pub fn options(&self) -> terrars::ListRef<Connection_OptionsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.options", self.extract_ref()),
        )
    }
}

#[derive(Serialize, Default)]
struct ConnectionDynamic {
    options: std::option::Option<terrars::DynamicBlock<Connection_Options>>,
}

#[derive(Serialize)]
pub struct Connection_Options_AuthenticationMethods_EmailOtp {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enabled: std::option::Option<terrars::PrimField<bool>>,
}

impl Connection_Options_AuthenticationMethods_EmailOtp {
    #[doc = "Set the field `enabled`.\nEnables Email OTP authentication"]
    pub fn set_enabled(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.enabled = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Connection_Options_AuthenticationMethods_EmailOtp {
    type O = terrars::BlockAssignable<Connection_Options_AuthenticationMethods_EmailOtp>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_AuthenticationMethods_EmailOtp {}

impl BuildConnection_Options_AuthenticationMethods_EmailOtp {
    pub fn build(self) -> Connection_Options_AuthenticationMethods_EmailOtp {
        Connection_Options_AuthenticationMethods_EmailOtp {
            enabled: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_AuthenticationMethods_EmailOtpRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_AuthenticationMethods_EmailOtpRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Connection_Options_AuthenticationMethods_EmailOtpRef {
        Connection_Options_AuthenticationMethods_EmailOtpRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_AuthenticationMethods_EmailOtpRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `enabled` after provisioning.\nEnables Email OTP authentication"]
    pub fn enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.enabled", self.base))
    }
}

#[derive(Serialize)]
pub struct Connection_Options_AuthenticationMethods_Passkey {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enabled: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    signup_behavior: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl Connection_Options_AuthenticationMethods_Passkey {
    #[doc = "Set the field `enabled`.\nEnables passkey authentication"]
    pub fn set_enabled(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.enabled = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `signup_behavior`.\nSpecifies whether passkey is allowed or blocked during signup flows. Possible values: \"allow\", \"block\". This is an Early Access feature and must be enabled for your tenant before it can be set."]
    pub fn set_signup_behavior(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.signup_behavior = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Connection_Options_AuthenticationMethods_Passkey {
    type O = terrars::BlockAssignable<Connection_Options_AuthenticationMethods_Passkey>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_AuthenticationMethods_Passkey {}

impl BuildConnection_Options_AuthenticationMethods_Passkey {
    pub fn build(self) -> Connection_Options_AuthenticationMethods_Passkey {
        Connection_Options_AuthenticationMethods_Passkey {
            enabled: core::default::Default::default(),
            signup_behavior: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_AuthenticationMethods_PasskeyRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_AuthenticationMethods_PasskeyRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Connection_Options_AuthenticationMethods_PasskeyRef {
        Connection_Options_AuthenticationMethods_PasskeyRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_AuthenticationMethods_PasskeyRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `enabled` after provisioning.\nEnables passkey authentication"]
    pub fn enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.enabled", self.base))
    }

    #[doc = "Get a reference to the value of field `signup_behavior` after provisioning.\nSpecifies whether passkey is allowed or blocked during signup flows. Possible values: \"allow\", \"block\". This is an Early Access feature and must be enabled for your tenant before it can be set."]
    pub fn signup_behavior(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.signup_behavior", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct Connection_Options_AuthenticationMethods_Password {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    api_behavior: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enabled: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    signup_behavior: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl Connection_Options_AuthenticationMethods_Password {
    #[doc = "Set the field `api_behavior`.\nSpecifies whether password is required or optional when creating users via API. Possible values: \"required\", \"optional\". Defaults to \"required\"."]
    pub fn set_api_behavior(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.api_behavior = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `enabled`.\nEnables password authentication"]
    pub fn set_enabled(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.enabled = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `signup_behavior`.\nSpecifies whether password is allowed or blocked during signup flows. Possible values: \"allow\", \"block\". Defaults to \"allow\"."]
    pub fn set_signup_behavior(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.signup_behavior = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Connection_Options_AuthenticationMethods_Password {
    type O = terrars::BlockAssignable<Connection_Options_AuthenticationMethods_Password>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_AuthenticationMethods_Password {}

impl BuildConnection_Options_AuthenticationMethods_Password {
    pub fn build(self) -> Connection_Options_AuthenticationMethods_Password {
        Connection_Options_AuthenticationMethods_Password {
            api_behavior: core::default::Default::default(),
            enabled: core::default::Default::default(),
            signup_behavior: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_AuthenticationMethods_PasswordRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_AuthenticationMethods_PasswordRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Connection_Options_AuthenticationMethods_PasswordRef {
        Connection_Options_AuthenticationMethods_PasswordRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_AuthenticationMethods_PasswordRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `api_behavior` after provisioning.\nSpecifies whether password is required or optional when creating users via API. Possible values: \"required\", \"optional\". Defaults to \"required\"."]
    pub fn api_behavior(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.api_behavior", self.base))
    }

    #[doc = "Get a reference to the value of field `enabled` after provisioning.\nEnables password authentication"]
    pub fn enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.enabled", self.base))
    }

    #[doc = "Get a reference to the value of field `signup_behavior` after provisioning.\nSpecifies whether password is allowed or blocked during signup flows. Possible values: \"allow\", \"block\". Defaults to \"allow\"."]
    pub fn signup_behavior(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.signup_behavior", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct Connection_Options_AuthenticationMethods_PhoneOtp {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enabled: std::option::Option<terrars::PrimField<bool>>,
}

impl Connection_Options_AuthenticationMethods_PhoneOtp {
    #[doc = "Set the field `enabled`.\nEnables Phone OTP authentication"]
    pub fn set_enabled(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.enabled = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Connection_Options_AuthenticationMethods_PhoneOtp {
    type O = terrars::BlockAssignable<Connection_Options_AuthenticationMethods_PhoneOtp>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_AuthenticationMethods_PhoneOtp {}

impl BuildConnection_Options_AuthenticationMethods_PhoneOtp {
    pub fn build(self) -> Connection_Options_AuthenticationMethods_PhoneOtp {
        Connection_Options_AuthenticationMethods_PhoneOtp {
            enabled: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_AuthenticationMethods_PhoneOtpRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_AuthenticationMethods_PhoneOtpRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Connection_Options_AuthenticationMethods_PhoneOtpRef {
        Connection_Options_AuthenticationMethods_PhoneOtpRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_AuthenticationMethods_PhoneOtpRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `enabled` after provisioning.\nEnables Phone OTP authentication"]
    pub fn enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.enabled", self.base))
    }
}

#[derive(Serialize, Default)]
struct Connection_Options_AuthenticationMethodsDynamic {
    email_otp: std::option::Option<
        terrars::DynamicBlock<Connection_Options_AuthenticationMethods_EmailOtp>,
    >,
    passkey: std::option::Option<
        terrars::DynamicBlock<Connection_Options_AuthenticationMethods_Passkey>,
    >,
    password: std::option::Option<
        terrars::DynamicBlock<Connection_Options_AuthenticationMethods_Password>,
    >,
    phone_otp: std::option::Option<
        terrars::DynamicBlock<Connection_Options_AuthenticationMethods_PhoneOtp>,
    >,
}

#[derive(Serialize)]
pub struct Connection_Options_AuthenticationMethods {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    email_otp:
        std::option::Option<std::vec::Vec<Connection_Options_AuthenticationMethods_EmailOtp>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    passkey: std::option::Option<std::vec::Vec<Connection_Options_AuthenticationMethods_Passkey>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    password: std::option::Option<std::vec::Vec<Connection_Options_AuthenticationMethods_Password>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    phone_otp:
        std::option::Option<std::vec::Vec<Connection_Options_AuthenticationMethods_PhoneOtp>>,
    dynamic: Connection_Options_AuthenticationMethodsDynamic,
}

impl Connection_Options_AuthenticationMethods {
    #[doc = "Set the field `email_otp`.\n"]
    pub fn set_email_otp(
        mut self,
        v: impl std::convert::Into<
            terrars::BlockAssignable<Connection_Options_AuthenticationMethods_EmailOtp>,
        >,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.email_otp = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.email_otp = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `passkey`.\n"]
    pub fn set_passkey(
        mut self,
        v: impl std::convert::Into<
            terrars::BlockAssignable<Connection_Options_AuthenticationMethods_Passkey>,
        >,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.passkey = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.passkey = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `password`.\n"]
    pub fn set_password(
        mut self,
        v: impl std::convert::Into<
            terrars::BlockAssignable<Connection_Options_AuthenticationMethods_Password>,
        >,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.password = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.password = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `phone_otp`.\n"]
    pub fn set_phone_otp(
        mut self,
        v: impl std::convert::Into<
            terrars::BlockAssignable<Connection_Options_AuthenticationMethods_PhoneOtp>,
        >,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.phone_otp = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.phone_otp = std::option::Option::Some(d);
            }
        }
        self
    }
}

impl terrars::ToListMappable for Connection_Options_AuthenticationMethods {
    type O = terrars::BlockAssignable<Connection_Options_AuthenticationMethods>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_AuthenticationMethods {}

impl BuildConnection_Options_AuthenticationMethods {
    pub fn build(self) -> Connection_Options_AuthenticationMethods {
        Connection_Options_AuthenticationMethods {
            email_otp: core::default::Default::default(),
            passkey: core::default::Default::default(),
            password: core::default::Default::default(),
            phone_otp: core::default::Default::default(),
            dynamic: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_AuthenticationMethodsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_AuthenticationMethodsRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Connection_Options_AuthenticationMethodsRef {
        Connection_Options_AuthenticationMethodsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_AuthenticationMethodsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `email_otp` after provisioning.\n"]
    pub fn email_otp(
        &self,
    ) -> terrars::ListRef<Connection_Options_AuthenticationMethods_EmailOtpRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.email_otp", self.base))
    }

    #[doc = "Get a reference to the value of field `passkey` after provisioning.\n"]
    pub fn passkey(&self) -> terrars::ListRef<Connection_Options_AuthenticationMethods_PasskeyRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.passkey", self.base))
    }

    #[doc = "Get a reference to the value of field `password` after provisioning.\n"]
    pub fn password(
        &self,
    ) -> terrars::ListRef<Connection_Options_AuthenticationMethods_PasswordRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.password", self.base))
    }

    #[doc = "Get a reference to the value of field `phone_otp` after provisioning.\n"]
    pub fn phone_otp(
        &self,
    ) -> terrars::ListRef<Connection_Options_AuthenticationMethods_PhoneOtpRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.phone_otp", self.base))
    }
}

#[derive(Serialize)]
pub struct Connection_Options_Mfa {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    active: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    return_enroll_settings: std::option::Option<terrars::PrimField<bool>>,
}

impl Connection_Options_Mfa {
    #[doc = "Set the field `active`.\nIndicates whether multifactor authentication is enabled for this connection."]
    pub fn set_active(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.active = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `return_enroll_settings`.\nIndicates whether multifactor authentication enrollment settings will be returned."]
    pub fn set_return_enroll_settings(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.return_enroll_settings = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Connection_Options_Mfa {
    type O = terrars::BlockAssignable<Connection_Options_Mfa>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_Mfa {}

impl BuildConnection_Options_Mfa {
    pub fn build(self) -> Connection_Options_Mfa {
        Connection_Options_Mfa {
            active: core::default::Default::default(),
            return_enroll_settings: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_MfaRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_MfaRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Connection_Options_MfaRef {
        Connection_Options_MfaRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_MfaRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `active` after provisioning.\nIndicates whether multifactor authentication is enabled for this connection."]
    pub fn active(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.active", self.base))
    }

    #[doc = "Get a reference to the value of field `return_enroll_settings` after provisioning.\nIndicates whether multifactor authentication enrollment settings will be returned."]
    pub fn return_enroll_settings(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.return_enroll_settings", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct Connection_Options_PasskeyOptions {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    challenge_ui: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    local_enrollment_enabled: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    progressive_enrollment_enabled: std::option::Option<terrars::PrimField<bool>>,
}

impl Connection_Options_PasskeyOptions {
    #[doc = "Set the field `challenge_ui`.\nControls the UI used to challenge the user for their passkey"]
    pub fn set_challenge_ui(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.challenge_ui = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `local_enrollment_enabled`.\nEnables or disables enrollment prompt for local passkey when user authenticates using a cross-device passkey for the connection"]
    pub fn set_local_enrollment_enabled(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.local_enrollment_enabled = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `progressive_enrollment_enabled`.\nEnables or disables progressive enrollment of passkeys for the connection"]
    pub fn set_progressive_enrollment_enabled(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.progressive_enrollment_enabled = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Connection_Options_PasskeyOptions {
    type O = terrars::BlockAssignable<Connection_Options_PasskeyOptions>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_PasskeyOptions {}

impl BuildConnection_Options_PasskeyOptions {
    pub fn build(self) -> Connection_Options_PasskeyOptions {
        Connection_Options_PasskeyOptions {
            challenge_ui: core::default::Default::default(),
            local_enrollment_enabled: core::default::Default::default(),
            progressive_enrollment_enabled: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_PasskeyOptionsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_PasskeyOptionsRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Connection_Options_PasskeyOptionsRef {
        Connection_Options_PasskeyOptionsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_PasskeyOptionsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `challenge_ui` after provisioning.\nControls the UI used to challenge the user for their passkey"]
    pub fn challenge_ui(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.challenge_ui", self.base))
    }

    #[doc = "Get a reference to the value of field `local_enrollment_enabled` after provisioning.\nEnables or disables enrollment prompt for local passkey when user authenticates using a cross-device passkey for the connection"]
    pub fn local_enrollment_enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.local_enrollment_enabled", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `progressive_enrollment_enabled` after provisioning.\nEnables or disables progressive enrollment of passkeys for the connection"]
    pub fn progressive_enrollment_enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.progressive_enrollment_enabled", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct Connection_Options_PasswordComplexityOptions {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    min_length: std::option::Option<terrars::PrimField<f64>>,
}

impl Connection_Options_PasswordComplexityOptions {
    #[doc = "Set the field `min_length`.\nMinimum number of characters allowed in passwords."]
    pub fn set_min_length(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.min_length = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Connection_Options_PasswordComplexityOptions {
    type O = terrars::BlockAssignable<Connection_Options_PasswordComplexityOptions>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_PasswordComplexityOptions {}

impl BuildConnection_Options_PasswordComplexityOptions {
    pub fn build(self) -> Connection_Options_PasswordComplexityOptions {
        Connection_Options_PasswordComplexityOptions {
            min_length: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_PasswordComplexityOptionsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_PasswordComplexityOptionsRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Connection_Options_PasswordComplexityOptionsRef {
        Connection_Options_PasswordComplexityOptionsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_PasswordComplexityOptionsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `min_length` after provisioning.\nMinimum number of characters allowed in passwords."]
    pub fn min_length(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.min_length", self.base))
    }
}

#[derive(Serialize)]
pub struct Connection_Options_PasswordDictionary {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    dictionary: std::option::Option<terrars::SetField<terrars::PrimField<std::string::String>>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enable: std::option::Option<terrars::PrimField<bool>>,
}

impl Connection_Options_PasswordDictionary {
    #[doc = "Set the field `dictionary`.\nCustomized contents of the password dictionary. By default, the password dictionary contains a list of the [10,000 most common passwords](https://github.com/danielmiessler/SecLists/blob/master/Passwords/Common-Credentials/10k-most-common.txt); your customized content is used in addition to the default password dictionary. Matching is not case-sensitive."]
    pub fn set_dictionary(
        mut self,
        v: impl std::convert::Into<terrars::SetField<terrars::PrimField<std::string::String>>>,
    ) -> Self {
        self.dictionary = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `enable`.\nIndicates whether the password dictionary check is enabled for this connection."]
    pub fn set_enable(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.enable = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Connection_Options_PasswordDictionary {
    type O = terrars::BlockAssignable<Connection_Options_PasswordDictionary>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_PasswordDictionary {}

impl BuildConnection_Options_PasswordDictionary {
    pub fn build(self) -> Connection_Options_PasswordDictionary {
        Connection_Options_PasswordDictionary {
            dictionary: core::default::Default::default(),
            enable: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_PasswordDictionaryRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_PasswordDictionaryRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Connection_Options_PasswordDictionaryRef {
        Connection_Options_PasswordDictionaryRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_PasswordDictionaryRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `dictionary` after provisioning.\nCustomized contents of the password dictionary. By default, the password dictionary contains a list of the [10,000 most common passwords](https://github.com/danielmiessler/SecLists/blob/master/Passwords/Common-Credentials/10k-most-common.txt); your customized content is used in addition to the default password dictionary. Matching is not case-sensitive."]
    pub fn dictionary(&self) -> terrars::SetRef<terrars::PrimExpr<std::string::String>> {
        terrars::SetRef::new(self.shared().clone(), format!("{}.dictionary", self.base))
    }

    #[doc = "Get a reference to the value of field `enable` after provisioning.\nIndicates whether the password dictionary check is enabled for this connection."]
    pub fn enable(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.enable", self.base))
    }
}

#[derive(Serialize)]
pub struct Connection_Options_PasswordHistory {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enable: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    size: std::option::Option<terrars::PrimField<f64>>,
}

impl Connection_Options_PasswordHistory {
    #[doc = "Set the field `enable`.\n"]
    pub fn set_enable(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.enable = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `size`.\n"]
    pub fn set_size(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.size = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Connection_Options_PasswordHistory {
    type O = terrars::BlockAssignable<Connection_Options_PasswordHistory>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_PasswordHistory {}

impl BuildConnection_Options_PasswordHistory {
    pub fn build(self) -> Connection_Options_PasswordHistory {
        Connection_Options_PasswordHistory {
            enable: core::default::Default::default(),
            size: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_PasswordHistoryRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_PasswordHistoryRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Connection_Options_PasswordHistoryRef {
        Connection_Options_PasswordHistoryRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_PasswordHistoryRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `enable` after provisioning.\n"]
    pub fn enable(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.enable", self.base))
    }

    #[doc = "Get a reference to the value of field `size` after provisioning.\n"]
    pub fn size(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.size", self.base))
    }
}

#[derive(Serialize)]
pub struct Connection_Options_PasswordNoPersonalInfo {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enable: std::option::Option<terrars::PrimField<bool>>,
}

impl Connection_Options_PasswordNoPersonalInfo {
    #[doc = "Set the field `enable`.\n"]
    pub fn set_enable(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.enable = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Connection_Options_PasswordNoPersonalInfo {
    type O = terrars::BlockAssignable<Connection_Options_PasswordNoPersonalInfo>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options_PasswordNoPersonalInfo {}

impl BuildConnection_Options_PasswordNoPersonalInfo {
    pub fn build(self) -> Connection_Options_PasswordNoPersonalInfo {
        Connection_Options_PasswordNoPersonalInfo {
            enable: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_Options_PasswordNoPersonalInfoRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_Options_PasswordNoPersonalInfoRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Connection_Options_PasswordNoPersonalInfoRef {
        Connection_Options_PasswordNoPersonalInfoRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_Options_PasswordNoPersonalInfoRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `enable` after provisioning.\n"]
    pub fn enable(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.enable", self.base))
    }
}

#[derive(Serialize, Default)]
struct Connection_OptionsDynamic {
    authentication_methods:
        std::option::Option<terrars::DynamicBlock<Connection_Options_AuthenticationMethods>>,
    mfa: std::option::Option<terrars::DynamicBlock<Connection_Options_Mfa>>,
    passkey_options: std::option::Option<terrars::DynamicBlock<Connection_Options_PasskeyOptions>>,
    password_complexity_options:
        std::option::Option<terrars::DynamicBlock<Connection_Options_PasswordComplexityOptions>>,
    password_dictionary:
        std::option::Option<terrars::DynamicBlock<Connection_Options_PasswordDictionary>>,
    password_history:
        std::option::Option<terrars::DynamicBlock<Connection_Options_PasswordHistory>>,
    password_no_personal_info:
        std::option::Option<terrars::DynamicBlock<Connection_Options_PasswordNoPersonalInfo>>,
}

#[derive(Serialize)]
pub struct Connection_Options {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    brute_force_protection: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    disable_self_service_change_password: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    disable_signup: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    import_mode: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    password_policy: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    requires_username: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    strategy_version: std::option::Option<terrars::PrimField<f64>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    authentication_methods:
        std::option::Option<std::vec::Vec<Connection_Options_AuthenticationMethods>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    mfa: std::option::Option<std::vec::Vec<Connection_Options_Mfa>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    passkey_options: std::option::Option<std::vec::Vec<Connection_Options_PasskeyOptions>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    password_complexity_options:
        std::option::Option<std::vec::Vec<Connection_Options_PasswordComplexityOptions>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    password_dictionary: std::option::Option<std::vec::Vec<Connection_Options_PasswordDictionary>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    password_history: std::option::Option<std::vec::Vec<Connection_Options_PasswordHistory>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    password_no_personal_info:
        std::option::Option<std::vec::Vec<Connection_Options_PasswordNoPersonalInfo>>,
    dynamic: Connection_OptionsDynamic,
}

impl Connection_Options {
    #[doc = "Set the field `brute_force_protection`.\nIndicates whether to enable brute force protection, which will limit the number of signups and failed logins from a suspicious IP address."]
    pub fn set_brute_force_protection(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.brute_force_protection = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `disable_self_service_change_password`.\nIndicates whether to remove the forgot password link within the New Universal Login."]
    pub fn set_disable_self_service_change_password(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.disable_self_service_change_password = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `disable_signup`.\nIndicates whether to allow user sign-ups to your application."]
    pub fn set_disable_signup(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.disable_signup = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `import_mode`.\nIndicates whether you have a legacy user store and want to gradually migrate those users to the Auth0 user store."]
    pub fn set_import_mode(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.import_mode = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `password_policy`.\nIndicates level of password strength to enforce during authentication. A strong password policy will make it difficult, if not improbable, for someone to guess a password through either manual or automated means. Options include `none`, `low`, `fair`, `good`, `excellent`."]
    pub fn set_password_policy(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.password_policy = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `requires_username`.\nIndicates whether the user is required to provide a username in addition to an email address."]
    pub fn set_requires_username(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.requires_username = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `strategy_version`.\nVersion 1 is deprecated, use version 2."]
    pub fn set_strategy_version(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.strategy_version = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `authentication_methods`.\n"]
    pub fn set_authentication_methods(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<Connection_Options_AuthenticationMethods>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.authentication_methods = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.authentication_methods = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `mfa`.\n"]
    pub fn set_mfa(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<Connection_Options_Mfa>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.mfa = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.mfa = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `passkey_options`.\n"]
    pub fn set_passkey_options(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<Connection_Options_PasskeyOptions>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.passkey_options = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.passkey_options = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `password_complexity_options`.\n"]
    pub fn set_password_complexity_options(
        mut self,
        v: impl std::convert::Into<
            terrars::BlockAssignable<Connection_Options_PasswordComplexityOptions>,
        >,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.password_complexity_options = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.password_complexity_options = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `password_dictionary`.\n"]
    pub fn set_password_dictionary(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<Connection_Options_PasswordDictionary>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.password_dictionary = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.password_dictionary = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `password_history`.\n"]
    pub fn set_password_history(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<Connection_Options_PasswordHistory>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.password_history = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.password_history = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `password_no_personal_info`.\n"]
    pub fn set_password_no_personal_info(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<Connection_Options_PasswordNoPersonalInfo>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.password_no_personal_info = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.password_no_personal_info = std::option::Option::Some(d);
            }
        }
        self
    }
}

impl terrars::ToListMappable for Connection_Options {
    type O = terrars::BlockAssignable<Connection_Options>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildConnection_Options {}

impl BuildConnection_Options {
    pub fn build(self) -> Connection_Options {
        Connection_Options {
            brute_force_protection: core::default::Default::default(),
            disable_self_service_change_password: core::default::Default::default(),
            disable_signup: core::default::Default::default(),
            import_mode: core::default::Default::default(),
            password_policy: core::default::Default::default(),
            requires_username: core::default::Default::default(),
            strategy_version: core::default::Default::default(),
            authentication_methods: core::default::Default::default(),
            mfa: core::default::Default::default(),
            passkey_options: core::default::Default::default(),
            password_complexity_options: core::default::Default::default(),
            password_dictionary: core::default::Default::default(),
            password_history: core::default::Default::default(),
            password_no_personal_info: core::default::Default::default(),
            dynamic: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Connection_OptionsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Connection_OptionsRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Connection_OptionsRef {
        Connection_OptionsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Connection_OptionsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `brute_force_protection` after provisioning.\nIndicates whether to enable brute force protection, which will limit the number of signups and failed logins from a suspicious IP address."]
    pub fn brute_force_protection(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.brute_force_protection", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `disable_self_service_change_password` after provisioning.\nIndicates whether to remove the forgot password link within the New Universal Login."]
    pub fn disable_self_service_change_password(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.disable_self_service_change_password", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `disable_signup` after provisioning.\nIndicates whether to allow user sign-ups to your application."]
    pub fn disable_signup(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.disable_signup", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `import_mode` after provisioning.\nIndicates whether you have a legacy user store and want to gradually migrate those users to the Auth0 user store."]
    pub fn import_mode(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.import_mode", self.base))
    }

    #[doc = "Get a reference to the value of field `password_policy` after provisioning.\nIndicates level of password strength to enforce during authentication. A strong password policy will make it difficult, if not improbable, for someone to guess a password through either manual or automated means. Options include `none`, `low`, `fair`, `good`, `excellent`."]
    pub fn password_policy(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.password_policy", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `requires_username` after provisioning.\nIndicates whether the user is required to provide a username in addition to an email address."]
    pub fn requires_username(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.requires_username", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `strategy_version` after provisioning.\nVersion 1 is deprecated, use version 2."]
    pub fn strategy_version(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.strategy_version", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `authentication_methods` after provisioning.\n"]
    pub fn authentication_methods(
        &self,
    ) -> terrars::ListRef<Connection_Options_AuthenticationMethodsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.authentication_methods", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `mfa` after provisioning.\n"]
    pub fn mfa(&self) -> terrars::ListRef<Connection_Options_MfaRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.mfa", self.base))
    }

    #[doc = "Get a reference to the value of field `passkey_options` after provisioning.\n"]
    pub fn passkey_options(&self) -> terrars::ListRef<Connection_Options_PasskeyOptionsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.passkey_options", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `password_complexity_options` after provisioning.\n"]
    pub fn password_complexity_options(
        &self,
    ) -> terrars::ListRef<Connection_Options_PasswordComplexityOptionsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.password_complexity_options", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `password_dictionary` after provisioning.\n"]
    pub fn password_dictionary(
        &self,
    ) -> terrars::ListRef<Connection_Options_PasswordDictionaryRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.password_dictionary", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `password_history` after provisioning.\n"]
    pub fn password_history(&self) -> terrars::ListRef<Connection_Options_PasswordHistoryRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.password_history", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `password_no_personal_info` after provisioning.\n"]
    pub fn password_no_personal_info(
        &self,
    ) -> terrars::ListRef<Connection_Options_PasswordNoPersonalInfoRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.password_no_personal_info", self.base),
        )
    }
}
