//! Detection service: model host and frame groups.

/// Frame groups.
pub mod group;
/// Model host.
pub mod host;
/// Speed measurement.
pub mod measure;
/// Peak load.
pub mod overflow;
/// Pose.
pub mod pose;
/// Service start.
pub mod run;
/// Test image.
pub mod selftest;
/// Model runs for other services.
pub mod serve;
/// Accelerator choice.
pub mod share;
