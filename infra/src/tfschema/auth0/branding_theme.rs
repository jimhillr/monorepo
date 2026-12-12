#![allow(non_camel_case_types)]

use super::provider::ProviderAuth0;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct BrandingThemeData_ {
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
    display_name: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    borders: std::option::Option<std::vec::Vec<BrandingTheme_Borders>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    colors: std::option::Option<std::vec::Vec<BrandingTheme_Colors>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    fonts: std::option::Option<std::vec::Vec<BrandingTheme_Fonts>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    page_background: std::option::Option<std::vec::Vec<BrandingTheme_PageBackground>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    widget: std::option::Option<std::vec::Vec<BrandingTheme_Widget>>,
    dynamic: BrandingThemeDynamic,
}

struct BrandingTheme_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<BrandingThemeData_>,
}

#[derive(Clone)]
pub struct BrandingTheme(std::rc::Rc<BrandingTheme_>);

impl BrandingTheme {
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

    #[doc = "Set the field `display_name`.\nThe display name for the branding theme."]
    pub fn set_display_name(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().display_name = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `borders`.\n"]
    pub fn set_borders(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_Borders>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().borders = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.borders = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `colors`.\n"]
    pub fn set_colors(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_Colors>>,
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

    #[doc = "Set the field `fonts`.\n"]
    pub fn set_fonts(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_Fonts>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().fonts = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.fonts = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `page_background`.\n"]
    pub fn set_page_background(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_PageBackground>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().page_background = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.page_background = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `widget`.\n"]
    pub fn set_widget(
        self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_Widget>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.0.data.borrow_mut().widget = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.0.data.borrow_mut().dynamic.widget = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Get a reference to the value of field `display_name` after provisioning.\nThe display name for the branding theme."]
    pub fn display_name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.display_name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `borders` after provisioning.\n"]
    pub fn borders(&self) -> terrars::ListRef<BrandingTheme_BordersRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.borders", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `colors` after provisioning.\n"]
    pub fn colors(&self) -> terrars::ListRef<BrandingTheme_ColorsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.colors", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `fonts` after provisioning.\n"]
    pub fn fonts(&self) -> terrars::ListRef<BrandingTheme_FontsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.fonts", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `page_background` after provisioning.\n"]
    pub fn page_background(&self) -> terrars::ListRef<BrandingTheme_PageBackgroundRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.page_background", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `widget` after provisioning.\n"]
    pub fn widget(&self) -> terrars::ListRef<BrandingTheme_WidgetRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.widget", self.extract_ref()),
        )
    }
}

