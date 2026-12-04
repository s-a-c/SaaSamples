//! S-339: PostgreSQL 19 RLS, leases, and the test harness of the SaaSamples design, measured
//! against `laravel-rust 0.1.4`.
//!
//! Spike code only. None of it enters the design's crates.

pub mod config;
pub mod connections;
pub mod lease;
pub mod order;
pub mod testing;

mod app;

pub use app::configure;

/// Claim 9: a unit test in the lib target, to see where `cargo test` runs it.
#[laravel::test]
fn lib_unit_marker() {
    order::record("lib::lib_unit_marker");
}
