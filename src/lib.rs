//! Score System Usability Scale (SUS) sheets and task logs from small usability tests.
//!
//! The crate has no dependencies. The binary `usability-test-kit` wraps `cli::run`.

pub mod checks;
pub mod cli;
pub mod csvio;
pub mod json;
pub mod report;
pub mod stats;
pub mod sus;
pub mod tasks;
pub mod text;
