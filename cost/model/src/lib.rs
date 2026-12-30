//! The cost model: the `docs/cost.toml` each project keeps, the free limits
//! in `standards/radar/limits.toml`, the vendor blips in
//! `standards/radar/radar.json`, the detectors in `standards/radar/detectors.toml`, and the rules
//! (COST-001 to COST-010) that hold them together, the traffic profiles,
//! prices and user scales in `cost/pricing/` with the estimate they give
//! (decision 0004), each product API's `docs/api.toml` and its rules (API-001 to API-009, API-012), plus the per-PR summary, the renewals list,
//! and the financial ledger and runway (`money`).
//! The convention is in `standards/docs/cost.md`.
//!
//! No I/O: callers read the files and pass their text in, so pane and the
//! eval engine can use the same rules.

mod api_file;
mod api_rules;
mod cost_file;
mod detectors;
mod estimate;
mod finding;
mod health;
mod limits;
mod money;
mod month;
mod pricing;
mod radar;
mod render;
mod rules;
mod summary;
mod traffic;

pub use api_file::{API_FILE, Access, ApiFile, Endpoint, Share, Source, parse_api_file};
pub use api_rules::{
    ApiCode, ApiFinding, MIN_PRICE_MICRO_USD, NOT_ENDPOINTS, TERMS_MAX_DAYS, check_api_files,
};
pub use cost_file::{Cost, CostFile, Every, Plan, ReceivedBy, Revenue, Service, parse_cost_file};
pub use detectors::{
    Allow, Detection, Detector, Detectors, DetectorsFile, Exempt, Hit, Scan, SourceFile,
    ThreatHint, UNKNOWN_HOST, UnknownHost, check_drift, parse_detectors,
};
pub use estimate::{
    Estimate, MetricUse, ServiceCost, ServiceTraffic, VendorCost, estimate, split, users,
};
pub use finding::{Code, Finding};
pub use health::{
    BillingLine, HEALTH_OVERRIDES_FILE, Health, Meter, MoneySignal, Override, OverridesFile,
    USAGE_METERS, billing_meters, health, parse_overrides, usage_meters,
};
pub use limits::{Limit, LimitsFile, Scope, parse_limits};
pub use money::{
    ACTUALS_FILE, Actuals, BANK, Books, Deposit, HELD_BY_JIM, Line, OWED_JIM, OWED_LOANS,
    OWED_PLANET, OWED_SALARY, Offset, PLANET, PaidBy, Payee, Payment, Position, REPO_WIDE,
    RUNWAY_FILE, Runway, RunwayFile, SALARY, SALARY_CAP_CENTS, SHARE_PERCENT, Spend, Statement,
    Status, Totals, expense_account, ledger, month_lines, parse_actuals, parse_runway_file,
    revenue_account, runway, split_shared_costs, totals,
};
pub use month::Month;
pub use pricing::{
    Metered, PRICING_DIR, PriceFile, PricePlan, SCALES_FILE, Scale, ScalesFile, parse_price_file,
    parse_scales,
};
pub use radar::{Blip, Radar, parse_radar};
pub use render::render_limits;
pub use rules::{
    COST_FILE, Decision, Project, REVIEW_MAX_DAYS, Renewal, check_account, check_project,
    monthly_cents, render_renewals, renewals,
};
pub use summary::{
    BudgetChange, ProjectChange, Snapshot, Summary, UsageChange, render_summary, summarize,
};
pub use traffic::{
    AUTH0_MAU, DEFAULT_TRAFFIC_FILE, DefaultTrafficFile, Driver, Traffic, parse_default_traffic,
};
