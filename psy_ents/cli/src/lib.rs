//! The Psy-Ents admin CLI's library: the version 4 art pipeline
//! (`psy_ents` decision 0002). The binary `psy-ents` in `main.rs` only parses
//! arguments and calls into here, so every step is testable without a
//! person or a model.

pub mod batch;
pub mod batch_page;
pub mod bind;
pub mod cast_sheet;
pub mod check;
pub mod commands;
pub mod contact;
pub mod fake_seat;
pub mod ingest;
pub mod key;
pub mod locate;
pub mod person_seat;
pub mod pose;
pub mod record;
pub mod review;
pub mod scaffold;
pub mod seat;
pub mod stitch;
