//! LSP support library — shared between the `house_calculator_lsp` binary
//! and integration tests. The binary is intentionally thin; nearly all of
//! the interesting logic lives here so it can be exercised directly.

pub mod schema;
pub mod context;
pub mod diagnose;
pub mod hover;
pub mod locate;
pub mod goto;
