# models-and-training

Model choice, families, comparison, training worker, labels, rollback. Locators: `sources/<ID>.md`.

## Requirements
- S1-R01: The user picks the model; the platform recommends one but does not force it.
- S1-R03: Training is optional and separate: a worker on a stronger computer trains the model, and the cameras never depend on it.
- S1-R16: F8: Let the user pick the model for all cameras or for each camera.
- S1-R17: F9: Compare models on the user's own video before a change.
- S1-R18: F10: Let the user mark an alert as correct or false, and save the image for training.
- S1-R19: F11: Send training jobs to a worker on a different computer.
- S1-R20: F12: Test a new model against the current one, and let the user go back to the old one.
- S1-R53: Q7 Worker failure: Cameras and alerts continue when the training worker stops.
- S1-C03: Q4 Same results: On the same test video, each device is within 2 mAP points of the reference device.

## Model choice
- S1-R241: The hub shows the models that the adapter can run, with size, license, and training support.
- S1-R242: The user runs a model comparison on saved video; the result shows speed, missed people, and false detections.
- S1-R243: The user selects a model for all cameras or for one camera.
- S1-R244: The platform loads the new model while the old one still runs, then changes over.
- S1-R245: If the new model fails, the platform keeps the old one.
- S1-I52: Model family YOLO26: license AGPL-3.0; availability Version 1.0.
- S1-I53: Model family RF-DETR, Nano to Large: license Apache 2.0; availability Version 1.0.
- S1-I74: Link "Apache 2.0": https://roboflow.com/model-licenses/rf-detr ; supports: "Apache 2.0"
- S1-I54: Model family YOLOX: license Apache 2.0; availability Version 1.0.
- S1-I55: Model family User's ONNX file: license: the user must check; availability Version 1.0.
- S1-I56: Model family YOLO27: license Not confirmed; availability: launch expected in early 2027.
- S1-I75: Link "Launch expected in early 2027": https://docs.ultralytics.com/models/yolo27 ; supports: "Launch expected in early 2027"
- S1-R246: Each model has its own score threshold, because the same score means different things in different models.
- S1-R184: The hub uses the adapter report to hide models that cannot run and to recommend one that can.
- S1-R185: A converted model can lose accuracy; requirement Q4 checks each one before use.
- S1-X24: Some small accelerators run only small, converted models; RF-DETR may not run on them, so a YOLO-type model must stay available.
- S1-X25: RF-DETR sets the batch size automatically only on CUDA; the Mac worker must choose a fixed size.
- S1-R266: A test of a different model must process the video again, so it takes much longer; it runs when the load is low.

## Training
- S1-R247: The user installs the worker on a stronger computer and enters a pairing code.
- S1-R248: The worker calls the hub, so it needs no open port; it reports its hardware.
- S1-R249: The user selects a model and starts a job, or sets training hours.
- S1-R250: The worker downloads the labeled images, trains, and saves its progress; after a stop, it continues from the last save.
- S1-R251: The worker exports the model to ONNX and returns it.
- S1-R252: The hub tests the old and new models on images that were not used in training.
- S1-R253: The user approves the new model; the old one stays available for rollback.
- S1-R254: Labels stay in one neutral format, so they survive a change of model.
- S1-X30: Training results do not move from one model family to another.
- S1-R206: Learn: the user marks the alert as correct or false; the image goes to the training set.
- S1-R80: Feature: label editor, with boxes suggested by the current model.
- S1-R81: Feature: training worker for an NVIDIA GPU, then for a Mac with Apple silicon.
- S1-R82: Feature: model comparison, approval, and rollback.
- S1-X05: Out of scope for now: models trained from zero; the platform fine-tunes existing models.

## Data, tokens, tests
- S1-I67: Training images and labels: storage Disk, COCO format; default retention Until deleted.
- S1-C74: Models: storage Disk, ONNX, with version and test results; default retention Current and last 3.
- S1-X40: The platform does not accept uploaded .pt files, because they can run harmful code; it accepts ONNX.
- S1-R285: Each worker has its own token, which the user can cancel.
- S1-X47: Risk: few training images; effect: the new model is worse; response: never replace a model that does not win the test.
- S1-X50: Clean data split: frames from one clip never appear in both training and test sets.
- S1-R288: The user can delete all images of an event, including its training copies.
