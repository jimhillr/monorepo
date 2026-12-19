#![allow(non_camel_case_types)]

use super::provider::ProviderCloudflare;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct RulesetData_ {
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
    description: std::option::Option<terrars::PrimField<std::string::String>>,
    kind: terrars::PrimField<std::string::String>,
    name: terrars::PrimField<std::string::String>,
    phase: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    rules: std::option::Option<std::vec::Vec<Ruleset_Rules>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    zone_id: std::option::Option<terrars::PrimField<std::string::String>>,
}

struct Ruleset_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<RulesetData_>,
}

#[derive(Clone)]
pub struct Ruleset(std::rc::Rc<Ruleset_>);

impl Ruleset {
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

    #[doc = "Set the field `description`.\nAn informative description of the ruleset."]
    pub fn set_description(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().description = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `rules`.\nThe list of rules in the ruleset."]
    pub fn set_rules(self, v: impl std::convert::Into<std::vec::Vec<Ruleset_Rules>>) -> Self {
        self.0.data.borrow_mut().rules = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `zone_id`.\nThe unique ID of the zone."]
    pub fn set_zone_id(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().zone_id = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Get a reference to the value of field `description` after provisioning.\nAn informative description of the ruleset."]
    pub fn description(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.description", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `kind` after provisioning.\nThe kind of the ruleset.\nAvailable values: \"managed\", \"custom\", \"root\", \"zone\"."]
    pub fn kind(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.kind", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nThe human-readable name of the ruleset."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `phase` after provisioning.\nThe phase of the ruleset.\nAvailable values: \"ddos_l4\", \"ddos_l7\", \"http_config_settings\", \"http_custom_errors\", \"http_log_custom_fields\", \"http_ratelimit\", \"http_request_cache_settings\", \"http_request_dynamic_redirect\", \"http_request_firewall_custom\", \"http_request_firewall_managed\", \"http_request_late_transform\", \"http_request_origin\", \"http_request_redirect\", \"http_request_sanitize\", \"http_request_sbfm\", \"http_request_transform\", \"http_response_cache_settings\", \"http_response_compression\", \"http_response_firewall_managed\", \"http_response_headers_transform\", \"magic_transit\", \"magic_transit_ids_managed\", \"magic_transit_managed\", \"magic_transit_ratelimit\"."]
    pub fn phase(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.phase", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `rules` after provisioning.\nThe list of rules in the ruleset."]
    pub fn rules(&self) -> terrars::ListRef<Ruleset_RulesRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.rules", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `zone_id` after provisioning.\nThe unique ID of the zone."]
    pub fn zone_id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.zone_id", self.extract_ref()),
        )
    }
}

