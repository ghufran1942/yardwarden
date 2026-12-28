# Decisions: my-feature

STATUS: confirmed by the user on 2026-12-28. No design decision is open.

Goal: build the system described in `docs/reference`.

## Decided by the user

| ID | Question | Answer | Effect |
| --- | --- | --- | --- |
| D0 | Which document sets the scope? | "The design and requirements are in "AI camera platform requirements and design.pdf" rest of the files are helper" | S1 is the authority. S2-S17 give methods, formulas and constants. They add no requirements. |
| D1 (Q1) | Build scope | Detailed plan, architecture and requirements for all 13 build steps | The design covers all of version 1.0. See D9 for the stop point after step 2. |
| D2 (Q2) | Languages | Option B | Rust for the services. Python for the training worker. TypeScript for the web pages. |
| D3 (Q3) | Live test hardware | Option A | Linux x86 mini PC, 4 or more cores, no accelerator. One RTSP camera with two streams that sees a door and a fence line. Settles CF-035 for the first hub. The camera model is not known. |
| D4 (Q4) | Privacy masks | "Recording should be raw without any masking. Mask detection only and cover the area in the web pages." | Settles CF-001. Replaces the words "and recording" in S1-R286. S1-R115 and S1-R188 stay as written. Files on disk show the masked area. |
| D5 (Q5) | Full disk | "Continous recording. Deleting the day should also delete the event unless user saved it" | Recording never stops (S1-R57). D11 replaces the second sentence for automatic deletion. The deletion order in S1-R161 stays: first the oldest continuous recordings, then the oldest event clips. The platform never deletes saved events (D10). Settles CF-004. |
| D6 (Q6) | Secure address for alerts | Option A | The user brings a VPN name or a domain with a trusted certificate. The setup wizard helps. Until then, alerts go by email. |
| D7 (Q7) | License rule for recognition models | Option A | The platform supplies only weights with a license that permits free use and sharing. If there are none, the user supplies the file. Each feature is off until tests set its match limit. Settles CF-020, CF-051, CF-052 and CF-058 as a rule; the architecture names the models. |
| D8 (Q8) | Test video | Option A | The build starts with made-up tracks. The user adds recorded clips before the live test (S1-R307, S1-C77). Clips stay outside the repository. |
| D9 (Q9) | Stop point after step 2 | Option B | The build continues with steps 3 to 13 while the live test runs. Replaces S1-X51 and the gate in S1-R320. A failed live test can force changes to finished work. The live test and its limits (S1-C77 to S1-C81) stay. |
| D10 (Q10) | Saved events fill the only disk | First answer: option B (delete the oldest saved event). Changed by the user: "Never delete a saved event." | S1-X15 stays without exception: the platform never deletes a saved event. Recording also never stops (D5, S1-R57). A43 states how both hold. Settles CF-003. |
| D11 (Q11) | Life of events | First answer: option A (all parts go with the day). Changed by the user: "this is better: Event entries stay 90 days and clips 30 days" | The S1 values stay: event entries 90 days (S1-C71), event clips and snapshots 30 days (S1-C73, S1-X09). The end of the recording window does not delete them. Images in the training set stay until the user deletes them (S1-I67). |
| D12 (Q12) | Masks outside the web pages | Option B | Snapshots, alert clips and evidence exports are raw. Only the web pages cover the masked area. |

## Open inputs from the user

These do not block the design.

| Input | Necessary for |
| --- | --- |
| Camera model, and if the user owns the camera and the mini PC | Live test after step 2 |
| Recorded clips: 20 acted runs of each event, half at night | Live test after step 2 |

## Assumptions

"Start value" means that no document gives the number. The architect chose it, the user can change it, and the recorded scenes must confirm it.

### Build and platform
| ID | Assumption | Reason | CF |
| --- | --- | --- | --- |
| A1 | S1-C01 to S1-C15 are the test limits now. You confirm them on real hardware before version 1.0. First training device: an NVIDIA GPU. | S1-R08, S1-R324, S1-R81 | CF-035 |
| A2 | Step 2 includes two small test tools: FFmpeg copies the live stream to disk, and an MQTT message counts as the alert. Alert time is when that message leaves, after the event is on disk. Steps 3 and 6 replace both. | The live test needs a recording and an alert time, but step 2 has neither | CF-005 |
| A3 | One Compose file starts everything on Linux. On a Mac with the Apple adapter, it starts all but detection, enrichment and the worker, which a native installer starts. | S1-X23 is a platform limit | CF-008 |
| A4 | SQLite when cluster mode is off. PostgreSQL when it is on, or when the user selects it for a large system. The storage table shows the small setup. | S1-R131 and S1-X19 are the specific rules | CF-002 |
| A5 | YOLO26 nano is the first model; RF-DETR is the second family in step 4. YOLO27 is left out until its license is confirmed. | S1-X24 keeps a YOLO-type model available; S1-I56 | CF-038 (part) |
| A6 | "Yardwarden" is a working name. A person does the trademark check before the public release. | S1-R322 | CF-038 (part) |
| A7 | The architecture defines the HTTP API (OpenAPI), the MQTT topics and the message schemas. | S1 leaves them open | CF-034 |

