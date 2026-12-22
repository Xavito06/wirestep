#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
//! Deterministic discrete-event network simulation core for `wirestep`.

pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");
