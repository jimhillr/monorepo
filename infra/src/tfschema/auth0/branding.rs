#![allow(non_camel_case_types)]

use super::provider::ProviderAuth0;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct BrandingData_ {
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
    favicon_url: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    logo_url: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    colors: std::option::Option<std::vec::Vec<Branding_Colors>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    universal_login: std::option::Option<std::vec::Vec<Branding_UniversalLogin>>,
    dynamic: BrandingDynamic,
}

struct Branding_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<BrandingData_>,
}

#[derive(Clone)]
pub struct Branding(std::rc::Rc<Branding_>);

impl Branding {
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

    #[doc = "Set the field `favicon_url`.\nURL for the favicon."]
    pub fn set_favicon_url(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().favicon_url = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `logo_url`.\nURL of logo for branding."]
    pub fn set_logo_url(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().logo_url = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `colors`.\n"]
    pub fn set_colors(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<Branding_Colors>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().colors = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.colors = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `universal_login`.\n"]
    pub fn set_universal_login(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<Branding_UniversalLogin>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().universal_login = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.universal_login = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Get a reference to the value of field `favicon_url` after provisioning.\nURL for the favicon."]
    pub fn favicon_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.favicon_url", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `logo_url` after provisioning.\nURL of logo for branding."]
    pub fn logo_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.logo_url", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `colors` after provisioning.\n"]
    pub fn colors(&self) -> terrars::ListRef<Branding_ColorsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.colors", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `universal_login` after provisioning.\n"]
    pub fn universal_login(&self) -> terrars::ListRef<Branding_UniversalLoginRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.universal_login", self.extract_ref()),
        )
    }
}

impl terrars::Referable for Branding {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for Branding {}

impl terrars::ToListMappable for Branding {
    type O = terrars::ListRef<BrandingRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for Branding_ {
    fn extract_resource_type(&self) -> std::string::String {
        "auth0_branding".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildBranding {
    pub tf_id: std::string::String,
}

impl BuildBranding {
    pub fn build(self, stack: &mut terrars::Stack) -> Branding {
        let out = Branding(std::rc::Rc::new(Branding_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(BrandingData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                favicon_url: core::default::Default::default(),
                logo_url: core::default::Default::default(),
                colors: core::default::Default::default(),
                universal_login: core::default::Default::default(),
                dynamic: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct BrandingRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl BrandingRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `favicon_url` after provisioning.\nURL for the favicon."]
    pub fn favicon_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.favicon_url", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `logo_url` after provisioning.\nURL of logo for branding."]
    pub fn logo_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.logo_url", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `colors` after provisioning.\n"]
    pub fn colors(&self) -> terrars::ListRef<Branding_ColorsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.colors", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `universal_login` after provisioning.\n"]
    pub fn universal_login(&self) -> terrars::ListRef<Branding_UniversalLoginRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.universal_login", self.extract_ref()),
        )
    }
}

#[derive(Serialize, Default)]
struct BrandingDynamic {
    colors: std::option::Option<terrars::DynamicBlock<Branding_Colors>>,
    universal_login: std::option::Option<terrars::DynamicBlock<Branding_UniversalLogin>>,
}

#[derive(Serialize)]
pub struct Branding_Colors {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    page_background: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    primary: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl Branding_Colors {
    #[doc = "Set the field `page_background`.\nBackground color of login pages in hexadecimal."]
    pub fn set_page_background(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.page_background = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `primary`.\nPrimary button background color in hexadecimal."]
    pub fn set_primary(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.primary = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Branding_Colors {
    type O = terrars::BlockAssignable<Branding_Colors>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBranding_Colors {}

impl BuildBranding_Colors {
    pub fn build(self) -> Branding_Colors {
        Branding_Colors {
            page_background: core::default::Default::default(),
            primary: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Branding_ColorsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Branding_ColorsRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Branding_ColorsRef {
        Branding_ColorsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Branding_ColorsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `page_background` after provisioning.\nBackground color of login pages in hexadecimal."]
    pub fn page_background(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.page_background", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `primary` after provisioning.\nPrimary button background color in hexadecimal."]
    pub fn primary(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.primary", self.base))
    }
}

#[derive(Serialize)]
pub struct Branding_UniversalLogin {
    body: terrars::PrimField<std::string::String>,
}

impl Branding_UniversalLogin {}

impl terrars::ToListMappable for Branding_UniversalLogin {
    type O = terrars::BlockAssignable<Branding_UniversalLogin>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBranding_UniversalLogin {
    #[doc = "The html template for the New Universal Login Experience."]
    pub body: terrars::PrimField<std::string::String>,
}

impl BuildBranding_UniversalLogin {
    pub fn build(self) -> Branding_UniversalLogin {
        Branding_UniversalLogin { body: self.body }
    }
}

#[allow(dead_code)]
pub struct Branding_UniversalLoginRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Branding_UniversalLoginRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Branding_UniversalLoginRef {
        Branding_UniversalLoginRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Branding_UniversalLoginRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `body` after provisioning.\nThe html template for the New Universal Login Experience."]
    pub fn body(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.body", self.base))
    }
}