impl terrars::Referable for BrandingTheme {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for BrandingTheme {}

impl terrars::ToListMappable for BrandingTheme {
    type O = terrars::ListRef<BrandingThemeRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for BrandingTheme_ {
    fn extract_resource_type(&self) -> std::string::String {
        "auth0_branding_theme".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildBrandingTheme {
    pub tf_id: std::string::String,
}

impl BuildBrandingTheme {
    pub fn build(self, stack: &mut terrars::Stack) -> BrandingTheme {
        let out = BrandingTheme(std::rc::Rc::new(BrandingTheme_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(BrandingThemeData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                display_name: core::default::Default::default(),
                borders: core::default::Default::default(),
                colors: core::default::Default::default(),
                fonts: core::default::Default::default(),
                page_background: core::default::Default::default(),
                widget: core::default::Default::default(),
                dynamic: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct BrandingThemeRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingThemeRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl BrandingThemeRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `display_name` after provisioning.\nThe display name for the branding theme."]
    pub fn display_name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.display_name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `borders` after provisioning.\n"]
    pub fn borders(&self) -> terrars::ListRef<BrandingTheme_BordersRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.borders", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `colors` after provisioning.\n"]
    pub fn colors(&self) -> terrars::ListRef<BrandingTheme_ColorsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.colors", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `fonts` after provisioning.\n"]
    pub fn fonts(&self) -> terrars::ListRef<BrandingTheme_FontsRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.fonts", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `page_background` after provisioning.\n"]
    pub fn page_background(&self) -> terrars::ListRef<BrandingTheme_PageBackgroundRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.page_background", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `widget` after provisioning.\n"]
    pub fn widget(&self) -> terrars::ListRef<BrandingTheme_WidgetRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.widget", self.extract_ref()),
        )
    }
}

#[derive(Serialize, Default)]
struct BrandingThemeDynamic {
    borders: std::option::Option<terrars::DynamicBlock<BrandingTheme_Borders>>,
    colors: std::option::Option<terrars::DynamicBlock<BrandingTheme_Colors>>,
    fonts: std::option::Option<terrars::DynamicBlock<BrandingTheme_Fonts>>,
    page_background: std::option::Option<terrars::DynamicBlock<BrandingTheme_PageBackground>>,
    widget: std::option::Option<terrars::DynamicBlock<BrandingTheme_Widget>>,
}

#[derive(Serialize)]
pub struct BrandingTheme_Borders {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    button_border_radius: std::option::Option<terrars::PrimField<f64>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    button_border_weight: std::option::Option<terrars::PrimField<f64>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    buttons_style: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    input_border_radius: std::option::Option<terrars::PrimField<f64>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    input_border_weight: std::option::Option<terrars::PrimField<f64>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    inputs_style: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    show_widget_shadow: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    widget_border_weight: std::option::Option<terrars::PrimField<f64>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    widget_corner_radius: std::option::Option<terrars::PrimField<f64>>,
}

impl BrandingTheme_Borders {
    #[doc = "Set the field `button_border_radius`.\nButton border radius. Value needs to be between `1` and `10`. Defaults to `3.0`."]
    pub fn set_button_border_radius(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.button_border_radius = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `button_border_weight`.\nButton border weight. Value needs to be between `0` and `10`. Defaults to `1.0`."]
    pub fn set_button_border_weight(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.button_border_weight = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `buttons_style`.\nButtons style. Available options: `pill`, `rounded`, `sharp`. Defaults to `rounded`."]
    pub fn set_buttons_style(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.buttons_style = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `input_border_radius`.\nInput border radius. Value needs to be between `0` and `10`. Defaults to `3.0`."]
    pub fn set_input_border_radius(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.input_border_radius = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `input_border_weight`.\nInput border weight. Value needs to be between `0` and `3`. Defaults to `1.0`."]
    pub fn set_input_border_weight(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.input_border_weight = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `inputs_style`.\nInputs style. Available options: `pill`, `rounded`, `sharp`. Defaults to `rounded`."]
    pub fn set_inputs_style(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.inputs_style = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `show_widget_shadow`.\nShow widget shadow. Defaults to `true`."]
    pub fn set_show_widget_shadow(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.show_widget_shadow = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `widget_border_weight`.\nWidget border weight. Value needs to be between `0` and `10`. Defaults to `0.0`."]
    pub fn set_widget_border_weight(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.widget_border_weight = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `widget_corner_radius`.\nWidget corner radius. Value needs to be between `0` and `50`. Defaults to `5.0`."]
    pub fn set_widget_corner_radius(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.widget_corner_radius = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_Borders {
    type O = terrars::BlockAssignable<BrandingTheme_Borders>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_Borders {}

impl BuildBrandingTheme_Borders {
    pub fn build(self) -> BrandingTheme_Borders {
        BrandingTheme_Borders {
            button_border_radius: core::default::Default::default(),
            button_border_weight: core::default::Default::default(),
            buttons_style: core::default::Default::default(),
            input_border_radius: core::default::Default::default(),
            input_border_weight: core::default::Default::default(),
            inputs_style: core::default::Default::default(),
            show_widget_shadow: core::default::Default::default(),
            widget_border_weight: core::default::Default::default(),
            widget_corner_radius: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_BordersRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_BordersRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> BrandingTheme_BordersRef {
        BrandingTheme_BordersRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_BordersRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `button_border_radius` after provisioning.\nButton border radius. Value needs to be between `1` and `10`. Defaults to `3.0`."]
    pub fn button_border_radius(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.button_border_radius", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `button_border_weight` after provisioning.\nButton border weight. Value needs to be between `0` and `10`. Defaults to `1.0`."]
    pub fn button_border_weight(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.button_border_weight", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `buttons_style` after provisioning.\nButtons style. Available options: `pill`, `rounded`, `sharp`. Defaults to `rounded`."]
    pub fn buttons_style(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.buttons_style", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `input_border_radius` after provisioning.\nInput border radius. Value needs to be between `0` and `10`. Defaults to `3.0`."]
    pub fn input_border_radius(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.input_border_radius", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `input_border_weight` after provisioning.\nInput border weight. Value needs to be between `0` and `3`. Defaults to `1.0`."]
    pub fn input_border_weight(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.input_border_weight", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `inputs_style` after provisioning.\nInputs style. Available options: `pill`, `rounded`, `sharp`. Defaults to `rounded`."]
    pub fn inputs_style(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.inputs_style", self.base))
    }

    #[doc = "Get a reference to the value of field `show_widget_shadow` after provisioning.\nShow widget shadow. Defaults to `true`."]
    pub fn show_widget_shadow(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.show_widget_shadow", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `widget_border_weight` after provisioning.\nWidget border weight. Value needs to be between `0` and `10`. Defaults to `0.0`."]
    pub fn widget_border_weight(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.widget_border_weight", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `widget_corner_radius` after provisioning.\nWidget corner radius. Value needs to be between `0` and `50`. Defaults to `5.0`."]
    pub fn widget_corner_radius(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.widget_corner_radius", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct BrandingTheme_Colors {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    base_focus_color: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    base_hover_color: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    body_text: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    captcha_widget_theme: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    error: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    header: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    icons: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    input_background: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    input_border: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    input_filled_text: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    input_labels_placeholders: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    links_focused_components: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    primary_button: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    primary_button_label: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    read_only_background: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    secondary_button_border: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    secondary_button_label: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    success: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    widget_background: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    widget_border: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl BrandingTheme_Colors {
    #[doc = "Set the field `base_focus_color`.\nBase focus color. Defaults to `#635dff`."]
    pub fn set_base_focus_color(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.base_focus_color = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `base_hover_color`.\nBase hover color. Defaults to `#000000`."]
    pub fn set_base_hover_color(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.base_hover_color = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `body_text`.\nBody text. Defaults to `#1e212a`."]
    pub fn set_body_text(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.body_text = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `captcha_widget_theme`.\nCaptcha Widget Theme."]
    pub fn set_captcha_widget_theme(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.captcha_widget_theme = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `error`.\nError. Defaults to `#d03c38`."]
    pub fn set_error(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.error = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `header`.\nHeader. Defaults to `#1e212a`."]
    pub fn set_header(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.header = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `icons`.\nIcons. Defaults to `#65676e`."]
    pub fn set_icons(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.icons = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `input_background`.\nInput background. Defaults to `#ffffff`."]
    pub fn set_input_background(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.input_background = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `input_border`.\nInput border. Defaults to `#c9cace`."]
    pub fn set_input_border(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.input_border = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `input_filled_text`.\nInput filled text. Defaults to `#000000`."]
    pub fn set_input_filled_text(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.input_filled_text = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `input_labels_placeholders`.\nInput labels & placeholders. Defaults to `#65676e`."]
    pub fn set_input_labels_placeholders(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.input_labels_placeholders = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `links_focused_components`.\nLinks & focused components. Defaults to `#635dff`."]
    pub fn set_links_focused_components(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.links_focused_components = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `primary_button`.\nPrimary button. Defaults to `#635dff`."]
    pub fn set_primary_button(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.primary_button = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `primary_button_label`.\nPrimary button label. Defaults to `#ffffff`."]
    pub fn set_primary_button_label(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.primary_button_label = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `read_only_background`.\nRead only background."]
    pub fn set_read_only_background(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.read_only_background = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `secondary_button_border`.\nSecondary button border. Defaults to `#c9cace`."]
    pub fn set_secondary_button_border(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.secondary_button_border = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `secondary_button_label`.\nSecondary button label. Defaults to `#1e212a`."]
    pub fn set_secondary_button_label(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.secondary_button_label = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `success`.\nSuccess. Defaults to `#13a688`."]
    pub fn set_success(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.success = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `widget_background`.\nWidget background. Defaults to `#ffffff`."]
    pub fn set_widget_background(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.widget_background = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `widget_border`.\nWidget border. Defaults to `#c9cace`."]
    pub fn set_widget_border(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.widget_border = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_Colors {
    type O = terrars::BlockAssignable<BrandingTheme_Colors>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_Colors {}

impl BuildBrandingTheme_Colors {
    pub fn build(self) -> BrandingTheme_Colors {
        BrandingTheme_Colors {
            base_focus_color: core::default::Default::default(),
            base_hover_color: core::default::Default::default(),
            body_text: core::default::Default::default(),
            captcha_widget_theme: core::default::Default::default(),
            error: core::default::Default::default(),
            header: core::default::Default::default(),
            icons: core::default::Default::default(),
            input_background: core::default::Default::default(),
            input_border: core::default::Default::default(),
            input_filled_text: core::default::Default::default(),
            input_labels_placeholders: core::default::Default::default(),
            links_focused_components: core::default::Default::default(),
            primary_button: core::default::Default::default(),
            primary_button_label: core::default::Default::default(),
            read_only_background: core::default::Default::default(),
            secondary_button_border: core::default::Default::default(),
            secondary_button_label: core::default::Default::default(),
            success: core::default::Default::default(),
            widget_background: core::default::Default::default(),
            widget_border: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_ColorsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_ColorsRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> BrandingTheme_ColorsRef {
        BrandingTheme_ColorsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_ColorsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `base_focus_color` after provisioning.\nBase focus color. Defaults to `#635dff`."]
    pub fn base_focus_color(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.base_focus_color", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `base_hover_color` after provisioning.\nBase hover color. Defaults to `#000000`."]
    pub fn base_hover_color(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.base_hover_color", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `body_text` after provisioning.\nBody text. Defaults to `#1e212a`."]
    pub fn body_text(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.body_text", self.base))
    }

    #[doc = "Get a reference to the value of field `captcha_widget_theme` after provisioning.\nCaptcha Widget Theme."]
    pub fn captcha_widget_theme(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.captcha_widget_theme", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `error` after provisioning.\nError. Defaults to `#d03c38`."]
    pub fn error(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.error", self.base))
    }

    #[doc = "Get a reference to the value of field `header` after provisioning.\nHeader. Defaults to `#1e212a`."]
    pub fn header(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.header", self.base))
    }

    #[doc = "Get a reference to the value of field `icons` after provisioning.\nIcons. Defaults to `#65676e`."]
    pub fn icons(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.icons", self.base))
    }

    #[doc = "Get a reference to the value of field `input_background` after provisioning.\nInput background. Defaults to `#ffffff`."]
    pub fn input_background(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.input_background", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `input_border` after provisioning.\nInput border. Defaults to `#c9cace`."]
    pub fn input_border(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.input_border", self.base))
    }

    #[doc = "Get a reference to the value of field `input_filled_text` after provisioning.\nInput filled text. Defaults to `#000000`."]
    pub fn input_filled_text(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.input_filled_text", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `input_labels_placeholders` after provisioning.\nInput labels & placeholders. Defaults to `#65676e`."]
    pub fn input_labels_placeholders(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.input_labels_placeholders", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `links_focused_components` after provisioning.\nLinks & focused components. Defaults to `#635dff`."]
    pub fn links_focused_components(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.links_focused_components", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `primary_button` after provisioning.\nPrimary button. Defaults to `#635dff`."]
    pub fn primary_button(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.primary_button", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `primary_button_label` after provisioning.\nPrimary button label. Defaults to `#ffffff`."]
    pub fn primary_button_label(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.primary_button_label", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `read_only_background` after provisioning.\nRead only background."]
    pub fn read_only_background(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.read_only_background", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `secondary_button_border` after provisioning.\nSecondary button border. Defaults to `#c9cace`."]
    pub fn secondary_button_border(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.secondary_button_border", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `secondary_button_label` after provisioning.\nSecondary button label. Defaults to `#1e212a`."]
    pub fn secondary_button_label(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.secondary_button_label", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `success` after provisioning.\nSuccess. Defaults to `#13a688`."]
    pub fn success(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.success", self.base))
    }

    #[doc = "Get a reference to the value of field `widget_background` after provisioning.\nWidget background. Defaults to `#ffffff`."]
    pub fn widget_background(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.widget_background", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `widget_border` after provisioning.\nWidget border. Defaults to `#c9cace`."]
    pub fn widget_border(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.widget_border", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct BrandingTheme_Fonts_BodyText {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    bold: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    size: std::option::Option<terrars::PrimField<f64>>,
}

impl BrandingTheme_Fonts_BodyText {
    #[doc = "Set the field `bold`.\nBody text bold. Defaults to `false`."]
    pub fn set_bold(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.bold = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `size`.\nBody text size. Value needs to be between `0` and `150`. Defaults to `87.5`."]
    pub fn set_size(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.size = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_Fonts_BodyText {
    type O = terrars::BlockAssignable<BrandingTheme_Fonts_BodyText>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_Fonts_BodyText {}

impl BuildBrandingTheme_Fonts_BodyText {
    pub fn build(self) -> BrandingTheme_Fonts_BodyText {
        BrandingTheme_Fonts_BodyText {
            bold: core::default::Default::default(),
            size: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_Fonts_BodyTextRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_Fonts_BodyTextRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> BrandingTheme_Fonts_BodyTextRef {
        BrandingTheme_Fonts_BodyTextRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_Fonts_BodyTextRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `bold` after provisioning.\nBody text bold. Defaults to `false`."]
    pub fn bold(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.bold", self.base))
    }

    #[doc = "Get a reference to the value of field `size` after provisioning.\nBody text size. Value needs to be between `0` and `150`. Defaults to `87.5`."]
    pub fn size(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.size", self.base))
    }
}

#[derive(Serialize)]
pub struct BrandingTheme_Fonts_ButtonsText {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    bold: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    size: std::option::Option<terrars::PrimField<f64>>,
}

impl BrandingTheme_Fonts_ButtonsText {
    #[doc = "Set the field `bold`.\nButtons text bold. Defaults to `false`."]
    pub fn set_bold(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.bold = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `size`.\nButtons text size. Value needs to be between `0` and `150`. Defaults to `100.0`."]
    pub fn set_size(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.size = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_Fonts_ButtonsText {
    type O = terrars::BlockAssignable<BrandingTheme_Fonts_ButtonsText>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_Fonts_ButtonsText {}

impl BuildBrandingTheme_Fonts_ButtonsText {
    pub fn build(self) -> BrandingTheme_Fonts_ButtonsText {
        BrandingTheme_Fonts_ButtonsText {
            bold: core::default::Default::default(),
            size: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_Fonts_ButtonsTextRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_Fonts_ButtonsTextRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> BrandingTheme_Fonts_ButtonsTextRef {
        BrandingTheme_Fonts_ButtonsTextRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_Fonts_ButtonsTextRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `bold` after provisioning.\nButtons text bold. Defaults to `false`."]
    pub fn bold(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.bold", self.base))
    }

    #[doc = "Get a reference to the value of field `size` after provisioning.\nButtons text size. Value needs to be between `0` and `150`. Defaults to `100.0`."]
    pub fn size(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.size", self.base))
    }
}

#[derive(Serialize)]
pub struct BrandingTheme_Fonts_InputLabels {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    bold: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    size: std::option::Option<terrars::PrimField<f64>>,
}

impl BrandingTheme_Fonts_InputLabels {
    #[doc = "Set the field `bold`.\nInput labels bold. Defaults to `false`."]
    pub fn set_bold(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.bold = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `size`.\nInput labels size. Value needs to be between `0` and `150`. Defaults to `100.0`."]
    pub fn set_size(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.size = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_Fonts_InputLabels {
    type O = terrars::BlockAssignable<BrandingTheme_Fonts_InputLabels>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_Fonts_InputLabels {}

impl BuildBrandingTheme_Fonts_InputLabels {
    pub fn build(self) -> BrandingTheme_Fonts_InputLabels {
        BrandingTheme_Fonts_InputLabels {
            bold: core::default::Default::default(),
            size: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_Fonts_InputLabelsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_Fonts_InputLabelsRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> BrandingTheme_Fonts_InputLabelsRef {
        BrandingTheme_Fonts_InputLabelsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_Fonts_InputLabelsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `bold` after provisioning.\nInput labels bold. Defaults to `false`."]
    pub fn bold(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.bold", self.base))
    }

    #[doc = "Get a reference to the value of field `size` after provisioning.\nInput labels size. Value needs to be between `0` and `150`. Defaults to `100.0`."]
    pub fn size(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.size", self.base))
    }
}

#[derive(Serialize)]
pub struct BrandingTheme_Fonts_Links {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    bold: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    size: std::option::Option<terrars::PrimField<f64>>,
}

impl BrandingTheme_Fonts_Links {
    #[doc = "Set the field `bold`.\nLinks bold. Defaults to `true`."]
    pub fn set_bold(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.bold = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `size`.\nLinks size. Value needs to be between `0` and `150`. Defaults to `87.5`."]
    pub fn set_size(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.size = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_Fonts_Links {
    type O = terrars::BlockAssignable<BrandingTheme_Fonts_Links>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_Fonts_Links {}

impl BuildBrandingTheme_Fonts_Links {
    pub fn build(self) -> BrandingTheme_Fonts_Links {
        BrandingTheme_Fonts_Links {
            bold: core::default::Default::default(),
            size: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_Fonts_LinksRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_Fonts_LinksRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> BrandingTheme_Fonts_LinksRef {
        BrandingTheme_Fonts_LinksRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_Fonts_LinksRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `bold` after provisioning.\nLinks bold. Defaults to `true`."]
    pub fn bold(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.bold", self.base))
    }

    #[doc = "Get a reference to the value of field `size` after provisioning.\nLinks size. Value needs to be between `0` and `150`. Defaults to `87.5`."]
    pub fn size(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.size", self.base))
    }
}

#[derive(Serialize)]
pub struct BrandingTheme_Fonts_Subtitle {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    bold: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    size: std::option::Option<terrars::PrimField<f64>>,
}

impl BrandingTheme_Fonts_Subtitle {
    #[doc = "Set the field `bold`.\nSubtitle bold. Defaults to `false`."]
    pub fn set_bold(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.bold = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `size`.\nSubtitle size. Value needs to be between `0` and `150`. Defaults to `87.5`."]
    pub fn set_size(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.size = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_Fonts_Subtitle {
    type O = terrars::BlockAssignable<BrandingTheme_Fonts_Subtitle>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_Fonts_Subtitle {}

impl BuildBrandingTheme_Fonts_Subtitle {
    pub fn build(self) -> BrandingTheme_Fonts_Subtitle {
        BrandingTheme_Fonts_Subtitle {
            bold: core::default::Default::default(),
            size: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_Fonts_SubtitleRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_Fonts_SubtitleRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> BrandingTheme_Fonts_SubtitleRef {
        BrandingTheme_Fonts_SubtitleRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_Fonts_SubtitleRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `bold` after provisioning.\nSubtitle bold. Defaults to `false`."]
    pub fn bold(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.bold", self.base))
    }

    #[doc = "Get a reference to the value of field `size` after provisioning.\nSubtitle size. Value needs to be between `0` and `150`. Defaults to `87.5`."]
    pub fn size(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.size", self.base))
    }
}

#[derive(Serialize)]
pub struct BrandingTheme_Fonts_Title {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    bold: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    size: std::option::Option<terrars::PrimField<f64>>,
}

impl BrandingTheme_Fonts_Title {
    #[doc = "Set the field `bold`.\nTitle bold. Defaults to `false`."]
    pub fn set_bold(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.bold = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `size`.\nTitle size. Value needs to be between `75` and `150`. Defaults to `150.0`."]
    pub fn set_size(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.size = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_Fonts_Title {
    type O = terrars::BlockAssignable<BrandingTheme_Fonts_Title>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_Fonts_Title {}

impl BuildBrandingTheme_Fonts_Title {
    pub fn build(self) -> BrandingTheme_Fonts_Title {
        BrandingTheme_Fonts_Title {
            bold: core::default::Default::default(),
            size: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_Fonts_TitleRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_Fonts_TitleRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> BrandingTheme_Fonts_TitleRef {
        BrandingTheme_Fonts_TitleRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_Fonts_TitleRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `bold` after provisioning.\nTitle bold. Defaults to `false`."]
    pub fn bold(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.bold", self.base))
    }

    #[doc = "Get a reference to the value of field `size` after provisioning.\nTitle size. Value needs to be between `75` and `150`. Defaults to `150.0`."]
    pub fn size(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.size", self.base))
    }
}

#[derive(Serialize, Default)]
struct BrandingTheme_FontsDynamic {
    body_text: std::option::Option<terrars::DynamicBlock<BrandingTheme_Fonts_BodyText>>,
    buttons_text: std::option::Option<terrars::DynamicBlock<BrandingTheme_Fonts_ButtonsText>>,
    input_labels: std::option::Option<terrars::DynamicBlock<BrandingTheme_Fonts_InputLabels>>,
    links: std::option::Option<terrars::DynamicBlock<BrandingTheme_Fonts_Links>>,
    subtitle: std::option::Option<terrars::DynamicBlock<BrandingTheme_Fonts_Subtitle>>,
    title: std::option::Option<terrars::DynamicBlock<BrandingTheme_Fonts_Title>>,
}

#[derive(Serialize)]
pub struct BrandingTheme_Fonts {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    font_url: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    links_style: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    reference_text_size: std::option::Option<terrars::PrimField<f64>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    body_text: std::option::Option<std::vec::Vec<BrandingTheme_Fonts_BodyText>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    buttons_text: std::option::Option<std::vec::Vec<BrandingTheme_Fonts_ButtonsText>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    input_labels: std::option::Option<std::vec::Vec<BrandingTheme_Fonts_InputLabels>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    links: std::option::Option<std::vec::Vec<BrandingTheme_Fonts_Links>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    subtitle: std::option::Option<std::vec::Vec<BrandingTheme_Fonts_Subtitle>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    title: std::option::Option<std::vec::Vec<BrandingTheme_Fonts_Title>>,
    dynamic: BrandingTheme_FontsDynamic,
}

impl BrandingTheme_Fonts {
    #[doc = "Set the field `font_url`.\nFont URL. Defaults to an empty string."]
    pub fn set_font_url(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.font_url = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `links_style`.\nLinks style. Defaults to `normal`."]
    pub fn set_links_style(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.links_style = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `reference_text_size`.\nReference text size. Value needs to be between `12` and `24`. Defaults to `16.0`."]
    pub fn set_reference_text_size(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.reference_text_size = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `body_text`.\n"]
    pub fn set_body_text(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_Fonts_BodyText>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.body_text = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.body_text = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `buttons_text`.\n"]
    pub fn set_buttons_text(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_Fonts_ButtonsText>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.buttons_text = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.buttons_text = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `input_labels`.\n"]
    pub fn set_input_labels(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_Fonts_InputLabels>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.input_labels = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.input_labels = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `links`.\n"]
    pub fn set_links(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_Fonts_Links>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.links = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.links = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `subtitle`.\n"]
    pub fn set_subtitle(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_Fonts_Subtitle>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.subtitle = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.subtitle = std::option::Option::Some(d);
            }
        }
        self
    }

    #[doc = "Set the field `title`.\n"]
    pub fn set_title(
        mut self,
        v: impl std::convert::Into<terrars::BlockAssignable<BrandingTheme_Fonts_Title>>,
    ) -> Self {
        match v.into() {
            terrars::BlockAssignable::Literal(v) => {
                self.title = std::option::Option::Some(v);
            }
            terrars::BlockAssignable::Dynamic(d) => {
                self.dynamic.title = std::option::Option::Some(d);
            }
        }
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_Fonts {
    type O = terrars::BlockAssignable<BrandingTheme_Fonts>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_Fonts {}

impl BuildBrandingTheme_Fonts {
    pub fn build(self) -> BrandingTheme_Fonts {
        BrandingTheme_Fonts {
            font_url: core::default::Default::default(),
            links_style: core::default::Default::default(),
            reference_text_size: core::default::Default::default(),
            body_text: core::default::Default::default(),
            buttons_text: core::default::Default::default(),
            input_labels: core::default::Default::default(),
            links: core::default::Default::default(),
            subtitle: core::default::Default::default(),
            title: core::default::Default::default(),
            dynamic: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_FontsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_FontsRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> BrandingTheme_FontsRef {
        BrandingTheme_FontsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_FontsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `font_url` after provisioning.\nFont URL. Defaults to an empty string."]
    pub fn font_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.font_url", self.base))
    }

    #[doc = "Get a reference to the value of field `links_style` after provisioning.\nLinks style. Defaults to `normal`."]
    pub fn links_style(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.links_style", self.base))
    }

    #[doc = "Get a reference to the value of field `reference_text_size` after provisioning.\nReference text size. Value needs to be between `12` and `24`. Defaults to `16.0`."]
    pub fn reference_text_size(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.reference_text_size", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `body_text` after provisioning.\n"]
    pub fn body_text(&self) -> terrars::ListRef<BrandingTheme_Fonts_BodyTextRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.body_text", self.base))
    }

    #[doc = "Get a reference to the value of field `buttons_text` after provisioning.\n"]
    pub fn buttons_text(&self) -> terrars::ListRef<BrandingTheme_Fonts_ButtonsTextRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.buttons_text", self.base))
    }

    #[doc = "Get a reference to the value of field `input_labels` after provisioning.\n"]
    pub fn input_labels(&self) -> terrars::ListRef<BrandingTheme_Fonts_InputLabelsRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.input_labels", self.base))
    }

    #[doc = "Get a reference to the value of field `links` after provisioning.\n"]
    pub fn links(&self) -> terrars::ListRef<BrandingTheme_Fonts_LinksRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.links", self.base))
    }

    #[doc = "Get a reference to the value of field `subtitle` after provisioning.\n"]
    pub fn subtitle(&self) -> terrars::ListRef<BrandingTheme_Fonts_SubtitleRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.subtitle", self.base))
    }

    #[doc = "Get a reference to the value of field `title` after provisioning.\n"]
    pub fn title(&self) -> terrars::ListRef<BrandingTheme_Fonts_TitleRef> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.title", self.base))
    }
}

#[derive(Serialize)]
pub struct BrandingTheme_PageBackground {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    background_color: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    background_image_url: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    page_layout: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl BrandingTheme_PageBackground {
    #[doc = "Set the field `background_color`.\nBackground color. Defaults to `#000000`."]
    pub fn set_background_color(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.background_color = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `background_image_url`.\nBackground image url. Defaults to an empty string."]
    pub fn set_background_image_url(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.background_image_url = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `page_layout`.\nPage layout. Available options: `center`, `left`, `right`. Defaults to `center`."]
    pub fn set_page_layout(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.page_layout = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_PageBackground {
    type O = terrars::BlockAssignable<BrandingTheme_PageBackground>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_PageBackground {}

impl BuildBrandingTheme_PageBackground {
    pub fn build(self) -> BrandingTheme_PageBackground {
        BrandingTheme_PageBackground {
            background_color: core::default::Default::default(),
            background_image_url: core::default::Default::default(),
            page_layout: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_PageBackgroundRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_PageBackgroundRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> BrandingTheme_PageBackgroundRef {
        BrandingTheme_PageBackgroundRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_PageBackgroundRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `background_color` after provisioning.\nBackground color. Defaults to `#000000`."]
    pub fn background_color(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.background_color", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `background_image_url` after provisioning.\nBackground image url. Defaults to an empty string."]
    pub fn background_image_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.background_image_url", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `page_layout` after provisioning.\nPage layout. Available options: `center`, `left`, `right`. Defaults to `center`."]
    pub fn page_layout(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.page_layout", self.base))
    }
}

#[derive(Serialize)]
pub struct BrandingTheme_Widget {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    header_text_alignment: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    logo_height: std::option::Option<terrars::PrimField<f64>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    logo_position: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    logo_url: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    social_buttons_layout: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl BrandingTheme_Widget {
    #[doc = "Set the field `header_text_alignment`.\nHeader text alignment. Available options: `center`, `left`, `right`. Defaults to `center`."]
    pub fn set_header_text_alignment(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.header_text_alignment = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `logo_height`.\nLogo height. Value needs to be between `1` and `100`. Defaults to `52.0`."]
    pub fn set_logo_height(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.logo_height = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `logo_position`.\nLogo position. Available options: `center`, `left`, `right`, `none`. Defaults to `center`."]
    pub fn set_logo_position(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.logo_position = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `logo_url`.\nLogo url. Defaults to an empty string."]
    pub fn set_logo_url(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.logo_url = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `social_buttons_layout`.\nSocial buttons layout. Available options: `bottom`, `top`. Defaults to `bottom`."]
    pub fn set_social_buttons_layout(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.social_buttons_layout = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for BrandingTheme_Widget {
    type O = terrars::BlockAssignable<BrandingTheme_Widget>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildBrandingTheme_Widget {}

impl BuildBrandingTheme_Widget {
    pub fn build(self) -> BrandingTheme_Widget {
        BrandingTheme_Widget {
            header_text_alignment: core::default::Default::default(),
            logo_height: core::default::Default::default(),
            logo_position: core::default::Default::default(),
            logo_url: core::default::Default::default(),
            social_buttons_layout: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct BrandingTheme_WidgetRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for BrandingTheme_WidgetRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> BrandingTheme_WidgetRef {
        BrandingTheme_WidgetRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl BrandingTheme_WidgetRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `header_text_alignment` after provisioning.\nHeader text alignment. Available options: `center`, `left`, `right`. Defaults to `center`."]
    pub fn header_text_alignment(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.header_text_alignment", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `logo_height` after provisioning.\nLogo height. Value needs to be between `1` and `100`. Defaults to `52.0`."]
    pub fn logo_height(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.logo_height", self.base))
    }

    #[doc = "Get a reference to the value of field `logo_position` after provisioning.\nLogo position. Available options: `center`, `left`, `right`, `none`. Defaults to `center`."]
    pub fn logo_position(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.logo_position", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `logo_url` after provisioning.\nLogo url. Defaults to an empty string."]
    pub fn logo_url(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.logo_url", self.base))
    }

    #[doc = "Get a reference to the value of field `social_buttons_layout` after provisioning.\nSocial buttons layout. Available options: `bottom`, `top`. Defaults to `bottom`."]
    pub fn social_buttons_layout(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.social_buttons_layout", self.base),
        )
    }
}
