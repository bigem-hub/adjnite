//! adjnite-core: pure domain logic for the adjnite personal goal engine.
//!
//! This crate is intentionally I/O-free. It contains models, validation,
//! planning/scheduling logic, sync primitives, and deterministic fallback
//! behavior. Storage, network, OS notifications, audio, and UI live in the
//! API and Android app.

pub mod error;
pub mod fallback;
pub mod ids;
pub mod model;
pub mod plan;
pub mod progress;
pub mod schedule;
pub mod srs;
pub mod sync;
pub mod validate;

pub use error::{CoreError, CoreResult};
