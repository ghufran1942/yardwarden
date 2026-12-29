//! Model family code of Yardwarden: input scaling and output decoding.

/// Comparison of vectors.
pub mod embed;

/// Removal of impossible detections.
pub mod filter;

/// Input scaling.
pub mod letterbox;

/// Model manifest checks.
pub mod manifest;

/// Overlap suppression.
pub mod nms;

/// Face points of pose models.
pub mod pose;

/// RF-DETR output.
pub mod rfdetr;

/// Models that the user supplies.
pub mod user;

/// YOLO26 output.
pub mod yolo26;

/// YOLOX-type output.
pub mod yolox;
