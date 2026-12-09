//! Times the cold path (parse and validate the policies, parse the entities)
//! and the per-check path. Run natively and on wasm32-wasip1 under Node (the
//! V8 engine Workers use): see README.md.

use std::time::Instant;

use auth_sdk_cedar_spike::{Engine, SAMPLE_ENTITIES};

fn main() {
    // Unvalidated first, so both are measured cold.
    let start = Instant::now();
    let unvalidated_ok = Engine::new_unvalidated().is_ok();
    let unvalidated_us = start.elapsed().as_micros();

    let start = Instant::now();
    let Ok(engine) = Engine::new() else {
        eprintln!("policies failed to load");
        std::process::exit(1);
    };
    let engine_us = start.elapsed().as_micros();

    let start = Instant::now();
    let Ok(entities) = engine.entities(SAMPLE_ENTITIES) else {
        eprintln!("entities failed to load");
        std::process::exit(1);
    };
    let entities_us = start.elapsed().as_micros();

    let checks = [
        (
            "User::\"auth0|jim\"",
            "Action::\"appoint\"",
            "App::\"cookbook\"",
        ),
        (
            "User::\"auth0|ana\"",
            "Action::\"edit\"",
            "Recipe::\"chili\"",
        ),
        (
            "User::\"auth0|bo\"",
            "Action::\"edit\"",
            "Recipe::\"chili\"",
        ),
        ("User::\"auth0|bo\"", "Action::\"edit\"", "Recipe::\"pie\""),
        (
            "User::\"auth0|cy\"",
            "Action::\"view\"",
            "Recipe::\"chili\"",
        ),
    ];
    let start = Instant::now();
    let first = engine.check(&entities, checks[0].0, checks[0].1, checks[0].2);
    let first_us = start.elapsed().as_micros();

    let n: u32 = 20_000;
    let mut allowed = 0u32;
    let start = Instant::now();
    for i in 0..n {
        let (p, a, r) = checks[(i as usize) % checks.len()];
        allowed += u32::from(engine.check(&entities, p, a, r).allowed);
    }
    let per_check_ns = start.elapsed().as_nanos() / u128::from(n);

    // Entities parsed per request, as a Worker would from D1 rows.
    let m: u32 = 2_000;
    let start = Instant::now();
    for _ in 0..m {
        let Ok(e) = engine.entities(SAMPLE_ENTITIES) else {
            std::process::exit(1)
        };
        allowed += u32::from(
            engine
                .check(&e, checks[1].0, checks[1].1, checks[1].2)
                .allowed,
        );
    }
    let per_request_ns = start.elapsed().as_nanos() / u128::from(m);

    println!("engine_new_us={engine_us}");
    println!("engine_new_unvalidated_us={unvalidated_us} ok={unvalidated_ok}");
    println!("entities_parse_us={entities_us}");
    println!("first_check_us={first_us} allowed={}", first.allowed);
    println!("per_check_ns={per_check_ns}");
    println!("per_request_parse_and_check_ns={per_request_ns}");
    println!("allowed_count={allowed}");
}
