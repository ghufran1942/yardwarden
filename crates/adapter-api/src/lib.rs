//! Adapter traits and the conformance suite of Yardwarden.

/// Conformance suite for adapters.
pub mod conformance;

/// Decode adapter.
pub mod decode;

/// Inference adapter.
pub mod infer;

/// Registry of the adapters.
pub mod registry;

/// Abilities that an adapter reports.
pub mod report;
