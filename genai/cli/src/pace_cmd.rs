//! `genai pace`: six-day credit pacing calculator (`genai decision 0001`).

use std::process::ExitCode;

use anyhow::Result;
use clap::Args as ClapArgs;

use genai_model::pacing::{
    ACTOR_OVERFLOW_CAP, DEFAULT_T7, FORGE_WRITER_CAP, PacingInput, WindowStatus, evaluate_pacing,
};

/// CLI options for `genai pace`.
#[derive(ClapArgs, Debug)]
pub struct Args {
    /// Seven-day utilization in 0.0..=1.0.
    #[arg(long)]
    pub u7: f64,
    /// Days remaining until the seven-day reset (0.0..=7.0).
    #[arg(long)]
    pub days_to_reset: f64,
    /// Five-hour utilization in 0.0..=1.0.
    #[arg(long)]
    pub u5: Option<f64>,
    /// Five-hour window reported status `rejected`.
    #[arg(long)]
    pub five_hour_rejected: bool,
    /// Seven-day window reported status `rejected`.
    #[arg(long)]
    pub seven_day_rejected: bool,
    /// Session reported `isUsingOverage = true`.
    #[arg(long)]
    pub overage: bool,
    /// Currently working threads (`W`).
    #[arg(long, default_value_t = 0)]
    pub working: usize,
    /// Per-thread weekly burn rate per hour (`t7`).
    #[arg(long, default_value_t = DEFAULT_T7)]
    pub t7: f64,
    /// Currently active forge-writing draft PR threads.
    #[arg(long, default_value_t = 0)]
    pub active_forge_writers: usize,
}

/// Run `genai pace`.
///
/// # Errors
///
/// Returns an error if pacing inputs fail validation or JSON serialization fails.
pub fn run(args: &Args, json: bool) -> Result<ExitCode> {
    let input = PacingInput {
        u7: args.u7,
        days_to_reset: args.days_to_reset,
        u5: args.u5,
        five_hour_status: if args.five_hour_rejected {
            WindowStatus::Rejected
        } else {
            WindowStatus::Allowed
        },
        seven_day_status: if args.seven_day_rejected {
            WindowStatus::Rejected
        } else {
            WindowStatus::Allowed
        },
        is_using_overage: args.overage,
        working: args.working,
        t7: args.t7,
        active_forge_writers: args.active_forge_writers,
        forge_writer_cap: FORGE_WRITER_CAP,
        actor_overflow_cap: ACTOR_OVERFLOW_CAP,
    };

    let decision = evaluate_pacing(&input)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&decision)?);
    } else {
        println!(
            "status={:?} | L={:.4} | g={:+.4} | W*={} | start={} (pr_workers={}, actor_workers={})",
            decision.status,
            decision.target_line,
            decision.gap,
            decision.w_star,
            decision.total_to_start,
            decision.pr_workers,
            decision.actor_workers,
        );
        println!("reason: {}", decision.reason);
    }
    Ok(ExitCode::SUCCESS)
}
