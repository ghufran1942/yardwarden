//! Recorder: files, retention and disk protection.

/// Event clips.
pub mod clips;
/// File fingerprints.
pub mod fingerprint;
/// File index.
pub mod index;
/// NAS copy.
pub mod nas;
/// Retention plan.
pub mod plan;
/// Last seconds in memory.
pub mod prebuffer;
/// Service start.
pub mod run;
/// Free-space plan.
pub mod space;
/// Still images.
pub mod stills;
/// Deletion.
pub mod sweep;
/// Recording volumes.
pub mod volume;
/// Recording files.
pub mod writer;
