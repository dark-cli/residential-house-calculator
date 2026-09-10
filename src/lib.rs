//! Library entry point.
//!
//! Everything that main.rs needs to build the binary lives here. Keeping the
//! modules in a library also lets integration tests under `tests/` reach
//! internal functions like `collect_elements` and `process_all_elements`.

pub mod app_config;
pub mod calculations;
pub mod commands;
pub mod layers;
pub mod lsp;
pub mod types;