impl terrars::Referable for Ruleset {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for Ruleset {}

impl terrars::ToListMappable for Ruleset {
    type O = terrars::ListRef<RulesetRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for Ruleset_ {
    fn extract_resource_type(&self) -> std::string::String {
        "cloudflare_ruleset".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildRuleset {
    pub tf_id: std::string::String,
    #[doc = "The kind of the ruleset.\nAvailable values: \"managed\", \"custom\", \"root\", \"zone\"."]
    pub kind: terrars::PrimField<std::string::String>,
    #[doc = "The human-readable name of the ruleset."]
    pub name: terrars::PrimField<std::string::String>,
    #[doc = "The phase of the ruleset.\nAvailable values: \"ddos_l4\", \"ddos_l7\", \"http_config_settings\", \"http_custom_errors\", \"http_log_custom_fields\", \"http_ratelimit\", \"http_request_cache_settings\", \"http_request_dynamic_redirect\", \"http_request_firewall_custom\", \"http_request_firewall_managed\", \"http_request_late_transform\", \"http_request_origin\", \"http_request_redirect\", \"http_request_sanitize\", \"http_request_sbfm\", \"http_request_transform\", \"http_response_cache_settings\", \"http_response_compression\", \"http_response_firewall_managed\", \"http_response_headers_transform\", \"magic_transit\", \"magic_transit_ids_managed\", \"magic_transit_managed\", \"magic_transit_ratelimit\"."]
    pub phase: terrars::PrimField<std::string::String>,
}

impl BuildRuleset {
    pub fn build(self, stack: &mut terrars::Stack) -> Ruleset {
        let out = Ruleset(std::rc::Rc::new(Ruleset_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(RulesetData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                description: core::default::Default::default(),
                kind: self.kind,
                name: self.name,
                phase: self.phase,
                rules: core::default::Default::default(),
                zone_id: core::default::Default::default(),
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct RulesetRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for RulesetRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl RulesetRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `description` after provisioning.\nAn informative description of the ruleset."]
    pub fn description(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.description", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `kind` after provisioning.\nThe kind of the ruleset.\nAvailable values: \"managed\", \"custom\", \"root\", \"zone\"."]
    pub fn kind(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.kind", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nThe human-readable name of the ruleset."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `phase` after provisioning.\nThe phase of the ruleset.\nAvailable values: \"ddos_l4\", \"ddos_l7\", \"http_config_settings\", \"http_custom_errors\", \"http_log_custom_fields\", \"http_ratelimit\", \"http_request_cache_settings\", \"http_request_dynamic_redirect\", \"http_request_firewall_custom\", \"http_request_firewall_managed\", \"http_request_late_transform\", \"http_request_origin\", \"http_request_redirect\", \"http_request_sanitize\", \"http_request_sbfm\", \"http_request_transform\", \"http_response_cache_settings\", \"http_response_compression\", \"http_response_firewall_managed\", \"http_response_headers_transform\", \"magic_transit\", \"magic_transit_ids_managed\", \"magic_transit_managed\", \"magic_transit_ratelimit\"."]
    pub fn phase(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.phase", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `rules` after provisioning.\nThe list of rules in the ruleset."]
    pub fn rules(&self) -> terrars::ListRef<Ruleset_RulesRef> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.rules", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `zone_id` after provisioning.\nThe unique ID of the zone."]
    pub fn zone_id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.zone_id", self.extract_ref()),
        )
    }
}

#[derive(Serialize)]
pub struct Ruleset_Rules_ActionParameters_FromValue_TargetUrl {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    expression: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl Ruleset_Rules_ActionParameters_FromValue_TargetUrl {
    #[doc = "Set the field `expression`.\nAn expression that evaluates to a URL to redirect the request to."]
    pub fn set_expression(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.expression = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Ruleset_Rules_ActionParameters_FromValue_TargetUrl {
    type O = terrars::BlockAssignable<Ruleset_Rules_ActionParameters_FromValue_TargetUrl>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRuleset_Rules_ActionParameters_FromValue_TargetUrl {}

impl BuildRuleset_Rules_ActionParameters_FromValue_TargetUrl {
    pub fn build(self) -> Ruleset_Rules_ActionParameters_FromValue_TargetUrl {
        Ruleset_Rules_ActionParameters_FromValue_TargetUrl {
            expression: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Ruleset_Rules_ActionParameters_FromValue_TargetUrlRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Ruleset_Rules_ActionParameters_FromValue_TargetUrlRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Ruleset_Rules_ActionParameters_FromValue_TargetUrlRef {
        Ruleset_Rules_ActionParameters_FromValue_TargetUrlRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Ruleset_Rules_ActionParameters_FromValue_TargetUrlRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `expression` after provisioning.\nAn expression that evaluates to a URL to redirect the request to."]
    pub fn expression(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.expression", self.base))
    }
}

#[derive(Serialize)]
pub struct Ruleset_Rules_ActionParameters_FromValue {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    preserve_query_string: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    status_code: std::option::Option<terrars::PrimField<f64>>,
    target_url: Ruleset_Rules_ActionParameters_FromValue_TargetUrl,
}

impl Ruleset_Rules_ActionParameters_FromValue {
    #[doc = "Set the field `preserve_query_string`.\nWhether to keep the query string of the original request."]
    pub fn set_preserve_query_string(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<bool>>,
    ) -> Self {
        self.preserve_query_string = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `status_code`.\nThe status code to use for the redirect."]
    pub fn set_status_code(mut self, v: impl std::convert::Into<terrars::PrimField<f64>>) -> Self {
        self.status_code = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Ruleset_Rules_ActionParameters_FromValue {
    type O = terrars::BlockAssignable<Ruleset_Rules_ActionParameters_FromValue>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRuleset_Rules_ActionParameters_FromValue {
    #[doc = "A URL to redirect the request to."]
    pub target_url: Ruleset_Rules_ActionParameters_FromValue_TargetUrl,
}

impl BuildRuleset_Rules_ActionParameters_FromValue {
    pub fn build(self) -> Ruleset_Rules_ActionParameters_FromValue {
        Ruleset_Rules_ActionParameters_FromValue {
            preserve_query_string: core::default::Default::default(),
            status_code: core::default::Default::default(),
            target_url: self.target_url,
        }
    }
}

#[allow(dead_code)]
pub struct Ruleset_Rules_ActionParameters_FromValueRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Ruleset_Rules_ActionParameters_FromValueRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Ruleset_Rules_ActionParameters_FromValueRef {
        Ruleset_Rules_ActionParameters_FromValueRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Ruleset_Rules_ActionParameters_FromValueRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `preserve_query_string` after provisioning.\nWhether to keep the query string of the original request."]
    pub fn preserve_query_string(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.preserve_query_string", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `status_code` after provisioning.\nThe status code to use for the redirect."]
    pub fn status_code(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.status_code", self.base))
    }

    #[doc = "Get a reference to the value of field `target_url` after provisioning.\nA URL to redirect the request to."]
    pub fn target_url(&self) -> Ruleset_Rules_ActionParameters_FromValue_TargetUrlRef {
        Ruleset_Rules_ActionParameters_FromValue_TargetUrlRef::new(
            self.shared().clone(),
            format!("{}.target_url", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct Ruleset_Rules_ActionParameters {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    from_value: std::option::Option<Ruleset_Rules_ActionParameters_FromValue>,
}

impl Ruleset_Rules_ActionParameters {
    #[doc = "Set the field `from_value`.\nA redirect based on the request properties."]
    pub fn set_from_value(
        mut self,
        v: impl std::convert::Into<Ruleset_Rules_ActionParameters_FromValue>,
    ) -> Self {
        self.from_value = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Ruleset_Rules_ActionParameters {
    type O = terrars::BlockAssignable<Ruleset_Rules_ActionParameters>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRuleset_Rules_ActionParameters {}

impl BuildRuleset_Rules_ActionParameters {
    pub fn build(self) -> Ruleset_Rules_ActionParameters {
        Ruleset_Rules_ActionParameters {
            from_value: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Ruleset_Rules_ActionParametersRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Ruleset_Rules_ActionParametersRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> Ruleset_Rules_ActionParametersRef {
        Ruleset_Rules_ActionParametersRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Ruleset_Rules_ActionParametersRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `from_value` after provisioning.\nA redirect based on the request properties."]
    pub fn from_value(&self) -> Ruleset_Rules_ActionParameters_FromValueRef {
        Ruleset_Rules_ActionParameters_FromValueRef::new(
            self.shared().clone(),
            format!("{}.from_value", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct Ruleset_Rules_Ratelimit {
    characteristics: terrars::ListField<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    mitigation_timeout: std::option::Option<terrars::PrimField<f64>>,
    period: terrars::PrimField<f64>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    requests_per_period: std::option::Option<terrars::PrimField<f64>>,
}

impl Ruleset_Rules_Ratelimit {
    #[doc = "Set the field `mitigation_timeout`.\nPeriod of time in seconds after which the action will be disabled following its first execution."]
    pub fn set_mitigation_timeout(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.mitigation_timeout = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `requests_per_period`.\nThe threshold of requests per period after which the action will be executed for the first time."]
    pub fn set_requests_per_period(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<f64>>,
    ) -> Self {
        self.requests_per_period = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Ruleset_Rules_Ratelimit {
    type O = terrars::BlockAssignable<Ruleset_Rules_Ratelimit>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRuleset_Rules_Ratelimit {
    #[doc = "Characteristics of the request on which the rate limit counter will be incremented."]
    pub characteristics: terrars::ListField<terrars::PrimField<std::string::String>>,
    #[doc = "Period in seconds over which the counter is being incremented."]
    pub period: terrars::PrimField<f64>,
}

impl BuildRuleset_Rules_Ratelimit {
    pub fn build(self) -> Ruleset_Rules_Ratelimit {
        Ruleset_Rules_Ratelimit {
            characteristics: self.characteristics,
            mitigation_timeout: core::default::Default::default(),
            period: self.period,
            requests_per_period: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Ruleset_Rules_RatelimitRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Ruleset_Rules_RatelimitRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Ruleset_Rules_RatelimitRef {
        Ruleset_Rules_RatelimitRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Ruleset_Rules_RatelimitRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `characteristics` after provisioning.\nCharacteristics of the request on which the rate limit counter will be incremented."]
    pub fn characteristics(&self) -> terrars::ListRef<terrars::PrimExpr<std::string::String>> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.characteristics", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `mitigation_timeout` after provisioning.\nPeriod of time in seconds after which the action will be disabled following its first execution."]
    pub fn mitigation_timeout(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.mitigation_timeout", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `period` after provisioning.\nPeriod in seconds over which the counter is being incremented."]
    pub fn period(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.period", self.base))
    }

    #[doc = "Get a reference to the value of field `requests_per_period` after provisioning.\nThe threshold of requests per period after which the action will be executed for the first time."]
    pub fn requests_per_period(&self) -> terrars::PrimExpr<f64> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.requests_per_period", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct Ruleset_Rules {
    action: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    action_parameters: std::option::Option<Ruleset_Rules_ActionParameters>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    description: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enabled: std::option::Option<terrars::PrimField<bool>>,
    expression: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    ratelimit: std::option::Option<Ruleset_Rules_Ratelimit>,
    #[serde(rename = "ref", skip_serializing_if = "std::option::Option::is_none")]
    ref_: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl Ruleset_Rules {
    #[doc = "Set the field `action_parameters`.\nThe parameters configuring the rule's action."]
    pub fn set_action_parameters(
        mut self,
        v: impl std::convert::Into<Ruleset_Rules_ActionParameters>,
    ) -> Self {
        self.action_parameters = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `description`.\nAn informative description of the rule."]
    pub fn set_description(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.description = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `enabled`.\nWhether the rule should be executed."]
    pub fn set_enabled(mut self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.enabled = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `ratelimit`.\nAn object configuring the rule's rate limit behavior."]
    pub fn set_ratelimit(mut self, v: impl std::convert::Into<Ruleset_Rules_Ratelimit>) -> Self {
        self.ratelimit = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `ref_`.\nThe reference of the rule (the rule's ID by default)."]
    pub fn set_ref(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.ref_ = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for Ruleset_Rules {
    type O = terrars::BlockAssignable<Ruleset_Rules>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildRuleset_Rules {
    #[doc = "The action to perform when the rule matches.\nAvailable values: \"block\", \"challenge\", \"compress_response\", \"ddos_dynamic\", \"execute\", \"force_connection_close\", \"js_challenge\", \"log\", \"log_custom_field\", \"managed_challenge\", \"redirect\", \"rewrite\", \"route\", \"score\", \"serve_error\", \"set_cache_control\", \"set_cache_settings\", \"set_cache_tags\", \"set_config\", \"skip\"."]
    pub action: terrars::PrimField<std::string::String>,
    #[doc = "The expression defining which traffic will match the rule."]
    pub expression: terrars::PrimField<std::string::String>,
}

impl BuildRuleset_Rules {
    pub fn build(self) -> Ruleset_Rules {
        Ruleset_Rules {
            action: self.action,
            action_parameters: core::default::Default::default(),
            description: core::default::Default::default(),
            enabled: core::default::Default::default(),
            expression: self.expression,
            ratelimit: core::default::Default::default(),
            ref_: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct Ruleset_RulesRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for Ruleset_RulesRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Ruleset_RulesRef {
        Ruleset_RulesRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl Ruleset_RulesRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `action` after provisioning.\nThe action to perform when the rule matches.\nAvailable values: \"block\", \"challenge\", \"compress_response\", \"ddos_dynamic\", \"execute\", \"force_connection_close\", \"js_challenge\", \"log\", \"log_custom_field\", \"managed_challenge\", \"redirect\", \"rewrite\", \"route\", \"score\", \"serve_error\", \"set_cache_control\", \"set_cache_settings\", \"set_cache_tags\", \"set_config\", \"skip\"."]
    pub fn action(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.action", self.base))
    }

    #[doc = "Get a reference to the value of field `action_parameters` after provisioning.\nThe parameters configuring the rule's action."]
    pub fn action_parameters(&self) -> Ruleset_Rules_ActionParametersRef {
        Ruleset_Rules_ActionParametersRef::new(
            self.shared().clone(),
            format!("{}.action_parameters", self.base),
        )
    }

    #[doc = "Get a reference to the value of field `description` after provisioning.\nAn informative description of the rule."]
    pub fn description(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.description", self.base))
    }

    #[doc = "Get a reference to the value of field `enabled` after provisioning.\nWhether the rule should be executed."]
    pub fn enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.enabled", self.base))
    }

    #[doc = "Get a reference to the value of field `expression` after provisioning.\nThe expression defining which traffic will match the rule."]
    pub fn expression(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.expression", self.base))
    }

    #[doc = "Get a reference to the value of field `ratelimit` after provisioning.\nAn object configuring the rule's rate limit behavior."]
    pub fn ratelimit(&self) -> Ruleset_Rules_RatelimitRef {
        Ruleset_Rules_RatelimitRef::new(self.shared().clone(), format!("{}.ratelimit", self.base))
    }

    #[doc = "Get a reference to the value of field `ref_` after provisioning.\nThe reference of the rule (the rule's ID by default)."]
    pub fn ref_(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.ref", self.base))
    }
}
