//! Frame bus between the motion service and the detection service.

/// Frame and frame header.
pub mod frame;

/// Shared memory ring for pixels.
pub mod ring;

/// Loopback TCP transport.
pub mod tcp;

/// Unix socket for frame headers.
pub mod unix;
