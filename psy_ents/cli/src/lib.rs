//! The Psy-Ents admin CLI's library: the version 4 art pipeline
//! (`psy_ents` decision 0002). The binary `psy-ents` in `main.rs` only parses
//! arguments and calls into here, so every step is testable without a
//! person or a model.

pub mod batch;
pub mod commands;
pub mod fake_seat;
pub mod ingest;
pub mod person_seat;
pub mod record;
pub mod scaffold;
pub mod seat;
pub mod stitch;
