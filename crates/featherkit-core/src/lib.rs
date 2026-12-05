//! Pure-logic data processing crate for FeatherKit.
//!
//! This crate intentionally has no dependency on `cpui` so all encoders,
//! converters, formatters, generators, testers, and text utilities remain
//! fast, reusable, and thoroughly unit-testable.

pub mod encode;
pub mod error;

pub use error::{CoreError, CoreResult};
