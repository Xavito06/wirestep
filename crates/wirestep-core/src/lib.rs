#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
//! Deterministic discrete-event network simulation core for `wirestep`.

/// Semantic version of the `wirestep-core` crate (matches the workspace version).
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");