### Video, storage and recording
| ID | Assumption | Reason | CF |
| --- | --- | --- | --- |
| A8 | Recording files are 10 seconds long (start value), cut at a key frame. A device failure can lose up to one file plus the copy time. | 4-second files give about 41 million files for 128 cameras and 15 days; 10 seconds gives about 17 million | CF-037 |
| A9 | The recorder saves the low-resolution stream only if the user keeps full quality for "only the newest days". Video from before that change has no low-resolution copy. | The S1 storage figures fit this: 0.65 TB is 4 Mbps alone, and 0.21 TB is 3 days at 4 Mbps plus 15 days at 0.5 Mbps | CF-011 |
| A10 | With double recording, both recorders are active for that camera. File names hold the device name, so files never clash. | S1-D05, S1-I19 | CF-007 |
| A11 | With recording "off", an event still saves its data and one snapshot, but no clip. The settings page says so. | S1-R240 records each event; "off" must still mean no video | CF-012 |
| A12 | Backup holds settings, users, zones, labels and models. | S1-I64 is the fullest list | CF-018 |

### Detection and tracking
| ID | Assumption | Reason | CF |
| --- | --- | --- | --- |
| A13 | Motion and detection for one camera always move together. Overflow is allowed, because it sends small compressed images and not raw frames. | The reason for S1-X06 is raw frame size | CF-014 |
| A14 | The event engine publishes the boxes of active tracks on MQTT, and the motion service reads them. | S1-R190 needs this path | CF-015 |
| A15 | Idle rate is the lower of 5 frames per second and the user's rate. | The user's rate is the maximum (S1-C53) | CF-017 |
| A16 | A box is left, top, right, bottom from 0 to 1 of the full low-resolution frame. Label names are lower-case COCO names. | One fixed format is necessary | CF-027 |
| A17 | Adapters only run the model. Shared core code for each model family does NMS and scaling. | Same results on each device (S1-C03) | CF-056 |
| A18 | Model input is 640 pixels at first. The camera's low-resolution stream can have any size; 640 x 360 is the tested case. | S13-C41 gives its figures at 640 | CF-028 |
| A19 | Each model has two score limits. Below the low limit (0.1, start value) results are removed. Above the high limit (0.6, S8-C05) a new track can start. Results between them can only continue a track. Size limits come from the box heights that a camera has seen. | Follows S1-R194 and S1-R246, and keeps the useful part of ByteTrack | CF-021, CF-039 |
| A20 | Track matching is tuned at 5 and at 15 frames per second. Cameras that turn are handled in step 11. | The ByteTrack warning is about large camera motion; most home cameras are fixed | CF-041 |
| A21 | Motion level is the percentage of unmasked pixels that changed. A change over most of the image at once is ignored as light. Limits are start values. | Simple, and fits the 0 to 100 scale | CF-029 |
| A22 | Best frame is the highest sharpness times area. Recognition runs again if a later frame scores 1.5 times more (start value). | S1-D07 names both measures | CF-022 |

### Rules and events
| ID | Assumption | Reason | CF |
| --- | --- | --- | --- |
| A23 | Zone types: door area, approach area (linked to a door), yard, window area, fence line, privacy mask. | Covers all the names that S1 uses | CF-006 |
| A24 | Feet are the bottom centre of the box. If the feet are hidden, the platform estimates them from the last full box height and marks them as estimated. | S1-R238 needs feet; the box gives only its edge | CF-026 |
| A25 | "Nearer to the door" is the distance from the feet to the door area, divided by the person's box height. It must fall over the 1.5 seconds. A stop or step back shorter than 0.5 seconds is ignored (start value). | Works without a camera calibration step, which S1 does not have | CF-025 |
| A26 | The inward side of a fence line is the side with the yard. An arrow shows it, and the user can turn it. | Easy to see and correct | CF-024 |
| A27 | The pose model runs in the detection service as input to the peeking rule. "Turned to the window" is within 45 degrees (start value). The 8-second timer starts when the person enters the window area, and applies only while the head is not visible. | The event engine has no images; S1-C64 and S1-C65 | CF-016, CF-023 |
| A28 | Head direction comes from the face points of the body pose model first. A separate head pose network is added only if tests fail. | S1 says "a pose model"; S10 used head crops of at least 320 pixels, larger than heads in a small stream | CF-053 |
| A29 | "Same person on another camera" uses an appearance match and a time limit. It never joins events until its limit is measured. The model follows Q7. | A wrong join could hide an alert | CF-020, CF-052 |
| A30 | A manual mode change holds until the next scheduled change. | Common and easy to explain | CF-036 |
| A31 | A learned routine works as S1 states. When the platform asks for permission, it also offers Away and Night. | In Home, approach is already "Record only", so permission alone changes nothing | CF-013 |
| A32 | Routine limits (start values): time within 30 minutes, duration up to 1.5 times the usual, and a path that stays near the earlier paths. | S1 gives none | CF-033 |

