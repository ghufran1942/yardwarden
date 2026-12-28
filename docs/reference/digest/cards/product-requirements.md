# product-requirements

Product scope, functional requirements F1-F42, quality requirements Q1-Q22. Locators: `sources/<ID>.md`.

## Scope
- S1-D01: Yardwarden: a platform that watches live camera video at home and warns the user when a person approaches the door, enters the fenced area, or looks into a window; it is open source, runs on the user's own hardware, and can learn from the user's own cameras.
- S1-X01: Hardware stays behind adapters: the core has no code for a specific chip; a new device needs a new adapter, not a new platform.
- S1-R01: The user picks the model; the platform recommends one but does not force it.
- S1-R02: The model finds people and rules find intrusions; rules can be read, tested, and changed without training.
- S1-R03: Training is optional and separate: a worker on a stronger computer trains the model, and the cameras never depend on it.
- S1-R04: The platform has its own video services, uses go2rtc for streams and FFmpeg for recording, and does not need Frigate.
- S1-D02: First user: a homelab owner who has RTSP cameras and can run Docker.
- S1-R05: In scope: any number of cameras on a local network; the hardware sets the limit, not the code.
- S1-R06: In scope: intrusion events, alerts, recording, review, labels, and local training.
- S1-R07: In scope: Linux on x86 and ARM, and macOS on Apple silicon.
- S1-X02: Out of scope for now: a paid cloud service, billing, and many customers on one server.
- S1-X03: Out of scope for now: calls to the police or to a monitoring company.
- S1-X04: Out of scope for now: identification of strangers by face.
- S1-X05: Out of scope for now: models trained from zero; the platform fine-tunes existing models.

## Functional requirements F1-F42
- S1-R08: Each requirement has an ID so that a test can point to it; the numbers are proposed targets and must be confirmed on real hardware before version 1.0.
- S1-R09: F1: Connect to cameras with RTSP or ONVIF, in H.264 and H.265, and show live video in the browser.
- S1-R10: F2: Use a low-resolution stream at 15 frames per second for detection, and a separate high-resolution stream at the full camera frame rate for live view and recording.
- S1-R11: F3: Detect people and give each person a track ID.
- S1-R12: F4: Let the user draw zones, fence lines, door areas, window areas, and privacy masks.
- S1-R13: F5: Detect approach, fence crossing, and peeking as separate events.
- S1-R14: F6: Send an alert with a snapshot and a clip.
- S1-R15: F7: Support Home, Away, and Night modes, with schedules.
- S1-R16: F8: Let the user pick the model for all cameras or for each camera.
- S1-R17: F9: Compare models on the user's own video before a change.
- S1-R18: F10: Let the user mark an alert as correct or false, and save the image for training.
- S1-R19: F11: Send training jobs to a worker on a different computer.
- S1-R20: F12: Test a new model against the current one, and let the user go back to the old one.
- S1-R21: F13: Record video, show it on a timeline, delete old video automatically, and keep saved events.
- S1-R22: F14: Supply an HTTP API and MQTT messages for other systems.
- S1-R23: F15: Share cameras between many recording and detection devices, and let the user add a device at any time.
- S1-R24: F16: Let the user change the detection frame rate in the web interface, for all cameras or for each camera, with no restart.
- S1-R25: F17: Enlarge the cameras that detect motion in the live view, and let the user turn this off.
- S1-R26: F18: Play back recorded video by date and time, for one camera or for several cameras together.
- S1-R27: F19: Highlight each time with motion on the playback timeline, and let the user go to the next or previous motion.
- S1-R28: F20: Run as a cluster of devices, and move the services of a failed device to other devices, automatically or by a user command.
- S1-R29: F21: Save recordings on a NAS as an option, so that every device can read them.
- S1-R30: F22: Run standby services on one or more backup devices, which take over from the main device in the order that the user sets.
- S1-R31: F23: Balance the detection load between accelerators and between devices.
- S1-R32: F24: Detect only the area with motion, change the detection rate automatically, and process frames from many cameras together.
- S1-R33: F25: Run face and license plate recognition only on the best frame of each person or vehicle.
- S1-R34: F26: Save each event to disk before the alert is sent, and send alerts on two paths.
- S1-R35: F27: Warn the user when a camera is covered, moved, out of focus, or offline.
- S1-R36: F28: Let a system outside the home warn the user when the full platform stops.
- S1-R37: F29: Update one device at a time, and go back to the old version if the update fails.
- S1-R38: F30: Protect the disks: keep free space, warn before a disk fails or fills, and continue on another disk after a failure.
- S1-R39: F31: Record in a rolling window that the user sets for each camera, such as the last 15 days.
- S1-R40: F32: Guide the first setup: find cameras, test streams, and suggest zones.
- S1-R41: F33: Test a rule change on old video before it becomes active.
- S1-R42: F34: Show the reason for each alert in plain words.
- S1-R43: F35: Supply a phone web app with alerts, live view, and playback.
- S1-R44: F36: Back up and restore settings, zones, labels, and models in one encrypted file.
- S1-R45: F37: Keep a log of who viewed, exported, deleted, or changed something.
- S1-R46: F38: Let the user talk through a camera that has a speaker, and hear the reply if it has a microphone.
- S1-R47: F39: Give a guest access to selected cameras for a limited time.
- S1-R48: F40: Export a clip as evidence, with the time, the camera name, and a check that shows if someone changed it.
- S1-R49: F41: Learn normal events, and suggest fewer alerts for them.
- S1-R50: F42: Apply all intrusion rules to live video in real time; the rule test on old video uses the same code.

