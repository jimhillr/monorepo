#![allow(non_camel_case_types)]

use super::provider::ProviderCloudflare;
use serde::Serialize;
use terrars::{Ref as _, Referable as _, Resource_ as _};

#[derive(Serialize)]
struct NotificationPolicyData_ {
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
    alert_type: terrars::PrimField<std::string::String>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    description: std::option::Option<terrars::PrimField<std::string::String>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    enabled: std::option::Option<terrars::PrimField<bool>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    filters: std::option::Option<NotificationPolicy_Filters>,
    mechanisms: NotificationPolicy_Mechanisms,
    name: terrars::PrimField<std::string::String>,
}

struct NotificationPolicy_ {
    shared: terrars::StackShared,
    tf_id: std::string::String,
    data: std::cell::RefCell<NotificationPolicyData_>,
}

#[derive(Clone)]
pub struct NotificationPolicy(std::rc::Rc<NotificationPolicy_>);

impl NotificationPolicy {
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

    #[doc = "Set the field `description`.\nOptional description for the Notification policy."]
    pub fn set_description(
        self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.0.data.borrow_mut().description = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `enabled`.\nWhether or not the Notification policy is enabled."]
    pub fn set_enabled(self, v: impl std::convert::Into<terrars::PrimField<bool>>) -> Self {
        self.0.data.borrow_mut().enabled = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `filters`.\nOptional filters that allow you to be alerted only on a subset of events for that alert type based on some criteria. This is only available for select alert types. See alert type documentation for more details."]
    pub fn set_filters(self, v: impl std::convert::Into<NotificationPolicy_Filters>) -> Self {
        self.0.data.borrow_mut().filters = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Get a reference to the value of field `account_id` after provisioning.\nThe account id"]
    pub fn account_id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.account_id", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `alert_type` after provisioning.\nRefers to which event will trigger a Notification dispatch. You can use the endpoint to get available alert types which then will give you a list of possible values. This enum lists every alert type, not the ones a given account can create, since some types depend on entitlements or account type. To get the alert types an account can create, call `GET /accounts/{account_id}/alerting/v3/available_alerts`.\nAvailable values: \"abuse_report_alert\", \"access_custom_certificate_expiration_type\", \"advanced_ddos_attack_l4_alert\", \"advanced_ddos_attack_l7_alert\", \"advanced_http_alert_error\", \"attack_lifecycle\", \"bgp_advertisement_change\", \"bgp_hijack_notification\", \"billing_budget_alert\", \"billing_usage_alert\", \"block_notification_block_removed\", \"block_notification_new_block\", \"block_notification_review_rejected\", \"bot_traffic_basic_alert\", \"brand_protection_alert\", \"brand_protection_digest\", \"casb_weekly_digest\", \"clickhouse_alert_fw_anomaly\", \"clickhouse_alert_fw_ent_anomaly\", \"closed_port_scan_alert\", \"cloudforce_one_request_notification\", \"cmd_managed_defense_notification\", \"cni_maintenance_notification\", \"containers_security_alert\", \"custom_analytics\", \"custom_bot_detection_alert\", \"custom_ssl_certificate_event_type\", \"dedicated_ssl_certificate_event_type\", \"device_connectivity_anomaly_alert\", \"dex_device_connectivity_alert\", \"dex_synthetic_test_availability_alert\", \"dex_synthetic_test_latency_alert\", \"dos_attack_l4\", \"dos_attack_l7\", \"executive_communications\", \"expiring_service_token_alert\", \"failing_logpush_job_disabled_alert\", \"fbm_auto_advertisement\", \"fbm_dosd_attack\", \"fbm_volumetric_attack\", \"health_check_status_notification\", \"hostname_aop_custom_certificate_expiration_type\", \"http_alert_edge_error\", \"http_alert_origin_error\", \"image_notification\", \"image_resizing_notification\", \"incident_alert\", \"leaked_service_token_alert\", \"load_balancing_health_alert\", \"load_balancing_pool_enablement_alert\", \"log_explorer_ingest_rate_limit\", \"log_explorer_scheduled_query_results_alert\", \"logo_match_alert\", \"magic_endpoint_healthcheck_alert\", \"magic_tunnel_health_check_event\", \"magic_wan_tunnel_health\", \"maintenance_event_notification\", \"mtls_certificate_store_certificate_expiration_type\", \"open_port_scan_alert\", \"pages_event_alert\", \"radar_notification\", \"real_origin_monitoring\", \"scriptmonitor_alert_new_code_change_detections\", \"scriptmonitor_alert_new_hosts\", \"scriptmonitor_alert_new_malicious_hosts\", \"scriptmonitor_alert_new_malicious_scripts\", \"scriptmonitor_alert_new_malicious_url\", \"scriptmonitor_alert_new_max_length_resource_url\", \"scriptmonitor_alert_new_resources\", \"secondary_dns_all_primaries_failing\", \"secondary_dns_primaries_failing\", \"secondary_dns_warning\", \"secondary_dns_zone_successfully_updated\", \"secondary_dns_zone_validation_warning\", \"security_insights_alert\", \"sentinel_alert\", \"stakeout_credential_leak_alert\", \"stakeout_saved_query_daily_digest_alert\", \"stakeout_saved_query_immediate_alert\", \"stream_live_notifications\", \"synthetic_test_latency_alert\", \"synthetic_test_low_availability_alert\", \"traffic_anomalies_alert\", \"tunnel_health_event\", \"tunnel_update_event\", \"universal_ssl_event_type\", \"web_analytics_metrics_update\", \"workers_for_platforms_security_alert\", \"workers_observability_alert\", \"workers_observability_real_time_issue\", \"zone_aop_custom_certificate_expiration_type\"."]
    pub fn alert_type(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.alert_type", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `description` after provisioning.\nOptional description for the Notification policy."]
    pub fn description(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.description", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `enabled` after provisioning.\nWhether or not the Notification policy is enabled."]
    pub fn enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.enabled", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `filters` after provisioning.\nOptional filters that allow you to be alerted only on a subset of events for that alert type based on some criteria. This is only available for select alert types. See alert type documentation for more details."]
    pub fn filters(&self) -> NotificationPolicy_FiltersRef {
        NotificationPolicy_FiltersRef::new(
            self.shared().clone(),
            format!("{}.filters", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `mechanisms` after provisioning.\nList of IDs that will be used when dispatching a notification. IDs for email type will be the email address."]
    pub fn mechanisms(&self) -> NotificationPolicy_MechanismsRef {
        NotificationPolicy_MechanismsRef::new(
            self.shared().clone(),
            format!("{}.mechanisms", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nName of the policy."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }
}

impl terrars::Referable for NotificationPolicy {
    fn extract_ref(&self) -> std::string::String {
        format!(
            "{}.{}",
            self.0.extract_resource_type(),
            self.0.extract_tf_id()
        )
    }
}

impl terrars::Resource for NotificationPolicy {}

impl terrars::ToListMappable for NotificationPolicy {
    type O = terrars::ListRef<NotificationPolicyRef>;

    fn do_map(self, base: std::string::String) -> Self::O {
        self.0.data.borrow_mut().for_each = std::option::Option::Some(format!("${{{}}}", base));
        terrars::ListRef::new(self.0.shared.clone(), self.extract_ref())
    }
}

impl terrars::Resource_ for NotificationPolicy_ {
    fn extract_resource_type(&self) -> std::string::String {
        "cloudflare_notification_policy".into()
    }

    fn extract_tf_id(&self) -> std::string::String {
        self.tf_id.clone()
    }

    fn extract_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.data).unwrap()
    }
}

pub struct BuildNotificationPolicy {
    pub tf_id: std::string::String,
    #[doc = "The account id"]
    pub account_id: terrars::PrimField<std::string::String>,
    #[doc = "Refers to which event will trigger a Notification dispatch. You can use the endpoint to get available alert types which then will give you a list of possible values. This enum lists every alert type, not the ones a given account can create, since some types depend on entitlements or account type. To get the alert types an account can create, call `GET /accounts/{account_id}/alerting/v3/available_alerts`.\nAvailable values: \"abuse_report_alert\", \"access_custom_certificate_expiration_type\", \"advanced_ddos_attack_l4_alert\", \"advanced_ddos_attack_l7_alert\", \"advanced_http_alert_error\", \"attack_lifecycle\", \"bgp_advertisement_change\", \"bgp_hijack_notification\", \"billing_budget_alert\", \"billing_usage_alert\", \"block_notification_block_removed\", \"block_notification_new_block\", \"block_notification_review_rejected\", \"bot_traffic_basic_alert\", \"brand_protection_alert\", \"brand_protection_digest\", \"casb_weekly_digest\", \"clickhouse_alert_fw_anomaly\", \"clickhouse_alert_fw_ent_anomaly\", \"closed_port_scan_alert\", \"cloudforce_one_request_notification\", \"cmd_managed_defense_notification\", \"cni_maintenance_notification\", \"containers_security_alert\", \"custom_analytics\", \"custom_bot_detection_alert\", \"custom_ssl_certificate_event_type\", \"dedicated_ssl_certificate_event_type\", \"device_connectivity_anomaly_alert\", \"dex_device_connectivity_alert\", \"dex_synthetic_test_availability_alert\", \"dex_synthetic_test_latency_alert\", \"dos_attack_l4\", \"dos_attack_l7\", \"executive_communications\", \"expiring_service_token_alert\", \"failing_logpush_job_disabled_alert\", \"fbm_auto_advertisement\", \"fbm_dosd_attack\", \"fbm_volumetric_attack\", \"health_check_status_notification\", \"hostname_aop_custom_certificate_expiration_type\", \"http_alert_edge_error\", \"http_alert_origin_error\", \"image_notification\", \"image_resizing_notification\", \"incident_alert\", \"leaked_service_token_alert\", \"load_balancing_health_alert\", \"load_balancing_pool_enablement_alert\", \"log_explorer_ingest_rate_limit\", \"log_explorer_scheduled_query_results_alert\", \"logo_match_alert\", \"magic_endpoint_healthcheck_alert\", \"magic_tunnel_health_check_event\", \"magic_wan_tunnel_health\", \"maintenance_event_notification\", \"mtls_certificate_store_certificate_expiration_type\", \"open_port_scan_alert\", \"pages_event_alert\", \"radar_notification\", \"real_origin_monitoring\", \"scriptmonitor_alert_new_code_change_detections\", \"scriptmonitor_alert_new_hosts\", \"scriptmonitor_alert_new_malicious_hosts\", \"scriptmonitor_alert_new_malicious_scripts\", \"scriptmonitor_alert_new_malicious_url\", \"scriptmonitor_alert_new_max_length_resource_url\", \"scriptmonitor_alert_new_resources\", \"secondary_dns_all_primaries_failing\", \"secondary_dns_primaries_failing\", \"secondary_dns_warning\", \"secondary_dns_zone_successfully_updated\", \"secondary_dns_zone_validation_warning\", \"security_insights_alert\", \"sentinel_alert\", \"stakeout_credential_leak_alert\", \"stakeout_saved_query_daily_digest_alert\", \"stakeout_saved_query_immediate_alert\", \"stream_live_notifications\", \"synthetic_test_latency_alert\", \"synthetic_test_low_availability_alert\", \"traffic_anomalies_alert\", \"tunnel_health_event\", \"tunnel_update_event\", \"universal_ssl_event_type\", \"web_analytics_metrics_update\", \"workers_for_platforms_security_alert\", \"workers_observability_alert\", \"workers_observability_real_time_issue\", \"zone_aop_custom_certificate_expiration_type\"."]
    pub alert_type: terrars::PrimField<std::string::String>,
    #[doc = "List of IDs that will be used when dispatching a notification. IDs for email type will be the email address."]
    pub mechanisms: NotificationPolicy_Mechanisms,
    #[doc = "Name of the policy."]
    pub name: terrars::PrimField<std::string::String>,
}

impl BuildNotificationPolicy {
    pub fn build(self, stack: &mut terrars::Stack) -> NotificationPolicy {
        let out = NotificationPolicy(std::rc::Rc::new(NotificationPolicy_ {
            shared: stack.shared.clone(),
            tf_id: self.tf_id,
            data: std::cell::RefCell::new(NotificationPolicyData_ {
                depends_on: core::default::Default::default(),
                provider: std::option::Option::None,
                lifecycle: core::default::Default::default(),
                for_each: std::option::Option::None,
                provisioner: core::default::Default::default(),
                account_id: self.account_id,
                alert_type: self.alert_type,
                description: core::default::Default::default(),
                enabled: core::default::Default::default(),
                filters: core::default::Default::default(),
                mechanisms: self.mechanisms,
                name: self.name,
            }),
        }));
        stack.add_resource(out.0.clone());
        out
    }
}

pub struct NotificationPolicyRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for NotificationPolicyRef {
    fn new(shared: terrars::StackShared, base: std::string::String) -> Self {
        Self {
            shared: shared,
            base: base,
        }
    }
}

impl NotificationPolicyRef {
    fn extract_ref(&self) -> std::string::String {
        self.base.clone()
    }

    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `account_id` after provisioning.\nThe account id"]
    pub fn account_id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.account_id", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `alert_type` after provisioning.\nRefers to which event will trigger a Notification dispatch. You can use the endpoint to get available alert types which then will give you a list of possible values. This enum lists every alert type, not the ones a given account can create, since some types depend on entitlements or account type. To get the alert types an account can create, call `GET /accounts/{account_id}/alerting/v3/available_alerts`.\nAvailable values: \"abuse_report_alert\", \"access_custom_certificate_expiration_type\", \"advanced_ddos_attack_l4_alert\", \"advanced_ddos_attack_l7_alert\", \"advanced_http_alert_error\", \"attack_lifecycle\", \"bgp_advertisement_change\", \"bgp_hijack_notification\", \"billing_budget_alert\", \"billing_usage_alert\", \"block_notification_block_removed\", \"block_notification_new_block\", \"block_notification_review_rejected\", \"bot_traffic_basic_alert\", \"brand_protection_alert\", \"brand_protection_digest\", \"casb_weekly_digest\", \"clickhouse_alert_fw_anomaly\", \"clickhouse_alert_fw_ent_anomaly\", \"closed_port_scan_alert\", \"cloudforce_one_request_notification\", \"cmd_managed_defense_notification\", \"cni_maintenance_notification\", \"containers_security_alert\", \"custom_analytics\", \"custom_bot_detection_alert\", \"custom_ssl_certificate_event_type\", \"dedicated_ssl_certificate_event_type\", \"device_connectivity_anomaly_alert\", \"dex_device_connectivity_alert\", \"dex_synthetic_test_availability_alert\", \"dex_synthetic_test_latency_alert\", \"dos_attack_l4\", \"dos_attack_l7\", \"executive_communications\", \"expiring_service_token_alert\", \"failing_logpush_job_disabled_alert\", \"fbm_auto_advertisement\", \"fbm_dosd_attack\", \"fbm_volumetric_attack\", \"health_check_status_notification\", \"hostname_aop_custom_certificate_expiration_type\", \"http_alert_edge_error\", \"http_alert_origin_error\", \"image_notification\", \"image_resizing_notification\", \"incident_alert\", \"leaked_service_token_alert\", \"load_balancing_health_alert\", \"load_balancing_pool_enablement_alert\", \"log_explorer_ingest_rate_limit\", \"log_explorer_scheduled_query_results_alert\", \"logo_match_alert\", \"magic_endpoint_healthcheck_alert\", \"magic_tunnel_health_check_event\", \"magic_wan_tunnel_health\", \"maintenance_event_notification\", \"mtls_certificate_store_certificate_expiration_type\", \"open_port_scan_alert\", \"pages_event_alert\", \"radar_notification\", \"real_origin_monitoring\", \"scriptmonitor_alert_new_code_change_detections\", \"scriptmonitor_alert_new_hosts\", \"scriptmonitor_alert_new_malicious_hosts\", \"scriptmonitor_alert_new_malicious_scripts\", \"scriptmonitor_alert_new_malicious_url\", \"scriptmonitor_alert_new_max_length_resource_url\", \"scriptmonitor_alert_new_resources\", \"secondary_dns_all_primaries_failing\", \"secondary_dns_primaries_failing\", \"secondary_dns_warning\", \"secondary_dns_zone_successfully_updated\", \"secondary_dns_zone_validation_warning\", \"security_insights_alert\", \"sentinel_alert\", \"stakeout_credential_leak_alert\", \"stakeout_saved_query_daily_digest_alert\", \"stakeout_saved_query_immediate_alert\", \"stream_live_notifications\", \"synthetic_test_latency_alert\", \"synthetic_test_low_availability_alert\", \"traffic_anomalies_alert\", \"tunnel_health_event\", \"tunnel_update_event\", \"universal_ssl_event_type\", \"web_analytics_metrics_update\", \"workers_for_platforms_security_alert\", \"workers_observability_alert\", \"workers_observability_real_time_issue\", \"zone_aop_custom_certificate_expiration_type\"."]
    pub fn alert_type(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.alert_type", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `description` after provisioning.\nOptional description for the Notification policy."]
    pub fn description(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.description", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `enabled` after provisioning.\nWhether or not the Notification policy is enabled."]
    pub fn enabled(&self) -> terrars::PrimExpr<bool> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.enabled", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `filters` after provisioning.\nOptional filters that allow you to be alerted only on a subset of events for that alert type based on some criteria. This is only available for select alert types. See alert type documentation for more details."]
    pub fn filters(&self) -> NotificationPolicy_FiltersRef {
        NotificationPolicy_FiltersRef::new(
            self.shared().clone(),
            format!("{}.filters", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `mechanisms` after provisioning.\nList of IDs that will be used when dispatching a notification. IDs for email type will be the email address."]
    pub fn mechanisms(&self) -> NotificationPolicy_MechanismsRef {
        NotificationPolicy_MechanismsRef::new(
            self.shared().clone(),
            format!("{}.mechanisms", self.extract_ref()),
        )
    }

    #[doc = "Get a reference to the value of field `name` after provisioning.\nName of the policy."]
    pub fn name(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(
            self.shared().clone(),
            format!("{}.name", self.extract_ref()),
        )
    }
}

#[derive(Serialize)]
pub struct NotificationPolicy_Filters {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    limit: std::option::Option<terrars::ListField<terrars::PrimField<std::string::String>>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    product: std::option::Option<terrars::ListField<terrars::PrimField<std::string::String>>>,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    total_spend_dollars:
        std::option::Option<terrars::ListField<terrars::PrimField<std::string::String>>>,
}

impl NotificationPolicy_Filters {
    #[doc = "Set the field `limit`.\nUsed for configuring billing_usage_alert"]
    pub fn set_limit(
        mut self,
        v: impl std::convert::Into<terrars::ListField<terrars::PrimField<std::string::String>>>,
    ) -> Self {
        self.limit = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `product`.\nUsed for configuring billing_usage_alert"]
    pub fn set_product(
        mut self,
        v: impl std::convert::Into<terrars::ListField<terrars::PrimField<std::string::String>>>,
    ) -> Self {
        self.product = std::option::Option::Some(v.into());
        self
    }

    #[doc = "Set the field `total_spend_dollars`.\nUsed for configuring billing_budget_alert. Takes exactly one value, the budget threshold in US dollars, as a string greater than zero."]
    pub fn set_total_spend_dollars(
        mut self,
        v: impl std::convert::Into<terrars::ListField<terrars::PrimField<std::string::String>>>,
    ) -> Self {
        self.total_spend_dollars = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for NotificationPolicy_Filters {
    type O = terrars::BlockAssignable<NotificationPolicy_Filters>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildNotificationPolicy_Filters {}

impl BuildNotificationPolicy_Filters {
    pub fn build(self) -> NotificationPolicy_Filters {
        NotificationPolicy_Filters {
            limit: core::default::Default::default(),
            product: core::default::Default::default(),
            total_spend_dollars: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct NotificationPolicy_FiltersRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for NotificationPolicy_FiltersRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> NotificationPolicy_FiltersRef {
        NotificationPolicy_FiltersRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl NotificationPolicy_FiltersRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `limit` after provisioning.\nUsed for configuring billing_usage_alert"]
    pub fn limit(&self) -> terrars::ListRef<terrars::PrimExpr<std::string::String>> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.limit", self.base))
    }

    #[doc = "Get a reference to the value of field `product` after provisioning.\nUsed for configuring billing_usage_alert"]
    pub fn product(&self) -> terrars::ListRef<terrars::PrimExpr<std::string::String>> {
        terrars::ListRef::new(self.shared().clone(), format!("{}.product", self.base))
    }

    #[doc = "Get a reference to the value of field `total_spend_dollars` after provisioning.\nUsed for configuring billing_budget_alert. Takes exactly one value, the budget threshold in US dollars, as a string greater than zero."]
    pub fn total_spend_dollars(&self) -> terrars::ListRef<terrars::PrimExpr<std::string::String>> {
        terrars::ListRef::new(
            self.shared().clone(),
            format!("{}.total_spend_dollars", self.base),
        )
    }
}

#[derive(Serialize)]
pub struct NotificationPolicy_Mechanisms_Email {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    id: std::option::Option<terrars::PrimField<std::string::String>>,
}

impl NotificationPolicy_Mechanisms_Email {
    #[doc = "Set the field `id`.\nThe email address"]
    pub fn set_id(
        mut self,
        v: impl std::convert::Into<terrars::PrimField<std::string::String>>,
    ) -> Self {
        self.id = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for NotificationPolicy_Mechanisms_Email {
    type O = terrars::BlockAssignable<NotificationPolicy_Mechanisms_Email>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildNotificationPolicy_Mechanisms_Email {}

impl BuildNotificationPolicy_Mechanisms_Email {
    pub fn build(self) -> NotificationPolicy_Mechanisms_Email {
        NotificationPolicy_Mechanisms_Email {
            id: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct NotificationPolicy_Mechanisms_EmailRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for NotificationPolicy_Mechanisms_EmailRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> NotificationPolicy_Mechanisms_EmailRef {
        NotificationPolicy_Mechanisms_EmailRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl NotificationPolicy_Mechanisms_EmailRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `id` after provisioning.\nThe email address"]
    pub fn id(&self) -> terrars::PrimExpr<std::string::String> {
        terrars::PrimExpr::new(self.shared().clone(), format!("{}.id", self.base))
    }
}

#[derive(Serialize)]
pub struct NotificationPolicy_Mechanisms {
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    email: std::option::Option<std::vec::Vec<NotificationPolicy_Mechanisms_Email>>,
}

impl NotificationPolicy_Mechanisms {
    #[doc = "Set the field `email`.\n"]
    pub fn set_email(
        mut self,
        v: impl std::convert::Into<std::vec::Vec<NotificationPolicy_Mechanisms_Email>>,
    ) -> Self {
        self.email = std::option::Option::Some(v.into());
        self
    }
}

impl terrars::ToListMappable for NotificationPolicy_Mechanisms {
    type O = terrars::BlockAssignable<NotificationPolicy_Mechanisms>;

    fn do_map(self, base: std::string::String) -> Self::O {
        terrars::BlockAssignable::Dynamic(terrars::DynamicBlock {
            for_each: format!("${{{}}}", base),
            iterator: "each".into(),
            content: self,
        })
    }
}

pub struct BuildNotificationPolicy_Mechanisms {}

impl BuildNotificationPolicy_Mechanisms {
    pub fn build(self) -> NotificationPolicy_Mechanisms {
        NotificationPolicy_Mechanisms {
            email: core::default::Default::default(),
        }
    }
}

#[allow(dead_code)]
pub struct NotificationPolicy_MechanismsRef {
    shared: terrars::StackShared,
    base: std::string::String,
}

impl terrars::Ref for NotificationPolicy_MechanismsRef {
    fn new(
        shared: terrars::StackShared,
        base: std::string::String,
    ) -> NotificationPolicy_MechanismsRef {
        NotificationPolicy_MechanismsRef {
            shared: shared,
            base: base.to_string(),
        }
    }
}

impl NotificationPolicy_MechanismsRef {
    #[allow(dead_code)]
    fn shared(&self) -> &terrars::StackShared {
        &self.shared
    }

    #[doc = "Get a reference to the value of field `email` after provisioning.\n"]
    pub fn email(&self) -> terrars::SetRef<NotificationPolicy_Mechanisms_EmailRef> {
        terrars::SetRef::new(self.shared().clone(), format!("{}.email", self.base))
    }
}