### Health, cluster, users and privacy
| ID | Assumption | Reason | CF |
| --- | --- | --- | --- |
| A33 | Event engine and recorder checks run every 5 seconds. Two failures in a row restart the service. | Finds a fault in less than 15 seconds | CF-031 |
| A34 | The camera check runs once a minute (start value) against day and night reference images. The user makes them in setup and renews them by a button. Limits come from normal images of that camera. | S1 uses saved references, not moving ones | CF-030 |
| A35 | The 80% load rule does not apply while every movable camera has an active event or is in its 5-minute wait. Overflow then takes the peak. | S1-X10 protects tracks; S1-R135 covers short peaks | CF-009 |
| A36 | The 10 and 30 second switch targets apply at the default 5-second setting. The page warns when a higher setting breaks them. | The user may still choose it (S1-C35) | CF-010 |
| A37 | The 1-second signal and the 5-second limit are a renewed lease in etcd. The timing of etcd's own votes stays separate. | S1 uses etcd and writes no voting code (S1-X19) | CF-054 |
| A38 | The witness is a full etcd member. It stores the etcd log, but no video, events or settings of the platform. | A Raft voter needs the log (S14-R58) | CF-055 |
| A39 | Roles: owner (everything), viewer (live view, playback, alerts, marking alerts, mode changes; no settings, export or deletion) and guest (the S1 table). "User" means any person who signed in. | S1 defines only the guest | CF-032 |
| A40 | Sound detection is a separate setting, off by default. It can work with audio recording off; the sound is then analysed in memory and not saved. | Follows the privacy default in S1-R287 | CF-019 |


## Settled by S1

| CF | Result |
| --- | --- |
| CF-040 | A lost person can return for 30 seconds, measured in time, not frames (S1-C66, S1-R210) |
| CF-042 | Saved day and night reference images (S1-R158, S1-R159) |
| CF-043 | A frame group waits 10 ms at most (S1-C54) |
| CF-044 | Drop old frames and use the newest (S1-R209) |
| CF-045 | A new camera goes to the device with the most free capacity (S1-R134) |
| CF-046 | 5-minute wait before the same camera moves again (S1-C27) |
| CF-047 | The user picks the model and the maximum rate (S1-R01, S1-C53) |
| CF-048 | Training is optional, on a separate worker, with user approval (S1-R03, S1-R253) |
| CF-049 | The user makes or corrects labels (S1-R18, S1-R80) |
| CF-050 | Face recognition uses the best frame (S1-R216) |
| CF-057 | False alerts are counted for each camera each day (S1-C05) |

### Added after round 1

| ID | Assumption | Reason | From |
| --- | --- | --- | --- |
| A41 | Rust adapters call each vendor runtime through its C or C++ library. | D2 selects Rust for the services, and detection is a service | Q2 |
| A42 | The rule test and the live event engine use the same Rust rule library. | S1-R50 needs the same rules in both | Q2 |
| A43 | The platform keeps space for 1 day of video from each camera on a recording disk (start value, about 43 GB for each camera at 4 Mbps). Saved events cannot use this space. The platform warns the user before saved events reach the limit. At the limit it refuses new saves until the user exports and removes saved events, or adds a disk. An event that is not saved keeps its normal life. | D5 and D10 hold together only if saved events have a limit | Q5, Q10 |
| A44 | If a user deletes a day by hand, the platform also deletes the events that started on that day, except saved events. | Keeps the D5 answer for the case that D11 does not cover | Q5, Q11 |
| A45 | The entry, clip and snapshots of a saved event have no end date. The 90 and 30 days apply only to events that are not saved. | S1-X15 and S1-X09 | Q11 |
| A46 | If the live test fails, the fix of the rules comes before new chains. Landed work stays and is changed if necessary. | D9 lets both run at the same time | Q9 |
