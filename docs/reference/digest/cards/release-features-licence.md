# release-features-licence

Version 1.0 feature list, licence and trademark rules, open decisions. Locators: `sources/<ID>.md`.

## Version 1.0 features
- S1-R58: Version 1.0 is the first public release, and it includes every feature in the feature list (pp.6-7).
- S1-R59: Feature: camera setup, live view, continuous and event recording, timeline, and retention.
- S1-R60: Feature: person detection and tracking.
- S1-R61: Feature: zone, fence line, and door editor.
- S1-R62: Feature: approach and fence crossing events.
- S1-R63: Feature: phone alerts with a snapshot and a clip.
- S1-R64: Feature: Home, Away, and Night modes.
- S1-R65: Feature: model choice between two model families.
- S1-R66: Feature: "Correct" and "False alert" buttons.
- S1-R67: Feature: CPU and NVIDIA adapters.
- S1-R68: Feature: motion focus: the live view enlarges the cameras that detect motion.
- S1-R69: Feature: playback with a timeline that highlights motion and events.
- S1-R70: Feature: cluster mode that moves services to another device after a failure.
- S1-R71: Feature: load balancer for image processing.
- S1-R72: Feature: health checks for services, cameras, and clocks.
- S1-R73: Feature: two alert paths, and a watch from outside the home.
- S1-R74: Feature: updates one device at a time.
- S1-R75: Feature: setup wizard, rule test on old video, and a reason for each alert.
- S1-R76: Feature: phone web app and two-way talk.
- S1-R77: Feature: backup and restore, activity log, and guest access.
- S1-R78: Feature: evidence export.
- S1-R79: Feature: learned routine.
- S1-R80: Feature: label editor, with boxes suggested by the current model.
- S1-R81: Feature: training worker for an NVIDIA GPU, then for a Mac with Apple silicon.
- S1-R82: Feature: model comparison, approval, and rollback.
- S1-R83: Feature: peeking events, with head direction from a pose model.
- S1-R84: Feature: Intel and Apple silicon adapters.
- S1-R85: Feature: one event for one person across many cameras.
- S1-R86: Feature: a second check of each alert by a vision-language model.
- S1-R87: Feature: automatic response with lights, sirens, or recorded speech.
- S1-R88: Feature: known people, packages, vehicles, and animals.
- S1-R89: Feature: Jetson, AMD, Coral, Hailo, and Rockchip adapters.
- S1-R90: Feature: a community list of adapters and models.
- S1-R91: Feature: search of events by text.
- S1-R92: Feature: license plate recognition.
- S1-R93: Feature: sound detection.
- S1-R94: Feature: camera autotracking for cameras that can turn.
- S1-R95: Feature: written summaries of events.
- S1-R96: Feature: Home Assistant integration.
- S1-R97: Version 1.0 replaces the Frigate recorder and the other main functions in the Frigate documentation, and supplies the Frigate+ functions: image submission, labels, fine-tuned models, and model export.
- S1-I68: Link "Frigate documentation": https://docs.frigate.video/plus ; supports: "Version 1.0 replaces the Frigate recorder and the other main functions in the Frigate documentation."

## Licence, name, model licences
- S1-X43: The full repository uses AGPL-3.0, because YOLO is a built-in option; Ultralytics requires projects that use its models to be AGPL-3.0 or to buy a license.
- S1-I76: Link "Ultralytics": https://www.ultralytics.com/blog/is-yolo-free-for-commercial-use ; supports: "Ultralytics requires projects that use its models to be AGPL-3.0 or to buy a license (Ultralytics)."
- S1-X53: The license statement is not legal advice ("This is not legal advice.").
- S1-X44: The project needs its own name and logo; the Frigate code is MIT, but its name and logo are trademarks.
- S1-I77: Link "Frigate trademark policy": https://raw.githubusercontent.com/blakeblackshear/frigate/HEAD/TRADEMARK.md ; supports: "The Frigate code is MIT, but its name and logo are trademarks (Frigate trademark policy)."
- S1-X45: If the project copies Frigate code, it must keep the MIT notice.
- S1-X46: The repository must not include Frigate+ models.
- S1-I52: Model family YOLO26: license AGPL-3.0; availability Version 1.0.
- S1-I53: Model family RF-DETR, Nano to Large: license Apache 2.0; availability Version 1.0.
- S1-I74: Link "Apache 2.0": https://roboflow.com/model-licenses/rf-detr ; supports: "Apache 2.0"
- S1-I54: Model family YOLOX: license Apache 2.0; availability Version 1.0.
- S1-I55: Model family User's ONNX file: license: the user must check; availability Version 1.0.
- S1-I56: Model family YOLO27: license Not confirmed; availability: launch expected in early 2027.
- S1-I75: Link "Launch expected in early 2027": https://docs.ultralytics.com/models/yolo27 ; supports: "Launch expected in early 2027"

## Open decisions
- S1-R322: Open decision: get a trademark check for the name Yardwarden; WardenCam is a similar name for a home camera app.
- S1-I78: Link "WardenCam": http://www.wardencam360.com/ ; supports: "WardenCam is a similar name for a home camera app."
- S1-R323: Open decision: choose the first hub device and the first training device.
- S1-R324: Open decision: confirm the targets in the quality requirements.
