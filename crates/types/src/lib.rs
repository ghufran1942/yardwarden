//! Shared types, message schemas and topics of Yardwarden.

/// Alerts and their deliveries.
pub mod alert;

/// Cameras.
pub mod camera;

/// Device capacity reports.
pub mod capacity;

/// Cluster state.
pub mod cluster;

/// Detections of a model.
pub mod detection;

/// Events and their triggers.
pub mod event;

/// Evidence packages.
pub mod evidence;

/// Normalized points and boxes.
pub mod geometry;

/// Service health.
pub mod health;

/// Identifiers.
pub mod ids;

/// Object labels for training.
pub mod label;

/// Home modes.
pub mod mode;

/// Model catalog entries.
pub mod model;

/// Motion levels.
pub mod motion;

/// Bus messages.
pub mod msg;

/// Names that two services derive the same way.
pub mod names;

/// HTTP problem details.
pub mod problem;

/// Secret values that do not print.
pub mod secret;

/// Platform settings.
pub mod settings;

/// Model input and output tensors.
pub mod tensor;

/// Instants and durations.
pub mod time;

/// Bus topics.
pub mod topic;

/// Person tracks.
pub mod track;

/// Users and roles.
pub mod user;

/// Camera zones.
pub mod zone;
