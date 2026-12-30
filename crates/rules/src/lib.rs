//! Tracker and rules of Yardwarden. No I/O, clock or randomness.

/// Approach rule.
pub mod approach;

/// Tracks that cross cameras.
pub mod cross;

/// Rule engine.
pub mod engine;

/// Position of the feet.
pub mod feet;

/// Fence and yard rules.
pub mod fence;

/// Head direction.
pub mod head;

/// Triggers of one visit.
pub mod join;

/// Alert levels.
pub mod level;

/// Peeking rule.
pub mod peek;

/// Reason sentences.
pub mod reason;

/// Replay of saved tracks.
pub mod replay;

/// Repeating approaches.
pub mod routine;

/// Mode schedules.
pub mod schedule;

/// Person tracker.
pub mod tracker;

/// Zones at a point.
pub mod zones;
