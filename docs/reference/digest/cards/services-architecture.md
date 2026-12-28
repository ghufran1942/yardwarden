# services-architecture

Services, groups, interfaces, setups, output checks, internal data flow rules. Locators: `sources/<ID>.md`.

## Structure
- S1-X01: Hardware stays behind adapters: the core has no code for a specific chip; a new device needs a new adapter, not a new platform.
- S1-R04: The platform has its own video services, uses go2rtc for streams and FFmpeg for recording, and does not need Frigate.
- S1-R98: Eleven small services do the work, in three groups; each service has one job, can restart alone, and can run on a different computer.
- S1-X06: The motion and detection services of one camera run on the same device, because raw frames are too large for the network.
- S1-I01: Video group: Stream service (Connects to each camera), Recorder (Writes video to disk), Motion service (Finds motion, picks frames).
- S1-I02: Analysis group: Detection service (Runs the chosen model), Event engine (Tracks and intrusion rules), Enrichment service (Faces, plates, and sound).
- S1-I03: Hub group: Web and API (Pages, users, settings), Coordinator (Balances load and jobs), Alert service (Phone, MQTT, lights), Playback service (Timeline, clips, previews), Model service (Models, labels, tests).
- S1-I04: Flow: Cameras (RTSP streams) -> Video group -> Analysis group -> Hub group; Hub group <-> User (Browser and phone); Hub group <-> Training worker (Optional, any GPU); Video group <-> Adapters; Analysis group <-> Adapters; Decode adapter, Inference adapter and Training worker -> hardware (CPU, NVIDIA, Intel, Apple silicon, Jetson, AMD, Coral, Hailo, Rockchip).
- S1-X07: Only the adapters know the hardware: the Decode adapter and the Inference adapter are the only hardware code.
- S1-I05: The services talk through an HTTP API and MQTT.
- S1-D03: The hub: the five services of the hub group (Web and API, Coordinator, Alert service, Playback service, Model service).
- S1-R99: Stream service: copies Many; if it stops, its cameras have no video until it restarts.
- S1-R100: Recorder: copies Many; if it stops, its cameras do not record, but alerts continue.
- S1-R101: Motion service: copies Many; if it stops, its cameras have no motion marks or detection, but recording continues.
- S1-R102: Detection service: copies Many; if it stops, the coordinator moves its cameras to another copy.
- S1-R103: Event engine: copies One; if it stops, no new events, but recording continues.
- S1-R104: Enrichment service: copies Many; if it stops, no names, plates, or sound events, but intrusion alerts continue.
- S1-R105: Web and API: copies One; if it stops, no web pages, but recording and alerts continue.
- S1-R106: Coordinator: copies One; if it stops, cameras stay on their present devices.
- S1-R107: Alert service: copies One; if it stops, alerts wait, and are marked as late when it returns.
- S1-R108: Playback service: copies Many; if it stops, no playback, but live view continues.
- S1-R109: Model service: copies One; if it stops, no model changes or training, but detection continues.
- S1-R110: A stopped service restarts without help from the user.
- S1-R111: In cluster mode, each service that has one copy also has a standby copy on another device.
- S1-R112: One Docker Compose file starts all services on one computer, so a small setup stays simple.
- S1-R113: The database and the MQTT broker are standard programs, not services of this project.
- S1-I06: Setup Small: hub and video on a Mini PC; detection on the same mini PC; training None.
- S1-I07: Setup Medium: hub and video on a Mini PC or NAS; detection on a Mini PC with an accelerator; training on a GPU PC, on when necessary.
- S1-I08: Setup Large: hub and video on a Server; detection on a Jetson or GPU server; training on a GPU server.
- S1-X08: The video group uses two proven open-source programs (go2rtc, FFmpeg), so the project does not write its own stream or codec code.
- S1-R114: go2rtc (MIT license) connects to each camera and shares the stream with the other parts and the browser.
- S1-I69: Link "go2rtc": https://pkg.go.dev/github.com/AlexxIT/go2rtc ; supports: "go2rtc (MIT license) connects to each camera and shares the stream with the other parts and the browser."
- S1-R115: FFmpeg writes the high-resolution stream to disk in short files; it copies the video and does not encode it again, which keeps the CPU load low.
- S1-R116: The decode adapter turns the low-resolution stream into frames for motion and person detection.
- S1-R117: The hub keeps an index of the files; the timeline, clips, and retention use this index.
- S1-R118: Recording does not depend on detection: if the model stops, the cameras still record.

## Restart, output checks
- S1-C09: Q15 Service failure: A stopped service restarts in less than 10 seconds, and the other services continue.
- S1-C12: Q18 Output checks: In less than 15 seconds, the platform finds a stream, recorder, or detection service that runs but gives no output.
- S1-R155: A service can run and still do nothing; the platform checks what each service produces, and restarts a service that fails the check.
- S1-C36: Output check, Stream service: the newest frame is less than 5 seconds old.
- S1-R156: Output check, Recorder: the current file grows.
- S1-C37: Output check, Detection service: a stored test image gives the correct result every 10 seconds.
- S1-R157: Output check, Event engine: a test track produces a test event.
- S1-C38: Output check, Alert service: a test alert reaches each path one time each day.
- S1-R295: Risk: many services; effect: more setup, more tests, and faults that are hard to find; response: use one repository, one version number, one Compose file, and one page that shows the health of all services.

## Interfaces and data stores
- S1-R22: F14: Supply an HTTP API and MQTT messages for other systems.
- S1-I19: Each recording file name includes the camera, the time, and the device, so two devices never write the same file.
- S1-I32: Detections use one format: label, score, and a box in values from 0 to 1.
- S1-I33: At startup, each adapter reports its device, free memory, supported model families, number formats, measured speed, and if it can train.
- S1-I43: Each detection has the time of its frame; the live view uses this time to draw boxes in the correct place on the faster video.
- S1-I66: Settings, zones, users, jobs: storage SQLite; default retention Until deleted.
- S1-C71: Events and tracks: storage SQLite; default retention 90 days.
- S1-C72: Continuous recording: storage Disk or NAS; default retention 15 days, and 1 to 365 days as a user setting.
- S1-C73: Event clips and snapshots: storage Disk or NAS; default retention 30 days.
- S1-I67: Training images and labels: storage Disk, COCO format; default retention Until deleted.
- S1-C74: Models: storage Disk, ONNX, with version and test results; default retention Current and last 3.
- S1-X19: The project does not write its own voting or database copy software; it uses etcd for votes and Patroni for PostgreSQL.
- S1-R131: Small systems use SQLite; large systems and clusters use PostgreSQL, because many devices write events at the same time.
