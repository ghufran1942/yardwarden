//! Adapter for Hailo accelerators.

/// Video decode.
pub mod decode;
/// Model inference.
pub mod infer;
/// Ability report.
pub mod report;
/// Calls into the runtime libraries.
pub mod sys;
