#![deny(clippy::float_arithmetic)]
#![warn(missing_docs, clippy::print_stdout, clippy::print_stderr)]
//! Deterministic discrete-event network simulation core for `wirestep`.

/// Semantic version of the `wirestep-core` crate (matches the workspace version).
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");
