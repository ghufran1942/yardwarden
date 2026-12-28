//! Stream service: cameras through go2rtc.

/// ONVIF discovery.
pub mod discover;
/// go2rtc control.
pub mod go2rtc;
/// Stream test.
pub mod probe;
/// Camera movement.
pub mod ptz;
/// Service start.
pub mod run;
/// Camera state.
pub mod status;
/// Talk channel.
pub mod talk;
/// Frame times.
pub mod times;
