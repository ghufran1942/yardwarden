//! Database of Yardwarden: SQLite and PostgreSQL.

/// Queries for alerts.
pub mod alerts;

/// Activity log.
pub mod audit;

/// Queries for cameras.
pub mod cameras;

/// Database connection and migrations.
pub mod db;

/// Queries for devices.
pub mod devices;

/// Queries for events.
pub mod events;

/// Queries for guests.
pub mod guests;

/// Queries for jobs.
pub mod jobs;

/// Queries for labels.
pub mod labels;

/// Queries for models.
pub mod models;

/// Motion levels.
pub mod motion;

/// Queries for people.
pub mod people;

/// Queries for routines.
pub mod routines;

/// Saved events.
pub mod saves;

/// Text search vectors.
pub mod search;

/// Video file index.
pub mod segments;

/// Queries for sessions.
pub mod sessions;

/// Queries for settings.
pub mod settings;

/// Queries for tracks.
pub mod tracks;

/// Queries for users.
pub mod users;

/// Queries for zones.
pub mod zones;
