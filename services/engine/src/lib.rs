//! Event engine: rules on live detections.

/// Camera follow.
pub mod follow;
/// Routines.
pub mod learn;
/// Live detections.
pub mod live;
/// Saved events.
pub mod persist;
/// Service start.
pub mod run;
/// Test track.
pub mod selftest;
/// Saved tracks.
pub mod tracks;