## Quality requirements Q1-Q22
- S1-R51: Q1 Hardware independence: The same core code runs on every supported device.
- S1-C01: Q2 CPU fallback: One camera at 5 frames per second on a 4-core CPU, with no accelerator.
- S1-C02: Q3 Alert delay: 95% of alerts leave the hub less than 2 seconds after the rule becomes true.
- S1-C03: Q4 Same results: On the same test video, each device is within 2 mAP points of the reference device.
- S1-C04: Q5 Camera recovery: Reconnect less than 30 seconds after the camera returns, and show the gap on the timeline.
- S1-R52: Q6 Offline work: Detection, rules, and recording work with no internet connection.
- S1-R53: Q7 Worker failure: Cameras and alerts continue when the training worker stops.
- S1-C05: Q8 False alerts: Fewer than 1 for each camera each day, after setup.
- S1-R54: Q9 Moving: A user can move settings, labels, and models to a new device with one export file.
- S1-C06: Q10 Camera count: No fixed limit in the code; tests run with 1, 16, 64, and 128 cameras.
- S1-R55: Q11 Overload: Recording continues, detection slows down, and the user gets a warning.
- S1-C07: Q12 Frame rates: Detection runs at 15 frames per second by default; live view and recording keep the full camera frame rate, and detection load does not change them.
- S1-R56: Q13 Hub failure: Recording devices continue to record when the hub stops, and send their file index when it returns.
- S1-C08: Q14 Playback: Video starts less than 1 second after the user selects a time.
- S1-C09: Q15 Service failure: A stopped service restarts in less than 10 seconds, and the other services continue.
- S1-C10: Q16 Device failure: In a cluster with 3 or more votes, services with a hot standby run again in less than 10 seconds, and the others in less than 30 seconds, if the other devices have enough capacity.
- S1-C11: Q17 Load balance: No device stays above 80% load for more than 60 seconds while another device has free capacity.
- S1-C12: Q18 Output checks: In less than 15 seconds, the platform finds a stream, recorder, or detection service that runs but gives no output.
- S1-C13: Q19 Clocks: All devices agree to 100 milliseconds, and all cameras to 1 second.
- S1-R57: Q20 Full disk: A full recording disk never stops recording, the database, or alerts.
- S1-C14: Q21 Setup time: A new user sees the first camera and gets a test alert in less than 10 minutes after installation.
- S1-C15: Q22 Rule test: A test of 7 days for one camera takes less than 1 minute, when only the zones or times change.
