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
| D13 (Q1 of revision 2) | NVIDIA libraries for training | Option A | The project does not distribute them. A script on the user's training computer gets them from PyPI. The licence audit permits them by name, only in the optional `train` part. |
| D14 (Q2 of revision 2) | Cost of the CI checks | Option C: "I made the repo public" | GitHub runners are free for a public repository. No CI budget is necessary. The repository is public before the trademark check, so A6 now applies to the first release only. |
| D15 (Q3 of revision 2) | Source of actionlint | Option A | `ci/tools.sh` downloads actionlint 1.7.12 from its GitHub release page and checks its SHA-256. The checks run it. |
| D16 (Q4 of revision 2) | Connection of the training worker | Option A | The connection between the training worker and the hub is always encrypted, also before the user has a secure address. |
| D17 (2026-12-29) | Limit of changed lines for one step | "let's try the step limit of 600" | `STEP_MAX` becomes 600 changed lines, tests included. It was 400. This is a trial. The integrator changes `.devteam/config`. The plan divides the steps of `skeleton` that are too large for it (G-E16). |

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

## Revision 1: gaps found during the guardrails chain (2026-12-28)

The architect made these choices. No user decision was necessary. The user permits `cargo install` for missing Rust tools and Docker for others.

Note on G-A7: auto mode denied the command that downloaded actionlint. The user approved the source on 2026-12-28 (D15), so step Z27 may run.

**G-A1. MQTT client** (closes gap row Z04, TLS)
- Decision: replace `rumqttc` 0.25.1 with `rumqttc = { package = "rumqttc-v5-next", version = "=0.35.0", default-features = false, features = ["use-rustls-no-provider"] }`. Only `crates/kit/src/bus.rs` uses it.
- Reason:
  - `rumqttc` 0.25.1 is the newest upstream release. It pins `rustls-webpki` 0.102.8, and the five advisories are fixed only in 0.103.x. The upstream issue is open: https://github.com/bytebeamio/rumqtt/issues/1067
  - The fork has licence Apache-2.0 and resolves to `rustls-webpki` 0.103.17. `cargo deny check advisories` gives ok. https://crates.io/crates/rumqttc-v5-next and https://github.com/thehouseisonfire/rumqtt
- Risk: the fork has 44 stars and often makes releases. The version is therefore exact.
- Rejected:
  - `mqtt5` 0.56.0: passes the audit, but adds a second cryptography library (`ring`).
  - `paho-mqtt`: EPL-2.0 licence and a C library.
  - `use-native-tls` in `rumqttc`: does not use `rustls` (ST-42).
- Tested in a scratch crate against the pinned Mosquitto 2.0.23, through a TLS relay:

| Case | Result |
| --- | --- |
| Client certificate from the hub CA | Message arrived |
| No client certificate | Refused |
| Client certificate from another CA | Refused |
| Server certificate from another CA | Refused |
| Broker stopped and started | Message arrived |

- New requirement from the test: this client sends a queued PUBLISH before an earlier SUBSCRIBE. `Bus::subscribe` must return only after the SUBACK, and must subscribe again after a reconnect.

**G-A2. TLS on the broker** (closes the rest of the same row)
- Decision:
  - Both sides show a certificate. The hub CA signs one for each device when it joins (U08). This is the meaning of "a client with no hub certificate" in R-591.
  - Devices use `mqtts://`. Traffic inside one Compose network stays plain (D-36).
  - The K03 tests put a `tokio-rustls` relay in front of Mosquitto.
- Reason: `ci/tools.sh` builds Mosquitto with `WITH_TLS=no`, so the test broker has no TLS. The relay needs no OpenSSL.
- Plan effect: only U08 lists R-591 now. The client part goes to `kit-bus`. The TLS listener of the broker needs a step in a deploy chain.

**G-A3. Time library** (closes gap row Z16)
- Decision: replace `chrono` and `chrono-tz` with `jiff = { version = "1.1", default-features = false, features = ["alloc", "tzdb-bundle-always"] }`. ST-38 names `jiff`, and its three permitted files stay.
- Reason:
  - Both advisories recommend jiff. https://rustsec.org/advisories/RUSTSEC-2026-0543.html and https://rustsec.org/advisories/RUSTSEC-2026-0555.html
  - Version 1.1.1 has licence "Unlicense OR MIT"; the project uses MIT. https://crates.io/crates/jiff
  - Its advisory check is ok. No product code uses `chrono` yet.
- Tested: without `std`, `Timestamp::now()` does not exist, so the pure crates cannot read the clock (ST-21). Zone lookup, both daylight-saving changes and an unknown zone name work.
- API note: this feature set has no `Timestamp::to_zoned`. Use `TimeZone::to_datetime` and `to_ambiguous_timestamp`.
- Rejected:
  - `time`: needs another crate for named zones.
  - Accept the advisories: keeps two libraries with no maintainer.

**G-A4. SQL text** (closes gap row Z04, ST-17)
- Decision: in `crates/store/clippy.toml`, add `sqlx::AssertSqlSafe`, `sqlx::QueryBuilder::new` and `sqlx::QueryBuilder::push` to `disallowed-methods`. Also add `sqlx::AssertSqlSafe` to `disallowed-types`.
- Reason:
  - The proposal in the gap file is not sufficient. With Clippy 1.100.0, `disallowed-types` finds the import but misses the direct call `sqlx::AssertSqlSafe(s)`. `disallowed-methods` finds both.
  - `QueryBuilder::new` and `push` also accept any built string. The gap file does not name them.
- Effect: the store uses fixed SQL text, and optional filters are bound parameters.

**G-A5. Lint tables** (closes gap rows Z03 `[lints]` and Z04 copies)
- Decision: one archtest file, `tools/archtest/tests/lints.rs`, in a new step after Z13. It asserts:
  - Each workspace member has `[lints] workspace = true`, except `crates/framebus` and `crates/adapters/*`.
  - The copied tables there equal the workspace tables, except `unsafe_code`.
  - Each key of the root `clippy.toml` is in `crates/store/clippy.toml` with the same value.
- Reason: `cargo metadata` does not show `[lints]`, so the Z11 test cannot see it. A separate step stays below STEP_MAX.

**G-A6. Paths of the test programs** (closes gap row Z02)
- Decision:
  - `BUILD_ENV` gets the line `YW_TOOLS=$DEVTEAM_CACHE/tools`.
  - `ci/check.sh` evaluates `bash ci/tools.sh --env` before the Rust checks.
  - Tests find programs in `$YW_TOOLS/bin` and `$YW_TOOLS/lib`. If one is missing, the test fails and names `bash ci/tools.sh`. It never skips.
- Reason: `BUILD_ENV` expands only `$DEVTEAM_SLOT`, `$DEVTEAM_CACHE` and `$HOME`, so it cannot extend `PATH`. CI does not apply `BUILD_ENV`, so the line in `ci/check.sh` is also necessary.

**G-A7. actionlint and test programs in CI** (closes gap row Z15)
- Decision:
  - Add actionlint 1.7.12 to `ci/tools.lock` for the three platforms. `ci/check.sh files` runs it on `.github/workflows/*.yml`.
  - The Proofs of Z15, Z17 and Z18 become `bash ci/check.sh files`.
  - Each CI job that runs t0 or t1 runs `bash ci/tools.sh` first, with a cache keyed on the hash of `ci/tools.lock`.
- Reason: it uses the G-17 mechanism, and the user installs nothing. Licence MIT. https://github.com/rhysd/actionlint/releases/tag/v1.7.12
- Not tested: see BLOCKED ACTION.

**G-A8. Ignored build output** (closes gap row Z03 `.gitignore`)
- Decision: `.gitignore` gets `/target/`, `node_modules/`, `/web/dist/`, `.venv/` and `__pycache__/` in one step before Z09.
- Reason: Z09 and Z10 make the other folders, and neither step has `.gitignore` in its Files. The same fault would occur there.

**G-A9. Coverage component** (closes gap row Z17)
- Decision: the CI jobs that run coverage call `rustup component add llvm-tools`. `ci/coverage.sh` stops and prints that command when the component is absent. `rust-toolchain.toml` does not change.
- Reason: only coverage needs it. rustup offers it for 1.100.0, and it is not installed on this Mac.

**G-A10. File types in `deploy/mac/`** (closes gap row U07)
- Decision: U07 names its files and uses only `.plist` and `.sh` there. `ci/check.sh` does not change.
- Reason: `ci/check.sh` already checks both types, and launchd needs no other type.

**G-A11. SHA-1 for the ONVIF sign-in** (closes gap row Z06)
- Decision:
  - ST-42 gets one exception: `sha1` 0.11, for the ONVIF WS-UsernameToken password digest only. The code is one function in `services/stream/src/discover.rs`.
  - A new `guardrails` step declares `sha1` in `services/stream/Cargo.toml`. A new step V10 writes the sign-in before V07. V07 and V09 use it.
  - The ban list of Z16 permits `sha1` only below `yw-stream` and the crates that already bring it.
- Reason:
  - The protocol fixes the hash function. S1-R09, S1-R94 and S1-R257 need ONVIF cameras with a password. No other form is safer: `PasswordText` sends the password itself.
  - `sha1` 0.10.7 and 0.11.0 are already in `Cargo.lock` through `axum`, `tungstenite` and `sqlx-mysql`. A full ban is not possible.
- Checked: the digest of the example values in R-190, computed on this machine, is `tuOSpGlFlIXsozq4HFNeeGeFLEI=`.
- Risk: a person who records the traffic between the hub and the camera can try passwords against the digest. The camera protocol has this limit; the platform cannot remove it.
- Rejected: `md-5` or `sha2` in place of SHA-1 (cameras refuse them); no ONVIF sign-in (V07 and V09 then fail on cameras with a password).
- No decision of a person is necessary: the exception adds no new package to `Cargo.lock` and is limited to one function.

### Order of the new steps

- Z01 to Z06 stay as committed (update after G-A11). The next lines are the state at the start of Revision 1: Z01 to Z04 stay as committed, and Z05 continues. Its uncommitted work changes `Cargo.toml` and `Cargo.lock`, so new steps on those files start after its commit.
- All corrections are new step IDs in `guardrails`.

| New step | Must land before |
| --- | --- |
| G-A3 time library | Z07 (playback crate), Z16 |
| G-A8 ignored output | Z09 |
| G-A6, G-A7 test programs and actionlint | Z15; G-A6 also before A04 |
| G-A1 MQTT client | Z16, K03 |
| G-A4 SQL lints | S01 (first store code) |
| G-A11 `sha1` in the stream service | Z16, V10 |
| G-A5 lint table test | End of the chain, after Z13 |

- Documents to change:
  - `standards.md`: ST-17, ST-38, ST-42
  - `architecture.md`: D-36, a new decision for the MQTT client, `YW_BUS_URL`
  - `requirements.md`: R-130, R-591, R-190 (new)
  - `guardrails.md`: G-02, G-03, G-17, G-19
  - `plan.md`

## Revision 2: gaps found during the guardrails chain (2026-12-28)

The architect made these choices. D13 to D16 are the decisions of the user for this revision. G-B10 assumes D13.

**G-B1. First join call** (closes U08)
- The join code contains a one-time secret (10 bytes) and the first 16 bytes of the SHA-256 of the hub CA certificate. It has 42 base32 characters. The page shows the full command with a copy button.
- The agent accepts only a server whose chain has that CA. The hub sends its CA certificate in the chain and stores only a hash of the secret.
- A new listener on port 8444 serves only the join route, with a server certificate. It is open only while a code is valid (10 minutes). Port 8443 still refuses a client with no certificate (R-145, R-591).
- Plan: new step K20 in `kit-tls` for the pinned client. `api-devices` comes after `kit-tls`. H45, U08 and U15 change.
- Reason: tested with the locked `rustls`, `reqwest` and `axum`.

| Server | Result |
| --- | --- |
| Hub | 200 |
| Server of another CA | Refused |
| Certificate for another address | Refused |
| Other key, with the real CA certificate in its chain | Refused |

**G-B2. TLS for etcd and PostgreSQL** (closes U09)
- A second CA, the cluster CA, signs only the hub devices and the witness. Its files are in `YW_TLS_DIR/cluster/`. A camera or detection device then cannot open the database or take a lease.
- etcd: `--client-cert-auth` and `--peer-client-cert-auth`. PostgreSQL: `hostssl ... scram-sha-256 clientcert=verify-ca`, and `sslmode=verify-full` in `YW_DB_URL`. Patroni: TLS for its REST address, etcd and replication.
- `sign_device` must set both `serverAuth` and `clientAuth`.
- Add the setting `YW_ETCD_URLS`, because the architecture has none. The hub sends the database password in the join answer.
- Plan: K13, K19, U08, U09 and U10 change; one new requirement row.
- Tested in Docker with etcd 3.7.5 (one member) and PostgreSQL 16 through `sqlx`:
  - A cluster certificate is accepted.
  - No certificate, or a certificate of the hub CA, is refused by both. PostgreSQL also refuses a connection with no TLS.
  - With `serverAuth` only, each etcd JSON call fails with "bad certificate".
- Not tested: Patroni, and three etcd members.

**G-B3. Test for the `jiff` feature `std`** (closes Z21)
- New guardrails step: `tools/archtest/tests/deps.rs` reads the resolved features from `cargo metadata` and fails if `jiff` has `std`.
- Reason: that output includes features that another crate turns on. Today it shows only `alloc` and `tzdb-bundle-always`.

**G-B4. Web Push cryptography** (closes L04)
- Use `aws-lc-rs`, only in `services/alert/src/push.rs`. A guardrails step declares it in `services/alert/Cargo.toml`. ST-42 gets it. ST-41 gets an exception, because the library makes its own random numbers for signatures.
- Split L04: new step L15 encrypts the message; L04 signs and sends. Remove `crypto.rs#sign` from the Uses of L04.
- The text is at most 3,993 bytes, so the snapshot is a link. The contact in the token is the user's secure address, not an email address.
- Reason: it is already in `Cargo.lock` through `rustls`. Licence: ISC AND (Apache-2.0 OR ISC). It gives the exact result of the RFC 8291 example, and an ES256 signature verifies.
- Not tested: the real push services.
- Rejected: `p256` with `aes-gcm`, which adds a package for the same work.

**G-B5. API schemas** (closes H01)
- `utoipa` moves to the workspace dependencies, and `yw-types` uses it. Each type of `yw-types` that the API shows derives `ToSchema`. The rule goes into ST-33 and applies to C01 to C07.
- Reason: one definition for each type. Tested with ID, time, enum and optional fields. It adds no package to `Cargo.lock` and brings no I/O crate.

**G-B6. Built SQL text** (closes Z25)
- In `crates/store/clippy.toml`, ban the type `sqlx::QueryBuilder`. Also ban the methods `with_arguments`, `separated`, `push_values`, `Separated::push`, `Separated::push_unseparated`, `String::leak` and `Box::leak`.
- Reason: Clippy found each one in a test. The gap row misses `leak`, which turns a built string into text that `sqlx` accepts.
- Must land before S01.

**G-B7. sccache** (closes Z23)
- Add `RUSTC_WRAPPER=sccache` and `CARGO_INCREMENTAL=0` to `BUILD_ENV`. Do not set `SCCACHE_BASEDIRS`: it can mix paths of two worktrees.
- Measured on this Mac, workspace build in an empty target folder, other work running: 41 to 43 s without sccache, 9 to 23 s with a filled cache. The first fill was slower (51 s against 32 s). The crates are still almost empty.

**G-B8. Service worker and icons** (closes W19)
- New guardrails step:
  - A second entry in `web/vite.config.ts` that gives `/sw.js`.
  - The folder `web/src/sw/` with its own `tsconfig.json`, and a type check that covers both.
  - `ci/check.sh` permits `.png` and `.svg` in `web/public/`.
- W19 also gets the icons (192, 512 and 180 pixels, and an SVG), `web/index.html` and the registration call. A test compares the PNG sizes with the manifest. The path in W20 changes.
- The icon is a simple temporary shape until you supply a logo (S1-X44, A6).
- Reason: build, type check and lint pass in a copy. With one `tsconfig.json`, the type check fails. Chrome needs a 192 and a 512 pixel icon.

**G-B9. Outputs of the web tools, Node and browser** (closes Z17)
- All outputs stay in `web/dist/`: Stryker `dist/stryker-tmp` and `dist/stryker/`, Playwright `dist/e2e/`. Both were run with these folders. `.gitignore` needs no web line.
- `cargo-mutants` writes below `target/`. `.gitignore` gets `/worker/mutants/` for mutmut.
- CI uses Node 22.16.0, the version on this Mac. Only the CI job `stack` installs Chromium.
- No step writes the browser tests of G-26. New step W30 adds `web/playwright.config.ts` and `web/e2e/`. `web/tsconfig.json` must include both.

**G-B10. Licence audit of the worker** (closes Z16; assumes Q1 A)
- The audit covers all of `worker/uv.lock`, including `train`. It reads the licence from the metadata file of each wheel, so it installs nothing. `pip-audit` reads the exported lock file.
- Named exceptions: the 15 packages with an NVIDIA proprietary licence and `cuda-toolkit`, which states none. The audit fails for a new name.
- `faster-coco-eval` and `torch-hungarian` have no licence field. Both repositories have Apache-2.0.
- New step U16: a script that installs the worker on Linux. The plan has only the Mac install.

**G-B11. Check of the exported model, and `yw-worker`** (closes T07)
- The normal checks use a fake trainer and a small ONNX file. A T3 test builds YOLO26 nano and RF-DETR nano with random values and a fixed seed, exports them and compares the outputs. No weights are downloaded or stored.
- T01 adds `yw-worker = "yw_worker.main:main"` and gets `worker/pyproject.toml` in its Files. `uv.lock` does not change.
- Measured with the locked versions: largest difference 1.5e-5 for YOLO26 and 9.1e-6 for RF-DETR. The limit of 1e-3 holds.
- The YOLO26 export gave the layout `yolo26_dense`, not `yolo26_e2e`. The manifest in T07 must say so.

**G-B12. ST-61** (closes Z12, SHA-1)
- Keep the exemption. ST-61 will name `discover.rs` and its test `services/stream/tests/onvif_sign_in.rs`.
- Reason: the fake camera in the test computes the digest for a new nonce each time.

**G-B13. ST-50 and `hyper`** (closes Z12, clients)
- The permitted list stays. The TLS listener and the pinned client need no direct `hyper` (shown in G-B1).
- Live video goes through `kit::http`: WebRTC as a POST, and the fallback from the go2rtc route `/api/stream.mp4`. The route exists in 1.11.0; I did not test playback from it.
- Add `tungstenite` and `tokio_tungstenite` to the client names in `edges.rs`, because the scan misses WebSocket clients.

**G-B14. Notices file in later steps** (closes Z13, Files)
- Of the steps not started, only Z27 adds an entry (actionlint). It gets `THIRD-PARTY-NOTICES.md` in its Files.
- The new steps for `aws-lc-rs`, `utoipa` and `yw-worker` add no package, so the test stays green.

**G-B15. Licences of the programs** (closes Z13, licences)

| Program | Notice | Source |
| --- | --- | --- |
| go2rtc, ONNX Runtime | MIT, correct | GitHub licence files |
| Mosquitto | EPL-2.0 OR BSD-3-Clause, correct | `LICENSE.txt` |
| FFmpeg, ffprobe | GPL-3.0-or-later, correct for FFmpeg | `ffmpeg -L`; ffprobe comes from the same release |
| cuda-toolkit | States no licence and contains no program | Its wheel; keep the entry with this note |

**G-B16. Pillow advisory** (not in the gap file; it blocks Z16)
- `pip-audit` reports GHSA-rr9w-vmjp-9cg9 (moderate) for Pillow 13.0.0. No fixed release exists. A crafted image can stop the process, only through the module `ImageMath`.
- Permit this one advisory by ID, and ban `PIL.ImageMath` with a ruff rule. No other installed worker package uses it. Remove the exception when a fixed release exists.
- With this exception, the worker audit passes. `cargo deny check advisories` passes. `npm audit` has 9 moderate findings, below the limit "high".

**G-B17. Log marker test of each service** (closes Z14, ST-30)
- Each of the eleven services and the device agent gets `tests/log_marker.rs`. The test starts the service with the marker `yw-canary-7f3a` as each password and token that the service uses, and causes one refused connection. The marker must not be in the log text, and the log text must not be empty.
- The function `log::capture` of the service kit gives the log text. K05 writes it. Changed by G-P2: K34 writes it.
- No new steps. The test goes into a step that already works with a password or a token:

| Service | Step | Service | Step |
| --- | --- | --- | --- |
| Stream | V02 | API | H08 |
| Recorder | P04 | Coordinator | O02 |
| Motion | M04 | Alert | L03 |
| Detection | D14 | Playback | B03 |
| Event engine | E04 | Model | Q10 |
| Enrichment | N03 | Device agent | U08 |

- Reason: one file for each service needs no crate that depends on all services, and chains that run together share no file.

**G-B18. Page tests of the Event and Privacy pages** (closes Z14, ST-54)
- W14 gets `web/src/text/event.ts`. The list pairs it with `Event.test.tsx`.
- W16 gets `web/src/pages/Privacy.test.tsx`. The list pairs `web/src/text/law.ts` with it.
- Reason: the page stubs of W02 have code before their tests exist, so the source in the list must be a file that comes with the test.

**G-B19. Sources in the required test list** (not in the gap file; it blocks H01 and Q01)
- D-42 makes the first step of a service write an empty function in each module. The committed list then asks for the tests of all route groups in H01, and for the upload test in Q01. Shown with stub modules in a copy of the chain: the test fails.
- One new guardrails step after Z14 corrects the list, together with G-B17 and G-B18:
  - ST-33, and ST-43 for the API: the source is `docs/api/<group>.json`, which comes with the test. Tested in the same copy: an absent file asks for nothing, and a file with no test fails.
  - ST-32 and ST-34: the source is `docs/api/audit.json`, from the step after H05.
  - ST-43 for the model service: the source is `services/models/tests/deploy.rs`, from the step after Q03.

**G-B20. Connection of the training worker** (gives D16 its form)
- The pairing code has the form of the join code (G-B1). The worker reads the hub CA certificate, compares its SHA-256 with the code, and only then sends the secret.
- A listener on port 8445 serves only the worker routes, with a server certificate and the worker token. The public listener answers 404 for these routes.
- Plan: new steps T09 (worker) and H48 (API). `api-models` comes after `api-devices`, which makes the hub certificate.
- Reason: a worker certificate would need a key library, which `worker/uv.lock` does not have. The token identifies the worker, and the code identifies the hub.
- Not tested.

### Order of the changes

| Assumptions | Must land before |
| --- | --- |
| G-B4 (declaration), G-B5, G-B6, G-B8 (configuration), G-B12, G-B13, G-B17 to G-B19 (list) | End of `guardrails` |
| G-B7 | Chains build in parallel |
| G-B10, G-B16 | Part of Z16 |
| G-B9 (outputs, CI) | Part of Z15 and Z17 |

## Revision 3: gaps found during the guardrails chain (2026-12-28)

The architect made these choices. The user decided G-C10 on 2026-12-28.

**G-C1. Other routes of built SQL text** (closes Z31)
- In `crates/store/clippy.toml`, ban these:
  - Methods: `Vec::leak`, `OsString::leak`, `PathBuf::leak`.
  - Types: `std::sync::LazyLock`, `std::sync::OnceLock`, `tokio::sync::OnceCell`.
- Reason: each one gives a built string a `'static` life, which `sqlx::query` accepts. The gap does not name `OsString`, `PathBuf` and `OnceCell`.
- Tested: the present bans find none of the six routes. With the new lines, Clippy refuses all six. No crate or service uses these types today.
- Limit: Clippy does not find text that another crate leaks and gives to the store.
- Plan: new step Z39, before S01. ST-17 changes.

**G-C2. Build of the service worker** (closes Z37, import)
- The service worker gets its own build: `web/vite.sw.config.ts`, one entry, format `iife`, output `/sw.js`. `npm run build` runs both builds. This replaces the form in D-53; the address stays.
- Reason: a single `iife` file has no import, so `sw.ts` may share modules with the pages. No extra check is necessary.
- Tested with a module that both sides use:

| Build | `sw.js` |
| --- | --- |
| Now, second entry | Starts with `import{t as e}from"./assets/probe-….js"` |
| Own build | No import; parses as a classic script |

- `npm run check` passes with the own build. `web/tsconfig.json` must include the new file, or eslint fails.
- Rejected:
  - Registration with `type: "module"`: depends on browser support.
  - A test that only finds the import: the pages and the worker could then share no code.
- Plan: new step Z41, before W19. The Uses of W19 and D-53 change.

**G-C3. Network access of the service worker** (closes Z37, `fetch`)
- The service worker does not call `fetch`. ST-53 stays, and W19 does not need `web/eslint.config.js`.
- Reason:
  - It shows a push message and opens the event. The snapshot is a link (D-52).
  - S1 asks for no offline pages. S1-R52 is about detection, rules and recording.
  - The current Chrome install criteria do not name a service worker or a `fetch` handler: https://web.dev/articles/install-criteria. An older Chrome post says the install prompt needs a handler. The T2 test in R-525 must confirm the install.
- Tested: the lint permits `addEventListener("fetch", …)` and refuses a `fetch(…)` call. A handler can come later with no lint change.
- If the push service replaces a subscription, the page sends the new one at its next load. Until then, email is the second path (R-413).
- Plan: no new step. ST-53 gets one sentence. R-526 gets the new subscription case (W20).

**G-C4. Lint settings files** (closes Z26)
- `lints.rs` also asserts two things:
  - The only files with the name `clippy.toml` or `.clippy.toml` are the root file and `crates/store/clippy.toml`.
  - `crates/store/clippy.toml` has each path that ST-17 names, in the correct list.
- Tested: an empty `crates/rules/clippy.toml` or `.clippy.toml` turns off the ST-24 lint there. The present test passes with that file, and also with all ST-17 bans removed.
- Plan: new step Z40, after Z39. ST-58 changes.

**G-C5. Licence check of the npm packages** (closes Z16, ST-44)
- ST-44 names the mechanism that exists: `ci/audit.sh` reads the JSON report of `license-checker-rseidelsohn` and checks each term.
- An OR expression also needs each term on the list. This is stricter than the licence requires; a person can add a term.
- Reason: the source of `--onlyAllow` looks for a permitted name inside the text, so one permitted term is sufficient.
- Plan: no step. ST-44 changes.

**G-C6. Refused cryptography crates** (closes Z16, ST-42)
- ST-42 points to `deny.toml` as the list. G-19 names its contents:
  - Refused: `aes`, `aes-gcm`, `bcrypt`, `boring`, `boring-sys`, `k256`, `libsodium-sys`, `libsodium-sys-stable`, `mbedtls`, `md5`, `native-tls`, `openssl`, `openssl-sys`, `orion`, `ring`, `rsa`, `rust-crypto`, `sha-1`, `sha1_smol`, `sodiumoxide`.
  - Permitted only below named crates: `sha1`, `md-5`, `blake2`, `p256`.
- Limit: the audit refuses listed names only. Tested: `hmac` as a direct dependency of `yw-kit` passes. G-19 states this limit.
- Plan: no step. ST-42 and G-19 change.

**G-C7. T2 in a private build** (closes Z19, R-654)
- The T2 jobs move to `.github/workflows/t2.yml` with `workflow_call`. `ci.yml` and `release.yml` both call it. `release.yml` keeps the name check, the workflow check and T1.
- The job `stack` of `t2.yml` makes the images and tests them, so D-56 now applies to that file. `ci/release-check.sh` must permit this one local call and scan `t2.yml` with the same rules. `t2.yml` keeps no artifact.
- Mutation testing compares with `origin/dev`. A tag on `dev` has no changed file, so `ci/mutants.sh` says so and passes. Each chain had this test before it landed.
- Reason: one definition of T2. A callable `ci.yml` would also bring its schedule, branch conditions and T3 artifacts into the release.
- Tested: actionlint 1.7.12 passes a prototype. The present `release-check.sh` refuses the call. GitHub takes the called file from the same commit: https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows
- Not tested: a run on GitHub.
- Plan: new step Z44 between Z15 and Z17. Z17 changes.

**G-C8. Device records** (closes Z19, R-636)
- Format of `docs/devices.json`:
```
{"experimental": ["hailo"],
 "records": [{"adapter": "nvidia", "device": "<name>", "version": "1.0.0", "date": "YYYY-MM-DD",
              "result": "pass", "map_difference": 0.7, "tester": "<name>"}]}
```
- `adapter` is a folder name in `crates/adapters/`. `result` is `pass` or `fail`. `map_difference` is at most 2.0 for a pass (R-114).
- An adapter is experimental if it is in `experimental` or has no `pass` record (R-113).
- The gate of a `v*` tag fails if one of these is true:
  - The file is absent or does not parse.
  - An adapter is not in `experimental` and has no `pass` record with the major and minor version of the release.
- Reason: S1-R319 asks for all tests on all devices before version 1.0, so an old record is not sufficient. The present R-636 can never fail, because R-113 marks an adapter with no record automatically.
- A07 creates the file with all nine adapters in `experimental`.
- Plan: new step Z43. X14 keeps its Files and tests the format. A07, R-113 and R-636 change; the format goes into the Files table of `architecture.md`.

**G-C9. Self-test of the release check** (closes Z19, T0)
- `ci/check.sh files` runs `bash ci/release-check.sh --self-test`, so T0 and T1 both run it.
- Measured: 0.2 s. It needs no network.
- Plan: new step Z42. G-32 changes.

**G-C10. Name check record** (closes Z19, R-655)
- The user agreed: `docs/release/name-check.md` is in `.devteam/protected` and in `LAND_HOLD`.
- Effect: the hook refuses an edit by a subagent with the edit tools, and a chain that changes the file waits for `/devteam:land`.
- Limit: this does not prove who signed the record. Agents commit with the Git name of the user, and a shell command can still write the file.
- Plan: no step. G-33 states the protection and its limit.

**G-C11. Limit of the workflow check** (closes review 3 of `guardrails`, Z19)
- `ci/release-check.sh --workflow` is a text search. It finds the known commands and actions that send or keep an image, also on continued lines. It cannot find each possible spelling.
- It must find these: `push`, `copy`, `login`, `save` and `export` of docker, podman, buildah and nerdctl, with their subcommands; the buildx output and cache options; any use of `skopeo`, `crane`, `oras` or `regctl`; the upload, login, build and release actions; `gh release`; secrets, the job token and write permissions.
- It does not have to find these: a command built from variables, settings inside compose or bake files, a program that this list does not name, and a script that a step calls, other than `deploy/images.sh`.
- The main protection is a different one: the jobs have `contents: read` only and no secret, and only the listed actions are permitted. The check must refuse a workflow that changes this. A review looks at each change of `release.yml`, `t2.yml` and `deploy/images.sh`.
- The user agreed to state this limit on 2026-12-28.
- Plan: correction of Z19. G-32 and R-654 change.

**G-C12. Load of pickle files in the worker** (closes review 3 of `guardrails`, Z10)
- The pinned `ruff` has no rule `S614`. The `banned-api` list of ruff (`TID251`) refuses `torch.load` instead. `S301` stays for `pickle`.
- Plan: correction of Z10. ST-43 and G-04 change.

**G-C13. Extra `train` in `deploy/`** (closes review 3 of `guardrails`, Z16)
- The audit refuses the extra `train` in image files and in `deploy/images.sh`, in the shell form and in the exec form. An image file is a file in `deploy/` with `Dockerfile` or `Containerfile` in its name, or a compose or bake file.
- `deploy/worker/install.sh` may install it (R-599): the script runs on the computer of the user and makes no image.
- Plan: correction of Z16. R-657 states the image files.

### Plan rows

| ID | Step | Reqs | Files | Proof |
| --- | --- | --- | --- | --- |
| Z39 | Refuse the other routes of built SQL text | - | `crates/store/clippy.toml` | `cargo clippy -p yw-store --all-targets --locked -- -D warnings` |
| Z40 | Check the lint settings files | - | `tools/archtest/tests/lints.rs` | `cargo test -p yw-archtest --test lints --locked` |
| Z41 | Build the service worker alone | - | `web/vite.sw.config.ts`, `web/vite.config.ts`, `web/package.json`, `web/tsconfig.json` | `npm --prefix web run check && test -s web/dist/sw.js` |
| Z42 | Run the release self-test in the file check | R-654, R-655 | `ci/check.sh` | `bash ci/check.sh files` |
| Z43 | Refuse a release without device records | R-636 | `ci/release-check.sh`, `docs/release/README.md` | `bash ci/release-check.sh --self-test` |
| Z44 | Move the T2 jobs to a called workflow | R-654 | `.github/workflows/t2.yml`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `ci/release-check.sh` | `bash ci/check.sh files && bash ci/release-check.sh --self-test` |
| Z17 (changed) | Add the remaining T2 jobs | R-151, R-654 | `ci/coverage.sh`, `ci/mutants.sh`, `web/stryker.config.json`, `.gitignore`, `.github/workflows/t2.yml`, `docs/release/README.md` | `bash ci/check.sh files` |

- Row order: Z39, Z40, Z41, Z42, Z43, Z15, Z44, Z17, Z18.
- If Z15 starts first, only this order is fixed: Z39 before Z40, and Z15, Z44, Z17, Z18.
- Z17 removes the section "Not in the workflow yet" from `docs/release/README.md`.
- W19: Uses `web/vite.sw.config.ts` in place of `web/vite.config.ts`.

### Documents to change

| File | Items |
| --- | --- |
| `standards.md` | ST-17, ST-42, ST-44, ST-53, ST-58 |
| `architecture.md` | D-53, a new decision for the called T2 workflow, D-56, Files table |
| `requirements.md` | R-113, R-526, R-636, R-654 |
| `guardrails.md` | G-02, G-03, G-05, G-19, G-32, G-33 |
| `plan.md` | Rows above, A07, W19, W20, X14, the note on step order, "Work of a person", waves |

## Revision 4: gaps found at the end of the guardrails chain (2026-12-29)

The architect made these choices. No user decision was necessary. The rows of the chain `guardrails` do not change.

**G-D1. Old push subscriptions** (closes W20)
- Decision:
  - The alert service deletes a subscription when the push service answers 404 or 410. Any other error keeps it.
  - The push path fails for an alert when a user who had a subscription at the start of the send got no 2xx answer on any of them. One failed alert gives one email, not one for each subscription.
  - The page keeps the last address that it sent. When the browser has a new one, the page sends the old one too, as `replaces`. The hub saves the new row and deletes the old row in one call, only if the old row belongs to the same user.
  - The address is unique. A second save of the same address changes the row, and the row then belongs to the user who sent it.
- Reason:
  - RFC 8030 section 7.3 requires 404 for an expired subscription: https://www.rfc-editor.org/rfc/rfc8030.txt. Other services give 410: https://pushpad.xyz/blog/web-push-error-410-the-push-subscription-has-expired-or-the-user-has-unsubscribed
  - The status code is not sufficient. A developer reports that Apple answers 201 for a replaced subscription: https://developer.apple.com/forums/thread/719990. The hub would then count a lost alert as delivered. `replaces` closes this case.
- Limit: a user whose only subscription was deleted gets no push until the page loads again. The failed alert goes out by email. Later alerts give an email only if the push path fails for another user or no subscription is left.
- Second fault found: `0005_alerts.sql` has the table `subscriptions`, but no step writes its functions.
- Not tested: the real push services.
- Plan: new step S21. H21, L04 and W20 change.

**G-D2. Format of `docs/devices.json`** (closes Z43)
- Decision: `architecture.md` states all rules that `ci/release-check.sh` applies:
  - The file has the two lists `experimental` and `records`, and no other key.
  - A record has exactly the seven keys of the example.
  - `device` and `tester` are texts with more than spaces.
  - `version` is three numbers. `date` is a calendar day, `YYYY-MM-DD`.
  - `map_difference` is a finite number, 0 or more, also for a `fail`. For a `pass` it is at most 2.0.
- Reason: A07 writes the file and X14 tests it, so both need the rules of the gate.
- Plan: no new step. R-636 gets the refused cases. A07 and X14 keep their Files.

**G-D3. PostgreSQL address of the store tests** (closes Z17, `YW_DB_URL`)
- Decision:
  - Tests of `yw-store` read `YW_DB_URL`. When it is not set, each test uses a new SQLite file in a temporary folder. Tests of other crates always use SQLite.
  - S01 writes `crates/store/tests/common/mod.rs`. It gives each test an address with its own schema, `yw_test_<process ID>_<counter>`, through `options[search_path]=<schema>` in the address. It drops only a schema with this name.
  - A migration or a query names no schema.
  - The store accepts an address with no TLS. The cluster files require `sslmode=verify-full` (R-598), not the store.
- Reason: ST-17 refuses `format!` and built SQL in tests too. The helper gives the name as a bound parameter to `set_config`, and a fixed `DO` block reads it.
- Tested with the locked `sqlx` and the pinned PostgreSQL 17, with three tests on one server:
  - They passed three times in parallel and one time in sequence. Each saw only its own rows.
  - Clippy found no use of a refused item of ST-17.
  - The test used fixed schema names. The form with the process ID is not tested.
- Notes for S01:
  - PostgreSQL refuses a schema name that starts with `pg_`.
  - The enabled features of `sqlx` do not have `sqlx::migrate!`. `Migrator::with_migrations` with `include_str!` works.
- Plan: S01 gets the file. S02 to S21 get it in their Uses.

**G-D4. Server of the browser test** (closes Z17, W30)
- Decision: `webServer` in `web/playwright.config.ts` runs `npm run build` and then `vite preview` on `127.0.0.1:4173` with `--strictPort` and `reuseExistingServer: false`. The output goes to `dist/e2e`. The tests answer the API calls themselves (fake API, R-525).
- Reason: only the built pages have `/sw.js` (D-53), and `t2.yml` starts no server.
- Tested: Playwright started the server and read `/` and `/sw.js`. Lint and type check passed with both paths in `web/tsconfig.json`.
- Not tested: Chromium, which is not installed here.
- Plan: W30 changes in its text only.

**G-D5. Files that worker tests read** (closes Z17, `also_copy`)
- Decision: a worker test reads only files in `worker/` and the root `Cargo.toml`. Test data goes into `worker/tests/data/`. Do not use `also_copy`.
- Reason, tested with mutmut 3.10.0:

| Test data | Result |
| --- | --- |
| Repository file, no setting | The test fails: file not found |
| `also_copy = ["../docs/api"]` | The test passes, but mutmut leaves a copy in `worker/docs/`, which git does not ignore |
| File in `worker/tests/data/` | The test passes with no setting |

- No worker step in the plan names another repository file as test data.
- Plan: no step. New rule ST-63.

**G-D6. Coverage limit** (closes Z17, G-23)
- Decision: 90% applies to `crates/types`, `crates/rules` and `crates/families`. Pure files in services, `web/src/logic/` and the worker count in the 75%.
- Reason: this is what `ci/coverage.sh` does. G-24 also tests each changed pure file.
- Plan: no step. G-23 changes.

**G-D7. `ci/scheduled.sh` and T08** (closes Z18, T08)
- Result: T08 does not need the file, and the plan is already correct. The Files of T08 are only `worker/tests/t3_export.py`; `ci/scheduled.sh` is in its Uses.
- The script installs the extra `train` and runs each `worker/tests/**/t3_*.py`.
- Plan: no change.

**G-D8. Decorated Python functions** (closes Z17, mutmut)
- Decision: keep mutmut and state the limit in G-24. It does not mutate a function with a decorator, except a function whose only decorator is `@staticmethod` or `@classmethod`. A function with another decorator, for example `@property` or `@cache`, only calls a function with no decorator when it has a condition or a calculation.
- Reason: the gap is wrong about `@staticmethod`. Tested with 3.10.0: `@staticmethod` and `@classmethod` got mutants; `@property` and `@cache` got none. The tool leaves the others out on purpose.
- Plan: no step. G-24 changes. New rule ST-64, with review enforcement.

**G-D9. Web change with no related test** (closes Z17, Stryker)
- Decision: `web/stryker.config.json` gets `"vitest": { "related": false }`.
- Tested with Stryker 9.6.1:

| Setting | File with types only | Code with no test |
| --- | --- | --- |
| Now | Fails: "No tests were executed" | Fails with the same message |
| `--allowEmpty` | Passes | Passes, which is wrong |
| `related: false` | Passes: no mutant | Fails: 0% |

- Cost: the first run executes all web tests. Each mutant still runs only the tests that reach it.
- Plan: new step Z46, before `web-base`.

**G-D10. Tests in another crate** (closes Z17, cargo-mutants)
- Decision: a step that changes Rust code in a crate has its tests in the same crate. A test in another crate, for example `tests/pipeline`, comes in addition and does not count for G-24.
- Reason: `cargo-mutants` runs only the tests of the changed package. All tests for each mutant would take much longer.
- Checked: in the plan, each step after `guardrails` that names Rust source also names a test folder or test file of the same crate.
- Plan: no step. G-24 changes. New rule ST-65, with review enforcement.

**G-D11. Ignored test that no tier runs** (closes Z18, `#[ignore]`)
- Decision: a new archtest, `tools/archtest/tests/tiers.rs`, refuses these:
  - An ignored test whose function name does not start with `t3_`.
  - A `t3_` test with no `#[ignore]`, which would run at T0.
- The function needs the prefix; the prefix of the file is not sufficient. The profile `t3` selects by test name.
- Tested: a prototype of 74 lines passes on the present tree and Clippy. It finds `#[ignore]`, `#[ignore = "…"]`, `cfg_attr(…, ignore)` and async tests. With an added ignored test `slow`, it fails and gives the file and line.
- Plan: new step Z47. ST-51 and G-13 change. The note on `t3_` in `plan.md` says "functions".

**G-D12. Size of a corrected step** (closes the point on Z17 and Z19)
- Text for G-14: "`step.sh verify` applies `STEP_MAX` (400 changed lines) when a step is built. Review corrections go into the commit of their step, and no check measures it again. Z19 (489) and Z17 (449) became larger in this way. `STEP_MAX` stays 400, and no step is planned above it."
- Checked: these are the only two commits of the chain above 400, with lock files left out.
- Plan: no step.

### Plan rows

New chain: `check-gaps` | The mutation test and the test tiers have no gap | After `skeleton`. `web-base` comes after `api-auth, check-gaps`.

| ID | Chain | Step | Reqs | Files | Uses | Proof |
| --- | --- | --- | --- | --- | --- | --- |
| Z46 | check-gaps | Run all web tests in the mutation test | - | `web/stryker.config.json` | `web/package.json`, `web/src/api/gen/events.ts`, `web/src/pages/Events.test.tsx` | `cd web && npm exec --no -- stryker run --mutate src/api/gen/events.ts` |
| Z47 | check-gaps | Refuse an ignored test that no tier runs | - | `tools/archtest/tests/tiers.rs` | `tools/archtest/src/scan.rs`, `.config/nextest.toml` | `cargo test -p yw-archtest --test tiers --locked` |
| S21 | store-alerts, after S14 | Save push subscriptions | R-163 | `crates/store/src/alerts.rs`, `crates/store/tests/subscriptions.rs` | `crates/store/src/db.rs#Db`, `crates/store/tests/common/mod.rs` | `cargo test -p yw-store --test subscriptions --locked` |

- `check-gaps` comes after `skeleton`, because the Proof of Z46 needs a web test and the file with types of W01. With files of that form, the Proof fails now and passes with the change.
- The chain is not `guardrails`, so a tester and an implementer build it. Neither file is a protected or CI file. In Z47 the test is the full mechanism, so the tester gives this as the reason why its Proof does not fail first.
- `chains.sh --check --strict` passes with this chain, Z46, Z47 and the new After entry: 141 chains, 391 steps, critical path 108 as before. S21 and the changed rows are not in that run.

| Changed step | Change |
| --- | --- |
| S01 | Files: add `crates/store/tests/common/mod.rs` |
| S02 to S20 | Uses: add `crates/store/tests/common/mod.rs` |
| H21 | Reqs: add R-360. Uses: add the subscription functions of S21 |
| L04 | Reqs: add R-429, R-413. Uses: add the subscription functions of S21 |
| W20 | R-526 also covers `replaces`. Files do not change |
| W30 | Text of G-D4. Files do not change |
| A07, X14 | Format of G-D2. Files do not change |

### New and changed requirements

| ID | Requirement | Acceptance check |
| --- | --- | --- |
| R-163 (new) | The store must keep one row for each push address. | The same address two times gives one row, with the last user; a replace saves the new row and deletes the old one, or does neither; an old address of another user stays |
| R-360 (new) | The hub must replace the old subscription of a browser. | A POST with `replaces` leaves one row; an unknown `replaces` still saves the new row; an address of another user is not deleted |
| R-429 (new) | The alert service must delete a subscription that the push service no longer knows. | 404 and 410 delete the row, and the next alert sends nothing to it; 400, 403, 429, 500 and no answer keep it |
| R-413 | Meaning of a push failure (G-D1) | One user with a 410 and a 201: no email. One user with only a 410: one email. Two users, one with only errors: one email |
| R-526 | The page sends the old address as `replaces` | After a new subscription, the call has both addresses; with no change it has no `replaces` |
| R-636 | Refused cases of G-D2 | Another key, an empty `tester` or `device`, a `map_difference` of -3 or `true`, and a day that does not exist are refused |

### Documents to change

| File | Items |
| --- | --- |
| `standards.md` | ST-16 and ST-17 (test helper), ST-51; new ST-63, ST-64, ST-65 |
| `architecture.md` | Device record table, `YW_DB_URL`, `/alerts/subscriptions` with `replaces`, Testing rows S, W and T |
| `requirements.md` | R-413, R-526, R-636; new R-163, R-360, R-429; Edge cases |
| `guardrails.md` | G-13, G-14, G-22, G-23, G-24, G-26 |
| `plan.md` | Rows above, note on `t3_`, waves |

ST-63 can have an archtest or review enforcement. I propose review: a diff in `worker/tests/` that builds a path above `worker/`.

## Revision 5: gaps found in the first steps of the skeleton chain (2026-12-29)

The architect made these choices. The rows of `guardrails`, C08 and C09 do not change. "Tested" means a scratch copy, now deleted.

**G-E1. Text of a label** (closes C01: names with a space)
- Decision:
  - A label has 1 to 64 characters: lower-case ASCII letters, digits, `-`, `_`, and single spaces between words. The COCO name stays as it is: `traffic light`, `cell phone`.
  - These give `invalid_label`: a capital letter, a space at the start or end, two spaces together, a tab or other control character, a non-ASCII character.
  - No code changes a name silently.
- Reason: A16 selects the COCO names. A second form such as `traffic_light` needs a conversion in the manifest, the worker and the label export.
- Tested: all 80 COCO names, `package` and `license_plate` parse. The bad forms above are refused.
- Plan: C10. The edge row of R-002 changes.

**G-E2. Unknown label name** (closes C01: `zzz`)
- Decision:
  - `Label` checks the text form only, so `zzz` parses. The type has no list of names.
  - The list `labels` of the model manifest is the only list of names. F05 checks that each entry is a `Label` and occurs one time, else `invalid_manifest` with the entry.
  - A decoder takes the name from the manifest by class number. A row with a class number outside the list is removed and counted.
  - A reader of a bus message does not check the name against a manifest.
- Reason: only the detection and model services have the manifest. A fixed COCO list would refuse `package` and the names of a user's model.
- Also found: S16 uses `label.rs#Label` for a training label, and C10 defines `Label` for the object name. C06 names the training type `ImageLabel`.
- Plan: C10, F02, F05. S16: Uses `label.rs#ImageLabel`.

**G-E3. Boxes, points and the 6-decimal rule** (closes C01 small box; C09 `NormPoint`, `NormBox`; C10 rule)
- Decision:
  - `NormPoint::new(x, y)`, JSON `{"x":..,"y":..}`, each value 0 to 1, else `out_of_range`. Fields are private and read through methods. The same applies to `NormBox`.
  - `six_decimals` stays in `geometry.rs` and becomes `pub(crate)`. `Score` and `Percent` use it.
  - A box whose edges are equal after rounding to 6 decimals gives `invalid_box`. Two neighbour points of a zone are equal when they are equal after this rounding.
  - A decoder removes and counts a box that is too small after the cut at the image edge.
- Tested: 343,794 small boxes each read their own JSON and print it the same; 56,206 were refused. The tests of C09 still pass.
- Plan: C10 gets `crates/types/src/geometry.rs` in its Files. C11 and R10 use `NormPoint` as stated.

**G-E4. Codes for bad JSON** (closes C01 `invalid_json`; C08 bad ID text)
- Decision: C14 writes one function that gives the code for a `serde_json` error.

| Input | Code | Status |
| --- | --- | --- |
| Not JSON, cut or empty text, `1e999` | `invalid_json` | 400 |
| Wrong type, field two times | `invalid_type` | 400 |
| Field absent or `null` | `missing_field` | 400 |
| Bad ID text in a body or message | `invalid_id` | 422 |
| Bad ID text in a path | `not_found` | 404 |
| Text that starts with `<code>: ` | that code | 422 |

  - From C10 on, the text of each value error in `yw-types` starts with `<code>: `, as in `GeometryError`.
  - `detail` never quotes the input. It gives the line and the column. `fields[]` is empty when serde does not name the field.
- Tested with 15 wrong inputs of a detection: each JSON code came out as stated. The mapping of the ID text is written, but only its error text was tested.
- Limit: the function reads the start of the serde and uuid error text. Its tests must fail if a new version changes this text.
- Plan: C14.

**G-E5. ID text** (closes C01 other version; C08 upper case)
- Decision: the code of C08 is the rule.
  - Input: each form that `uuid` 1.30.0 reads, with any version. Output: always lower case with hyphens.
  - Code compares IDs as values, never as text. A path or topic uses the printed form.
  - Only the maker of new IDs (K23) guarantees version 7.
- Tested: upper case, braces, `urn:uuid:`, no hyphens, version 4 and the nil ID are read and print in the normal form.
- Plan: no new step. C14 proves the code.

**G-E6. Time types** (closes C08 `Seconds`, `Millis`; C08 time between instants)
- Decision:
  - `Seconds::try_from(f64)`, read with `get()`; negative or non-finite gives `out_of_range`. `Millis(pub u64)` has no check.
  - New: `Instant::since(self, earlier) -> Option<Seconds>`. It gives `None` when `earlier` is later.
  - The text of `DurationError` gets the start `out_of_range: `, because G-E4 cannot find the code now.
- Tested: 1.5 s across zero, equal times, wrong order and the full range. It needs no cast that Clippy refuses.
- Plan: C13 gets `crates/types/src/time.rs` in its Files. R22 and the rule steps use `time.rs#Instant`.

**G-E7. JSON of a secret** (closes C08, R-005)
- Decision: the JSON of `Secret` is one-way. A step that stores or sends a secret calls `expose()` and writes the encrypted, hashed or necessary value. A type with a `Secret` field is never stored as JSON.
- Plan: no step. ST-29 changes: review of a diff that serializes a type with a `Secret` field.

**G-E8. `Tensor` and `TensorBatch`** (closes C09 tensor; C01 shape)
- Decision:
  - `Tensor`: `f32`, row-major. The product of the shape must equal the number of values. A dimension of 0 has no values; an empty shape is one value.
  - `TensorError` gets no `Problem` code. An adapter gives `Failed`; a decoder gives `unsupported_layout`.
  - The tensor accepts NaN and infinite values. The decoder removes and counts the row (R-081). Vectors are refused (R-089).
  - `TensorBatch` is in `infer.rs` (A20). It joins images of equal shape (C, H, W) to one tensor (N, C, H, W); unequal shapes give `Unsupported`.
  - `run` gives one tensor for each model output, in the order of `output.names[]`, each with N first. N = 0 gives an empty list and no model run.
- Plan: A20; A27 and D16 use it. New R-014. Not tested.

**G-E9. `Percent`, `Fps`, `TrackId`** (closes C01)

| Type | File, step | Form |
| --- | --- | --- |
| `TrackId` | `track.rs`, C13 | As in `architecture.md` |
| `Fps` | `camera.rs`, C04 | Whole number 1 to 30, for a setting or a set rate. A measured stream rate is a plain number in its message |
| `Percent` | `settings.rs`, C04 | 0 to 100, fractions permitted. Not for load, which can be above 100 |

- Reason: R-375 rounds a lower rate down to a whole number. D-13 needs motion levels below 1%.
- Plan: Files do not change.

**G-E10. Settings of the service programs** (closes V11)
- Decision:
  - V11, M10, D15, E13 and H50 leave `main.rs` empty. The pipeline test uses the libraries (D-3).
  - Five new steps write the programs after K04. The other six services and the agent do it in their first step, which has all of `src/` in its Files.
  - `playback-timeline` comes after `kit-bus`, because B01 needs `Config`.
- Reason: `chains.sh --strict` refuses a seventh step in `engine-live` and `api-cameras`, so the engine and the API get a short chain each.
- Plan: rows below. H50 loses `services/api/src/main.rs`. New R-149.

**G-E11. Check of R-282** (closes E16)
- Decision: E16 compares the live events with a direct run of `RuleEngine` on the same detections. E02 compares them with `replay` on the tracks that it saved. R18 proves the tool only (R-051).
- Reason: the tool calls `replay`, and a test of the engine crate cannot start the program of another crate.
- Plan: E02 gets R-282 and Uses `crates/rules/src/replay.rs#replay`.

**G-E12. Subscriptions of a deleted user** (closes S21)
- Decision: `store-alerts` comes after `store-users`. In `0005_alerts.sql`, `subscriptions.user_id` references `users(id)` with `ON DELETE CASCADE`.
- Reason: the database deletes both in one transaction, and no step can forget it.
- Tested with SQLite: the rows go, a rollback restores them, and a row with no user is refused. `sqlx` turns foreign keys on by default. Not tested on PostgreSQL.
- Cost: none on the critical path; it is 152 with and without this entry.
- Plan: S14, S21. S11 writes `delete_user`. New R-164.

**G-E13. `UserId`** (closes C06)
- Decision: S13 uses `ids.rs#UserId`. C06 does not export it again.

**G-E14. Helper functions in test files** (closes C08 Clippy)
- Decision: a helper with no `#[test]` returns `Result` or `Option`. Only `#[test]` functions call `unwrap`, `expect` or `panic!`.
- Tested: Clippy refuses `unwrap` in the helper and accepts it in the test.
- Plan: no step. ST-03 changes.

**G-E15. Generated web types** (closes W02)
- Decision: `.gitattributes` gets `web/src/api/gen/*.ts -diff`, as for `docs/api/*.json`. Each step that writes such a file compares it with the generated text, as W31 does.
- Tested: git counts 0 lines for the file. A sample for the event list has 97 lines.
- Limit: a review does not see the content of these files in a diff.
- Plan: W02 gets `.gitattributes` in its Files.

**G-E16. Step sizes** (closes Z19 two rows; C04; C09 estimates)
- G-14: "`step.sh verify` applies `STEP_MAX` when a step is built. Review corrections go into the commit of their step, and no check measures it again, so a step can become larger. No step is planned above the limit." No step names and no sizes.
- Estimates of steps that are not built get the factor 1.8, with 2.1 as the high value. Measured: C08 1.56, C09 2.06, together 1.77.
- Each later chain gets a size check with this factor against `STEP_MAX` (D17) before it starts, and a re-plan if necessary. `types` is first.
- `skeleton`, from C10 on: a step is divided when its probable size is above the limit, or its high value is more than 5% above it. The sizes include the changes of this revision.

| Step | Estimate | Probable | High | Result |
| --- | --- | --- | --- | --- |
| C10 | 325 | 585 | 683 | C10 label and score, C18 detection |
| C13 | 302 | 544 | 634 | C13 tracks and `since`, C19 events and modes |
| C14 | 365 | 657 | 767 | C14 problem, C20 codes of JSON errors |
| A20 | 340 | 612 | 714 | A32 report, A20 trait and `TensorBatch` |
| S24 | 305 | 549 | 641 | S24 save, S27 read |
| C16 | 295 | 531 | 620 | stays |
| K28, K29, A30, R24, S22, S23, D16, H53 | 290 | 522 | 609 | stay |

- No two steps are joined. Each pair of neighbours with one subject has a high value above the limit; W31 and W32 have it because `web/src/api/gen/` counts until W02.

**G-E17. Runner image and action versions** (closes Z15, both rows)
- Decision:
  - All jobs name `ubuntu-24.04`. The integrator raises it in its own commit, after `actionlint` in `ci/tools.lock` knows the new label.
  - `checkout` v7, `setup-node` v7, `cache` v6, `upload-artifact` v7.
- Reason: `ubuntu-latest` changes with no commit. actionlint 1.7.12 accepts `ubuntu-24.04` and refuses `ubuntu-26.04`. The newest releases of the four actions declare Node 24 (read from GitHub). Move to 26.04: https://github.blog/changelog/2026-09-17-ubuntu-26-generally-available-and-latest-migration
- The guardrails branch already installs Python 3.13.15 with `uv`, which addresses the cause named in the gap row.
- Plan: no step. The integrator can include it in the present CI correction. A chain with a tester and an implementer cannot, because the hook refuses `.github/workflows/`.
- Not tested: a run on GitHub with these versions.

**G-E18. Tests of the check scripts** (closes Z42 two rows; Z16)
- Decision: three archtests run the scripts in a small repository with fake programs and no network.
- Tested as shell prototypes:

| Script | Result | Time |
| --- | --- | --- |
| `ci/check.sh files` | Refuses 10 bad files, a failed or silent self-test, and failures of shellcheck, shfmt and actionlint. With the self-test call deleted, the test finds it | 1 s |
| `ci/audit.sh licences` | 10 cases: npm terms, new and named proprietary packages, `train` in image files | 2 s |
| `ci/coverage.sh`, `ci/mutants.sh` | Limits at 90%, 75% and 70%, and just below | 1 s |

- The self-test step in `release.yml` needs no test. T1 in the same job runs the self-test again.
- Limits: only the Rust part of the last two scripts is tested. No test finds a deleted call of the Rust checks in `ci/check.sh`; a review does.
- Plan: new chain `check-scripts`, because `check-gaps` would have more than 6 independent steps.

**G-E19. Line removed from the required test list** (closes Z13)
- Decision: `required.rs` compares the list with the folders. A line must exist for each store module, each service (log marker), each `docs/api/*.json` and each page test in `web/src/pages/`.
- Checked: the present list agrees with the tree and with all files in the plan.
- Limit: a line is missed only until its file exists. The rules with one line are found by their name. One removed line of ST-43 is not found.
- Plan: Z48.

**G-E20. Name check record** (closes Z19: R-655, TODO signer)
- Decision: the record has exactly one line for each of `Name`, `Result`, `Signed-by` and `Date`. Two persons sign on one line. Notes must not start with a field name.
- Tested: a record with `clear` and `conflict` is refused. Two present self-test cases expect the old rule (two signers; a second empty signer line), and Z49 changes them.
- Z49 also adds the self-test case `TODO` with a blank at the end.

### Plan rows

| ID | Chain | Step | Reqs | Files | Proof |
| --- | --- | --- | --- | --- | --- |
| Z48 | check-gaps | Find a line that the required test list does not have | - | `tools/archtest/tests/required.rs` | `cargo test -p yw-archtest --test required --locked` |
| Z49 | check-gaps | Refuse a name record with two lines for one field | R-655 | `ci/release-check.sh`, `docs/release/README.md` | `bash ci/release-check.sh --self-test` |
| Z50 | check-scripts | Test the file rules of the check script | - | `tools/archtest/tests/check_files.rs` | `cargo test -p yw-archtest --test check_files --locked` |
| Z51 | check-scripts | Test the licence rules of the audit | R-656, R-657 | `tools/archtest/tests/audit.rs` | `cargo test -p yw-archtest --test audit --locked` |
| Z52 | check-scripts | Test the limits of coverage and of mutation testing | - | `tools/archtest/tests/limits.rs` | `cargo test -p yw-archtest --test limits --locked` |
| V13 | stream-live, last | Start the stream program with its settings | R-149 | `services/stream/src/main.rs`, `src/run.rs`, `tests/program.rs` | `cargo test -p yw-stream --test program --locked` |
| M12 | motion-level, last | The same for motion | R-149 | The same files in `services/motion/` | `cargo test -p yw-motion --test program --locked` |
| D18 | detection-groups, last | The same for detection | R-149 | The same files in `services/detection/` | `cargo test -p yw-detection --test program --locked` |
| E17 | engine-run | The same for the event engine | R-149 | The same files in `services/engine/` | `cargo test -p yw-engine --test program --locked` |
| H54 | api-run | The same for the API | R-149 | The same files in `services/api/` | `cargo test -p yw-api --test program --locked` |

Uses:
- V13, M12, D18, E17, H54: `crates/kit/src/config.rs#Config`, `crates/kit/src/log.rs`, `crates/kit/src/bus.rs#Bus`.
- Z48: `tools/archtest/required-tests.toml`.
- Z50, Z51: the script and `tools/archtest/src/lib.rs#sample`. Z52: both scripts.

| Chain | Scope | After |
| --- | --- | --- |
| check-scripts (new) | The rules of the check scripts have tests | skeleton |
| engine-run (new) | The event engine starts with its settings | kit-bus, kit-run |
| api-run (new) | The API service starts with its settings | kit-bus, kit-run |
| store-alerts | - | add store-users |
| playback-timeline | - | add kit-bus |
| engine-live | - | add engine-run |
| livetest-stack, api-lease | - | add api-run |

| Changed step | Change |
| --- | --- |
| C10 | Files: `crates/types/src/geometry.rs` |
| C13 | Files: `crates/types/src/time.rs`. Reqs: R-013 |
| C14 | Reqs: R-012, R-015 |
| A20 | Reqs: R-014 |
| H50 | Files: without `services/api/src/main.rs` |
| E02 | Reqs: R-282. Uses: `replay` |
| S13, S16 | Uses: G-E13, G-E2 |
| S14 | Uses: `crates/store/migrations/0004_users.sql` |
| S21 | Reqs: R-164. Uses: `crates/store/src/users.rs#delete_user` |
| B01, O01, L01, N01, Q01, U04 | Reqs: R-149. Uses: `crates/kit/src/config.rs#Config` |
| P01 | Reqs: R-149 |
| W02 | Files: `.gitattributes` |

The chain check did not include the changes of H50 and S16, or the Reqs of C13, C14 and A20.

Changes found when the documents were written:

| Subject | Change |
| --- | --- |
| Divided steps (G-E16) | C20 has R-012 and R-015 of C14. A32 has R-100 of A20. C19 has R-003 of C13 |
| livetest-stack | After: add stream-live. X06 needs the stream program with its settings (V13) |
| Q14 | Uses `label.rs#ImageLabel`, as S16 |
| H07 | Uses `delete_user`. It is the caller of the function of S11 |
| P01, B01, O01, L01, N01, Q01, U04 | Files and Proof: `tests/program.rs` for R-149 |
| Each later step that writes `web/src/api/gen/` | The Proof has the comparison of W31. W27, W28 and W29 write one file for each route group, because one file from three documents cannot be compared |
| G-E4 | Two more codes, tested with serde_json: an unknown name of a fixed list gives `unknown_value` (422); a whole number that its type cannot hold gives `out_of_range` (422). Each other fault of the shape, for example in a `Secret`, gives `invalid_type` (400) |
| G-E10 | A program writes one log line `started`, so that a test can see the start |

### New and changed requirements

| ID | Requirement | Acceptance check |
| --- | --- | --- |
| R-012 (new) | An ID must be read from each UUID text form and print in one form. | The forms of G-E5; `x` and an empty text give `invalid_id` |
| R-013 (new) | A duration must be finite and not negative. | -0.1, NaN and infinity give `out_of_range`; the cases of `since` in G-E6 |
| R-014 (new) | An adapter must get a group as one tensor and give one tensor for each model output. | Two images (3, 4, 4) give (2, 3, 4, 4); unequal shapes give `Unsupported`; no image gives an empty list |
| R-015 (new) | Bad JSON must give the code of its fault. | The table of G-E4; no `detail` has the input value |
| R-149 (new) | Each service program must read its settings at the start and stop on a signal. | `YW_BUS_URL` of `http://x`: exit 2 and one log line with `invalid_bus_url`; with the pinned broker it starts, and SIGTERM gives exit 0 |
| R-164 (new) | The subscriptions of a deleted user must go with the user. | Two users, one deleted: only the rows of the other stay; a failed delete changes nothing |
| R-001, R-002, R-004, R-282, R-655 | G-E1 to G-E5, G-E11, G-E20 | As stated there |

### Documents to change

| File | Items |
| --- | --- |
| `standards.md` | ST-03, ST-29 |
| `architecture.md` | Types table, adapter traits, D-42, D-58 |
| `requirements.md` | Rows above, Defaults (error codes), Edge cases R-001, R-002, R-004 |
| `guardrails.md` | G-13, G-14, G-18, G-19, G-23, G-24, G-32 |
| `plan.md` | Rows above, notes on C08 to C14, V11 to H50 and sizes, "Build steps of S1", waves |

## Revision 6: gaps found in the zone steps and at the end of guardrails (2026-12-29)

The architect made these choices. No user decision was necessary. The rows of `guardrails`, C08, C09, C10, C18 and C11 do not change. "Tested" means a scratch copy, now deleted.

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-F1 | C12 `inward` | `"inward": "left"` or `"right"`: the side of a person who goes along the line in the image from the first point to the last. For a line drawn from left to right, `right` is below the line. Another text gives `unknown_value`; absent or `null` gives `invalid_zone`. | R-030 checks one line segment at a time, and a side holds for each segment. A point on the yard side fails for a bent line: for (0, 0.5), (0.5, 0.5), (0.5, 1), the point (0.9, 0.9) is right of the first segment and left of the second. To turn the arrow (A26) is to change one word. | R-007; `architecture.md` `Zone`; C12, R08, W09, W10 |
| G-F2 | Found with G-F1 | R08: a step that crosses more than one segment counts by its last crossing. W09: the arrow is at the middle of the line, perpendicular in pixels. The first side of a new line is the side of the yard zone; with no yard it is `right`. The page always sends `inward`. When the kind changes, the page removes the fields of the old kind. | A fence can bend and cross itself (G-F3). A26 says that the inward side has the yard. | R-030, R-519; R08, W09, W10. Files do not change |
| G-F3 | C11, four rows | A fence that crosses itself is accepted. A polygon that touches or overlaps itself is refused. The limit of 64 counts after the merge, and the first of two equal neighbours stays. New: a triangle with its three points on one line gives `invalid_zone`. | The first three are the behaviour of c7dc688. A triangle with no area is a line, and feet on an edge count as inside (R-027). Polygons of 4 or more points on one line are refused already. | R-006, Edge cases; new step C22 |
| G-F4 | C12 name | The type refuses a bad name. New type `Name` in `names.rs`: spaces at both ends are removed, then 1 to 64 characters (not bytes) and no control character, else `invalid_name` (422), also for an empty name. JSON prints the name without these spaces. The store and the API check that it is unique. | Camera, zone and person names have the same rule. A line break in a name must not reach a mail header or a log. | New R-016; Defaults "Names"; new step C21; C04, S18 and H32 use `Name` |
| G-F5 | C12 `facing_deg`, fields of other kinds, `points` | `facing_deg`: from 0 to less than 360 as a 32-bit float, else `out_of_range`; 360 and negative values are refused. `inward`, `facing_deg` or `door_id` on a kind that does not use it gives `invalid_zone` with the field; `null` counts as absent. `points` absent or `null` gives `missing_field`; an empty list gives `invalid_zone`. | One direction has one value, and no value is changed silently. `points` is necessary for each kind, as `id` and `name` are. | R-006, R-007, Edge cases; C12 |
| G-F6 | Z01 build folder | `BUILD_ENV` loses the line `CARGO_TARGET_DIR`, so each checkout builds in its own `target/`. `ci/check.sh files` fails when `CARGO_TARGET_DIR` is set to a folder outside the checkout. sccache stays. | Cargo compares file times and does not see that the files are of another checkout. `target/` goes with the worktree; a folder in the cache would stay. | Integrator commit 1; new ST-66; G-36; Z50 |
| G-F7 | Z15 actions | Integrator commit 2 on `dev`: the versions of G-E17. | `ci/release-check.sh` accepts each `@v<number>` and does not change. | G-17; no step |
| G-F8 | Z16 audit | `ci/audit.sh` runs each command that uses the network up to 3 times, with waits of 5 and 15 s. The wheel part repeats the single request, because the lock file has 1,173 wheels. The last result counts. | A finding fails three times, so a new try cannot hide it. | G-19; new step Z53 |
| G-F9 | Z17 cache | Text of G-17: "Each CI job that runs `ci/tools.sh` has a cache keyed on the hash of `ci/tools.lock`: `t1`, `steps` and `t3` in `ci.yml`, `code` and `stack` in `t2.yml`, and the job of `release.yml`." | All six jobs have it already. | G-17; no step |
| G-F10 | C18 array form | The array form is not part of the interface. The API document names objects only, and JSON prints objects only. The code does not refuse an array, and no test covers it. | serde accepts it for each struct. To refuse it, each type needs extra code, or `yw-types` needs a general deserializer. The committed code stays correct. | R-001 and the limits below "Codes of JSON errors"; no step |
| G-F11 | Found with G-F5 | The API refuses a set of zones with `invalid_zone` when a `door_id` is not the ID of a `door` zone in the same set. | The type sees one zone only. | R-326; H09. Files do not change |

Limit of G-F10: a box sent as `[x, y, width, height]` is read as left, top, right, bottom. It is refused only when these values are not a valid box.

### Tests and measurements

| Subject | Result |
| --- | --- |
| G-F1, G-F3 to G-F5 | A prototype passes the 13 waiting tests of C12 and all tests of `yw-types`. Checked: both sides; 1, 64 and 65 fence points; the merge; each refusal in the table |
| G-F6, checks of all crates (Clippy, tests, doc tests), 3 runs each, medians | First run in a new checkout 21.6 s. After a change in one file 9.3 s. With all sources newer, as after another checkout, 10.7 s. `T0_BUDGET` is 120 s |
| G-F6, disk | 1.5 GB for each checkout. The three slot folders have 13.4 GB now |
| G-F6, worktree | `git worktree remove` works with an ignored `target/` |
| G-F8, fake programs | Two failures and then a pass: PASS. Three failures: FAIL |

Not tested: G-F2, G-F7, G-F11, the new try for one wheel, and shellcheck on the changed `ci/audit.sh`.

### Integrator commits on `dev`, directly after `guardrails` lands and before `skeleton` continues

1. **Build folder.**
   - Files: `.devteam/config`; `ci/check.sh`; `tools/archtest/src/lib.rs`, only the comment that says that worktrees share a build folder.
   - Proof: two checkouts, the older with C08 and the newer with C11. Run `cargo test -p yw-types --lib` through `check.sh --run` in the newer and then in the older. Before the change the older gives 12 tests, after it 2.
   - Violation demo: `CARGO_TARGET_DIR` set to another folder, then `bash ci/check.sh files` fails.
   - The message has the times before and after (ST-28). Z01 measured 8.1 s with a filled shared folder and 23.1 s with an empty one.
   - `skeleton` gets the commit by its rebase onto `dev`. Then delete the old folders `.devteam/cache/target-*` when no check runs.
   - Lasting test: Z50 gets the case of a folder outside the checkout, and fails when the check is deleted from `ci/check.sh`.
2. **Actions.**
   - `checkout` v7, `setup-node` v7, `cache` v6, `upload-artifact` v7.
   - Add `--retry 3` to the `curl` downloads in the workflows, which have the fault of G-F8.
   - Proof: `bash ci/check.sh files`, then CI on `dev`, and one manual run for `t3`, the only job with `upload-artifact`.

### Plan rows

| ID | Chain | Step | Reqs | Files | Uses | Refs | Proof |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C22 | skeleton, after C11 | Refuse a triangle with no area | R-006 | `crates/types/src/zone.rs`, `crates/types/tests/zone_points.rs` | - | `docs/reference/digest/cards/intrusion-rules.md` | `cargo test -p yw-types --test zone_points --locked` |
| C21 | skeleton, before C12 | Add the name type of cameras, zones | R-016 | `crates/types/src/names.rs`, `crates/types/src/lib.rs`, `crates/types/tests/name.rs` | - | `docs/reference/digest/cards/product-requirements.md` | `cargo test -p yw-types --test name --locked` |
| Z53 | check-scripts, after Z51 | Try the network calls of the audit again | R-656 | `ci/audit.sh`, `tools/archtest/tests/audit.rs` | `tools/archtest/src/lib.rs#sample` | - | `cargo test -p yw-archtest --test audit --locked` |

- C12, C04, S18 and H32: Uses gets `crates/types/src/names.rs#Name`.
- C21 and C22 are separate steps, because C12 with both would be above 600 lines. C12 alone is about 550 lines (estimate from the prototype).
- `chains.sh --check --strict` passes with these rows: 144 chains, 453 steps, critical path 159 (157 before).

New cases for the tests of C12:
- A fence of 2 points parses and prints the same with `left` and with `right`.
- 1 fence point gives `invalid_zone`; 64 are accepted; 65 are refused; equal neighbours merge.
- `up`, `Left` and an empty text as `inward` are refused.
- `facing_deg` of -0.1 and 360 give `out_of_range`; 359.99 is accepted.
- Each unused field is refused, and `null` in it is accepted.
- `points` absent and `null` are refused as a missing field.
- A bad name is refused, and `"  Front  "` prints `"Front"`.

### New and changed requirements

| ID | Requirement or change | Acceptance check |
| --- | --- | --- |
| R-016 (new) | A name must have 1 to 64 characters after the spaces at both ends are removed, and no control character. | `"  Front  "` prints `"Front"`; 64 times `é` is accepted; 65 times, an empty text, spaces only and a tab between letters give `invalid_name` |
| R-006 | G-F3, G-F5 | (0.1, 0.1), (0.5, 0.5), (0.9, 0.9) as a yard gives `invalid_zone`; a crossing fence is accepted; `inward` on a door gives `invalid_zone` |
| R-007 | G-F1, G-F5 | `left` and `right` print the same; `up` gives `unknown_value`; `facing_deg` 360 gives `out_of_range` |
| R-030 | G-F1, G-F2 | Line (0.1, 0.5) to (0.9, 0.5) with `right`: a step from y 0.4 to 0.6 gives a trigger, the opposite step none; with `left` the reverse. A step over two segments counts by the last crossing |
| R-326 | G-F11 | A `door_id` that names a yard, or no zone of the set, gives `invalid_zone`, and nothing is saved |
| R-519 | G-F2 | A turn changes `left` to `right`; the first arrow points to the yard; a change from fence to yard sends no `inward` |
| R-001 | Limit of G-F10 | No new check |

### Documents to change

| File | Items |
| --- | --- |
| `standards.md` | New ST-66: each checkout builds in its own folder. Enforcement: lint, `ci/check.sh files` |
| `architecture.md` | Types table: `Zone`, new `Name`; range of decision IDs |
| `requirements.md` | Rows above; Defaults "Names"; limits of JSON codes; Edge cases R-001, R-006, R-007, R-016, R-030, R-326, R-519 |
| `guardrails.md` | G-17, G-19, G-36 |
| `plan.md` | Rows above; notes on C12, C21, C22, Z50 and Z53; waves |

## Revision 7: gaps found in the type steps of skeleton (2026-12-29)

The architect made these choices. D0 to D17 and A1 to A46 do not change. The rows of all committed steps and of C15 do not change. "Tested" means a scratch copy, now deleted.

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-G1 | C19 empty text; C20 `null`, `true`, `[]`, `{}`, 7 | An empty text in a field with a fixed list gives `unknown_value` (422). New function `read_json(input)` in `problem.rs` for all JSON input. When serde_json reports "expected value" and the text is correct JSON, `null` gives `missing_field` and each other value that is not a text gives `invalid_type`. The enum types do not change. | One cause and one solution for all present and later enums. The error value alone cannot show the difference; the input can. Tested in a field, an optional field, a list, a flattened message and as the full text. | R-015, Defaults, "Codes of JSON errors"; new C23, new ST-67 |
| G-G2 | C20 `{"home":null}` | Limit, as in G-F10: the code accepts it as `home`. It is not part of the interface, and no test covers it. | A refusal needs code in each enum. | Limits below the codes; no step |
| G-G3 | C20 field two times | `fields[]` has the name of an absent field and of a field that is present two times. | serde gives the name, and it is a name of the type, not of the input. | R-015; C23 |
| G-G4 | C20 line 0, column 0 | With no place, `detail` starts with "In the full value," in place of the line and the column. | The check runs on the full value. | R-015; C23 |
| G-G5 | C20 words of serde; I/O error | The words of serde ("expected u8") are sufficient. The pages show their own text for each code. No code reads JSON from a stream: `read_json` takes the bytes, so an I/O error cannot occur. | These texts are for a developer. | R-015; no step |
| G-G6 | C14 `title` | The rule of C14 is sufficient: the words of the code with a capital letter. There is no table. The requirement row that names a new code defines it. | The title is the same for each occurrence (RFC 9457). | Defaults (error text); no step |
| G-G7 | C14 `fields[]` | One element is the name of a field, as text. | The present tests agree. | Defaults (error text); no step |
| G-G8 | C14 reading a `Problem` | `kit::http::Client` (K06) reads it, to log the code and to give it to the caller. C23 adds the read form. A `type` that is not an address of the platform is refused. The client then reports the status only. | K06 cannot change `problem.rs`. | C23, K06 |
| G-G9 | C21 | `Name` accepts U+2028 and U+2029. Only category Cc is refused. | They are not line breaks in a mail header or in a JSON log line. The committed code stays. | R-016, Edge cases; no step |
| G-G10 | C12 | A zone with two faults gives the first code in this order: a fault of one value, a field of another kind, an absent `inward` or `door_id`, the points. | Behaviour of 9e605b4. | R-006, R-007; no step |
| G-G11 | C13 `TrackId` | JSON, topic and database have one text: `<camera_id>_<number>`. The number is signed, 64 bits, decimal. Another text gives `invalid_id`. | A text can be a key in the pages and in a column. Tested. | New R-017; types table; C24 |
| G-G12 | C13 track number | The number is the time of the first frame of the track in microseconds, or the last number of this camera plus 1 when that is higher (changed by G-M9). New tracks of one frame get their numbers in the order of `detections[]`. | Two engines read the same message and give the same IDs (D-8). | R-024, D-8; R24 |
| G-G13 | Found with G-G12 | The event ID is made from the track number: `EventId::for_track(camera, number as an instant)`. | Two persons who come in one frame have the same start time. With the start time they would have one event ID. C08 stays. | D-8, `EventId` row; C25 |
| G-G14 | C13 fields of `Track` | `Track` is one object in one frame: `{track, box, label, score}`. `zones[]` is in the message only. | The forms are below. | R-017; C24, C17 |
| G-G15 | C13 path, speed, last full height | `Track` does not have them. The tracker has the start, the last seen time and the last full box. `RuleEngine` has the path and the rule times. R07 computes speed and direction from the path. | `Track` stays small in the message and in the saved chunks. | R-024, R-026; R24, R30, R05, R07 |
| G-G16 | Found in R24 | A detection continues only a track with the same label. The rules use tracks with the label `person` only. | A car must not continue a person. | R-020; R24, R29 |
| G-G17 | C19 `Event` | New step C25 defines `Event`, `Trigger`, `EventState` and `PathPoint`. The forms are below. | R30, S24, S27 and R19 use them. | New R-018; C25 |
| G-G18 | C19 modes | `home`: people of the home are in it and awake. `away`: nobody of the home is in it. `night`: the people of the home are in it and asleep. The mode changes the alert level only (S1-I49 to S1-I51), never the recording of an event. | No document defines them. C19 stays. | `Mode` row of the types table |
| G-G19 | Z18 `release.yml` | It runs with the first private build: the integrator pushes the tag `build-1` after the chains of build step 1 have landed. | It starts from the tagged commit, so no other branch is necessary. | G-17; no step |
| G-G20 | Z18 `t3` | Open: see the question to the user. | GitHub starts a schedule and a manual run only for a workflow on the default branch of GitHub. That branch has only `LICENSE`. | T3 in `guardrails.md` |

### Forms that other parts can observe

**`ZoneRef`** (`zone.rs`, C24): `{id, kind, name}`, with the kind and the name at that time. A deleted zone stays readable in an event. Lists are in the order of the ID.

**`Head`** (`track.rs`, C24): `{track, nose, left_eye, right_eye, left_ear, right_ear}`.
- Each point is `{point {x, y}, score}` in values of the full image, or `null`.
- `heads[]` has the points, not an angle. The engine computes the angle (R11).

**`Event`** (`event.rs`, C25):

| Field | Form |
| --- | --- |
| `id`, `camera_id` | Come from `track` |
| `track` | Text of `TrackId` |
| `revision` | Whole number from 1. Rises by 1 at each new trigger and at the close |
| `start` | Time of the first trigger. The recorder has only 10 s in memory before it (S1-C42) |
| `end` | `null` while the event is open; then the time of the last frame with the person (R-038) |
| `triggers[]` | `{kind, at, zone, score, reason}`, in time order, each kind one time, one at least. `zone` is a `ZoneRef`. `score` is the score of the person in the trigger frame |
| `path[]` | `{at, box}`, 100 points at most, in time order, from the start of the track |

- The state is `closed` when `end` has a value.
- The reason of the event is the sentences of its triggers with a space between them.
- Bad parts give `invalid_event`.
- The feet of a path point are the bottom centre of `box`. When the feet are hidden, `box` has the estimated bottom.
- Path (start values): a new point after 0.2 s at least. At 100 points, each second point goes and the interval doubles.

**Messages** (`msg.rs`): one JSON object with `schema`, `at`, `device` and the fields of the topic.
- `schema` is 1. A change that an old reader cannot read gets a new number.

| Message | Step | Fields |
| --- | --- | --- |
| `DetectionsMessage` | C16 | `frame_time`; `model` (`ModelId`); `full_frame`; `detections[]`; `heads[]`, empty with no pose model |
| `TracksMessage` | C17 | `frame_time`; `tracks[] {track, box, label, score, zones[]}`, each zone a `ZoneRef` |
| `EventMessage` | C17 | `event`, `camera`, `state`, `revision`, `kinds[]`, `start`, `end`, `reason`, `track` |

- The engine sends one tracks message for each detections message, also with an empty list.
- `tracks[]` has only the tracks that this frame shows (S8-X03). M05 keeps the region of a track for 2 s after its last message (S1-C52, D-9).

**Topics** (`topic.rs`):
- C15 has all topics except the two of `service/{device}/{service}`. C07 adds these two with a list of the eleven service names.
- C17 adds the reading of a topic from its text, because the messages do not name the camera, and `TopicFilter`, one value for each row of the table with `+` in place of the ID.

**List answer of the API**: `{"items": [...], "next_cursor": "<text>" or null}`.
- The cursor of events is `<start_us>_<event_id>`.
- The order is `start` from the newest, then rising ID.

**Sentences of R-039**:

| Trigger | Sentence |
| --- | --- |
| Approach | "Person in the approach area for 2 seconds, moving nearer to the door." |
| Fence line | "Person crossed the fence line to the inner side." |
| Yard | "Person in the yard for 1 second, inside the fence." |
| Peeking, head turned | "Person in the window area for 9 seconds, with the head turned to the window." |
| Peeking, head not visible | "Person in the window area for 8 seconds, with the head not visible." |

The time is from the entry into the zone to the trigger. 1 gives "1 second"; more than 120 s gives minutes.

**Tables of `0001_base.sql`** (S23). A landed migration never changes (ST-15), so S23 writes the columns for S03, S04, S05, S08 and H14 also.

| Table | Columns |
| --- | --- |
| `settings` | `name` key, `value` JSON, `revision` |
| `devices` | `id` key, `name`, `name_key` unique, `joined_us`, `report` JSON or null, `report_us` or null |
| `cameras` | `id` key, `name`, `name_key` unique, `settings` JSON with no secret, `password` encrypted text or null, `created_us` |
| `zones` | `id` key, `camera_id` references `cameras`, `ON DELETE CASCADE`, `name_key`, `position`, `zone` JSON; unique (`camera_id`, `name_key`) |
| `events` | `id` key, `camera_id`, `track`, `revision`, `start_us`, `end_us` or null, `path` JSON, `saved_us` or null, `mark` or null. Indexes (`start_us`, `id`) and (`camera_id`, `start_us`) |
| `event_triggers` | `event_id` references `events`, `ON DELETE CASCADE`, `kind`, `at_us`, `zone` JSON, `score`, `reason`; key (`event_id`, `kind`) |

- Types: `TEXT`, `BIGINT`, `DOUBLE PRECISION`. `name_key` is the name in lower case. A zone name is unique for its camera.
- `events.camera_id` has no foreign key: an event stays after its camera is deleted, and the skeleton saves no camera.
- `save_event` writes only a higher revision, and never changes `saved_us` or `mark`.

**Frame bus on Linux**:
- Each header is a length of 4 bytes, big-endian, and then JSON of 64 KiB at most.
- `seq` is a 64-bit number, `width` and `height` are 32-bit numbers, `regions[]` has boxes, `handle` is the slot number.
- The writer opens the shared memory with a new name, removes the name at once, and sends the file descriptor with the first header of a camera.
- The reader sends `{camera, handle}` to free a slot.
- `rgb24` has 3 bytes for each pixel and no filler bytes.

### Rust interfaces of skeleton

| Item | Form | Step |
| --- | --- | --- |
| `Clock` | `system()`, `set(at)`; `now()`, `monotonic()`, `sleep(duration)`; `advance(duration)` for a set clock | K23 |
| `kit::ids::new_uuid(&Clock)` | UUID version 7; the caller puts it in the ID type | K23 |
| `Bus` | `local()`; `publish(&Topic, &Message<T>)`; `subscribe(TopicFilter)` gives a `Subscription`; `next()` gives `Received {topic, payload}`; `Received::read()` uses `read_json`. The local bus drops no message | K24, K25 |
| `Frame` | `{camera, frame_time, width, height, format, regions, full_frame, pixels}`. The writer adds `seq` and `handle` for the header | K26 |
| `FrameWriter`, `FrameReader` | `bind(path)`, `send(&Frame)`, `dropped()`; `connect(path)`, `next()`. A frame holds its slot until it is dropped | K29 |
| `ModelArtifact` | `{id, file, family, width, height, outputs[], labels[], score_low}` | A20 |
| `StreamSource`, `FrameSpec` | `Url(text)` or `File(path)`; `{camera, start, width, height, format}` | A21 |
| `AdapterReport` | Fields as in `architecture.md`. `measured_dps` is `null` before the first measurement; `formats[]` is `fp32`, `fp16`, `int8` | A32 |
| `Seen` | `{track, start, full}` in `tracker/mod.rs`. `full` is the box with the estimated bottom; R24 sets it to the box, and R05 computes it. `feet(&Seen)` gives `{point, estimated}` | R24, R03 |
| `RuleEngine` | `new(camera, zones)`; `update(&DetectionsMessage)` gives `{tracks, hits, events}`. The tracker stage and the rule stage are two functions, so R17 can run the rules on saved tracks. R29 gives `hits`; R30 adds `events` and keeps `hits`, because the test of R29 reads it | R29, R30 |
| `events.rs` | `save_event`, `find_event`, `open_events`, `list_events(query)` with optional camera, `from`, `to` and cursor, and a limit | S24, S27, S26 |
| `start(parts)` of a service | Gives a tokio `JoinSet`; the caller stops it. The first step of each service defines all fields of `Parts`, because M11, D17, E14 and E16 cannot change its test `run.rs` | V11, M10, D15, E13, H50 |
| Fields of `Parts` | All: bus, clock. Motion also: device, registry, `FrameWriter`, cameras with their sources. Detection also: device, registry, `FrameReader`, model. Engine also: device, database, zones. API: database | as above |
| `CameraStreams` | `{camera, high, low}`, both addresses as `Secret`. V12 gives the go2rtc settings as JSON text in a `Secret` | V12 |

Notes for the tests:
- In skeleton a track gives one event at most, and no event closes. R12 adds the close.
- The fixture model has the label list `["person"]`.
- W33 shows the time, the sentences and the zone names. W14 adds the path and the buttons of R-522.
- H53 writes `x-permission` with the role viewer.

### Check of the Uses: remaining steps of skeleton

| Missing | Steps that need it | Closed by |
| --- | --- | --- |
| `Event`, trigger, path point | R30, S24, S27, C17, H53 | C25 |
| JSON of `Track`, `TrackId`; the form of `zones[]` and `heads[]` | C16, C17, E14 | C24 |
| JSON reader for messages | K24 | C23 |
| Topic from its text; topic filter | K24, E14, E16 | C17 gets `topic.rs` in its Files |
| Columns of the base tables | S23 | The table above |
| `FrameWriter`, `FrameReader` in place of `Ring` | M11, D17 | Uses |
| Clock, registry, zones, source and model types at the first step of a service | V11, M10, D15, E13, H50 | Uses |
| Sentence for the approach | R30 | Table above |
| Fields of the types in "Rust interfaces" | K23 to X15 | Table above |

For (a) and (c): each other item has an earlier step that writes its file, and the file is in the Files of that step.

### Check of the Uses: all chains, with a script

The script compares each Uses path with the Files of the earlier steps of its chain and of the chains before it, and with the dependencies of the crate. A writer from `guardrails` does not count, because it made empty modules only. For this reason `chains.sh` did not find B04 and Q10.

| Step | Missing | Correction |
| --- | --- | --- |
| B04 | `devices.rs#list_devices`: S05 is not before it | `playback-video` comes after `store-config` |
| Q10 | `sessions.rs#create_token`: S11 is not before it | `models-jobs` comes after `store-users`; S11 writes `create_token` |
| D13 | `yw-detection` has no dependency on `yw-rules` | Uses `track.rs`; the service sends face points, not an angle |
| R21 | `yw-rules` has no dependency on `yw-families` | Uses `crates/types/src/model.rs#Manifest`. `families/manifest.rs` only exports this type again |
| U07 | `yw-agent` does not call the Apple adapter | This Uses entry goes; After stays |
| X06 | It starts programs and calls no function | Uses the `main.rs` of the five services |

Found by reading the names of the symbols:

| Step | Missing | Correction |
| --- | --- | --- |
| E03 | No step writes `open_events` | S27 writes it |
| H43 | No step writes `events_of_day` | Uses `list_events` with `from` and `to` |
| H14 | No step stores the mark of an event | S08 writes `mark_event`; H14 uses it |
| P01, B03 | No step writes `recording_name` | C05 gets `names.rs` in its Files |
| R05 | It cannot set the estimated box | Files get `tracker/byte.rs` |

To decide before these chains start:
- `types`: the fields of the types of C04 to C07, with the same check as here.
- `engine-live`: E03 needs the last place and the last seen time of an open event. The path in the database ends at the last saved revision.
- `models-labels`: Q08 reads marks from `EventMessage`, which does not have them.

### Plan rows

| ID | Chain | Step | Reqs | Files | Uses | Refs | Proof |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C23 | skeleton, after C15 | Read JSON text with the code of each fault | R-015 | `crates/types/src/problem.rs`, `crates/types/tests/read_json.rs` | `crates/types/src/mode.rs#Mode`, `crates/types/src/zone.rs#Zone`, `crates/types/src/detection.rs#Label` | `docs/reference/digest/cards/services-architecture.md` | `cargo test -p yw-types --test read_json --locked` |
| C24 | skeleton, after C23 | Add the JSON form of tracks with their heads | R-017 | `crates/types/src/track.rs`, `crates/types/src/zone.rs`, `crates/types/tests/track_json.rs` | `crates/types/src/geometry.rs#NormPoint`, `crates/types/src/detection.rs#Score`, `crates/types/src/problem.rs` | `docs/reference/digest/cards/person-tracking.md` | `cargo test -p yw-types --test track_json --locked` |
| C25 | skeleton, after C24, before C16 | Add the event with its triggers | R-018 | `crates/types/src/event.rs`, `crates/types/tests/event_form.rs` | `crates/types/src/track.rs#TrackId`, `crates/types/src/zone.rs`, `crates/types/src/geometry.rs#NormBox`, `crates/types/src/ids.rs#EventId` | `docs/reference/digest/cards/intrusion-rules.md` | `cargo test -p yw-types --test event_form --locked` |

| Changed row | Change |
| --- | --- |
| C16 | Uses: add `crates/types/src/track.rs` |
| C17 | Files: add `crates/types/src/topic.rs`. Uses: `event.rs` and `zone.rs` in place of `event.rs#EventKind` |
| K24 | Uses: add `crates/types/src/problem.rs` |
| M11, D17 | Uses: `unix.rs#FrameWriter`, `unix.rs#FrameReader` in place of `ring.rs#Ring` |
| V11, H50 | Uses: add `clock.rs#Clock` |
| M10 | Uses: add `clock.rs#Clock`, `registry.rs#Registry`, `decode.rs#StreamSource`, `unix.rs#FrameWriter` |
| D15 | Uses: add `clock.rs#Clock`, `registry.rs#Registry`, `infer.rs#ModelArtifact`, `unix.rs#FrameReader` |
| E13 | Uses: add `clock.rs#Clock`, `zone.rs#Zone` |
| R03 | Uses: add `crates/rules/src/tracker/mod.rs` |
| R29 | Uses: add `crates/types/src/msg.rs` |
| C05, R05, B04, Q10, D13, R21, U07, X06, H43, H14 | As in the two tables of "all chains" |

- C23 to C25 are separate steps, because `STEP_MAX` is 600. A change of `zone.rs` cannot go into C12. No other step changes its place.
- Sizes, probable and high: C23 380 and 440; C24 450 and 525; C25 540 and 630; C17 505 and 590. C25 is not divided, because its high value is not more than 5% above the limit (G-E16).
- `chains.sh --check --strict` passes with these changes: 144 chains, 456 steps, critical path 162 (159 before). In this test C24 and C25 had R-024 and R-037 in place of the new R-017 and R-018. The script then finds no Uses file without an earlier writer.

### New and changed requirements

| ID | Requirement or change | Acceptance check |
| --- | --- | --- |
| R-015 | G-G1 to G-G5 | With `read_json`, for a mode in a field: `null` gives `missing_field`; `true`, `[]`, `{}` and 7 give `invalid_type`; an empty text gives `unknown_value`; `{"mode":}` and `1e999` give `invalid_json`. `mode` two times gives `invalid_type` with `mode` in `fields[]`. The label `"P"` as the full text gives a `detail` with no line and no column. A `Problem` that is printed and read is equal |
| R-017 (new) | A track, its ID and its head points must have one JSON form | `018f0000-0000-7000-8000-000000000001_1766000000000000` prints and reads the same; -5 as the number is read; no `_`, no number, and 9223372036854775808 give `invalid_id`. A track prints exactly `track`, `box`, `label`, `score`. A head with only a nose prints the four other points as `null` |
| R-018 (new) | An event must have its ID and camera from its track, one trigger at least, and each kind one time | No trigger, two triggers `approach`, triggers in the wrong time order, an `end` before a trigger, and 101 path points each give `invalid_event`. An open event prints `"end":null`. Two tracks with the numbers n and n+1 give different event IDs |
| R-020 | G-G16 | A box with the label `car` at the place of a person gets a new track |
| R-024 | G-G12, G-G15 | Two persons in one frame at time t get the numbers t and t+1, in the order of `detections[]` |
| R-039 | Sentences above | Each sentence of the table; 1.5 s gives "1 second" |
| R-246 | Region of a track stays 2 s | A region is there 1.9 s after the last message with the track, and not after 2.1 s |
| R-330 | In place of the present text | The event answer has `path[]` and `triggers[]`; each trigger has `kind`, `at`, `zone`, `score` and `reason` |
| R-006, R-007, R-016 | G-G9, G-G10 | A name with U+2028 is accepted. A fence with no `inward` and one point gives the error for `inward` |

### Tests and measurements

| Subject | Result |
| --- | --- |
| G-G1 to G-G4, G-G8 | With the code of 7fc7eef and the new reader, all tests of `yw-types` pass, also those of C20. All cases of R-015 above were tested |
| R-017, R-018, messages | A prototype prints and reads the three messages. An unknown field is ignored. A bad value in a message gives its own code. An event with 100 path points has 8.8 KB |
| Base tables | SQLite: an older or an equal revision changes nothing; the list pages have no gap and no repeat at equal times |
| Frame bus | On a Mac: a file descriptor over a Unix socket gives the same memory after the name is removed |

Not tested: the tables on PostgreSQL, the frame bus on Linux and between containers, and the Rust interfaces of K23 to H50.

### Documents to change

| File | Items |
| --- | --- |
| `standards.md` | New ST-67: JSON input is read with `yw_types::problem::read_json`. Enforcement: review, a diff adds `serde_json::from_` outside `problem.rs` and tests |
| `architecture.md` | Types table (`TrackId`, `EventId`, `Mode`, `Problem`; new `Track`, `Head`, `ZoneRef`, `Event`); messages; list answer; database columns; frame bus; table of Rust interfaces; D-7 and D-8; range of decision IDs |
| `requirements.md` | Rows above; Defaults (empty input, error text, names); codes of JSON errors with their limits; Edge cases R-006, R-007, R-015 to R-018, R-024, R-039, R-330 |
| `guardrails.md` | T3 and G-17 |
| `plan.md` | Rows above; notes on C05, C07, C15 to C25, S08, S11, S23, S26, S27, R24 to R30, M05 and W33; After of two chains; waves |

## Revision 8: gaps found in the message and event steps of skeleton (2026-12-29)

D18 is a decision of the user. The architect made the choices G-H1 to G-H18. D0 to D17, A1 to A46 and the code of all committed steps do not change. "Tested" means a scratch program with the code of f4017ac and the uncommitted `msg.rs` of C27, now deleted.

### Decided by the user

| ID | Question | Answer | Effect |
| --- | --- | --- | --- |
| D18 (2026-12-29) | Default branch of GitHub | "change the default to main. dev is for development and main for production" | `main` stays the default branch of GitHub and is for production. `dev` is for development. Only the user merges `dev` into `main`. The pipeline lands on `dev`: `DEFAULT_BRANCH=dev` in `.devteam/config` stays, and "default branch" in the text of the pipeline means `dev`. Closes G-G20. |

### Decisions

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-H1 | C27 blocked by ST-57 | The test file of C27 is `crates/types/tests/messages.rs`, and its Proof has `--test messages`. C16, C17 and C07 add to this file. There is no `envelope.rs`. No guardrail changes. | C27 is the first step with code in `msg.rs`. The sizes of C16 and C17 do not change, because `step.sh` counts changed lines only. | Row C27 |
| G-H2 | C27 `schema` | A reader refuses each `schema` other than 1 with `unknown_value` (422), and `detail` says "`schema` must be 1". Below 0 or above 4294967295 gives `out_of_range`; text or a fraction gives `invalid_type`; absent or `null` gives `missing_field`. The error text starts with `unknown_value: `, so `problem.rs` does not change. | A new number means that an old reader cannot read the message. Tested. | R-003; C27 |
| G-H3 | C27 Rust form | `Message<T>` has private fields. `Message::new(at, device, body)` sets `schema` to 1. Read methods: `schema()`, `at()`, `device()`, `body()`. | This is the present code of C27. | Types and messages; C27 |
| G-H4 | C27 field with the name of the envelope | No body has a field `schema`, `at` or `device` at its top level. Below the top level these names are permitted. Each step that adds a message has a test that prints it and reads it again. | Such a body prints the name two times, and the reader gives `invalid_type`, so that test finds it. Tested. No topic in the table has such a field, so C07 needs no change. | Messages; C16, C17, C07 |
| G-H5 | C27 topic of an `invalid_json` fault | `Received` has `topic()`, `payload()` and `read::<T>()`. `read()` gives the `Problem` of `read_json` with no change. No step puts the topic into the `Problem`. The service that reads the message counts it and logs the code with `topic()`. | The receiver has both values. | Edge case R-003; K24 |
| G-H6 | C23 reading a `Problem` | The reader accepts each code that is not empty. `title` does not have to agree with the code, and the text that was read stays. `status` is a whole number from 0 to 65535. A type with no code gives `invalid_type`. C23 stays. | `title` and `status` in the body are only information; the status of the HTTP answer counts. Tested. | R-015 |
| G-H7 | C23 code in a log line | `Client` (K06) uses a `Problem` only when its code has 1 to 64 characters of `a-z`, `0-9` and `_`. Else it reports the HTTP status only, as in G-G8. When the body and the answer have different statuses, the status of the answer counts. | Text of another program must not go into a log with no check. K06 can do it and `problem.rs` stays. | K06 |
| G-H8 | C24 | `_+5`, `_05` and `_-0` as the number of a `TrackId` give `invalid_id`. C24 stays. | One track has one text. | R-017 |
| G-H9 | C25 parts that do not agree | `id` or `camera_id` that does not agree with `track`, or `start` that is not the time of the first trigger, gives `invalid_event` (422). An absent `id`, `camera_id`, `start`, `triggers` or `path` gives `missing_field` (400). An absent `end` is an open event. C25 stays. | Tested. | R-018 |
| G-H10 | C25 times | Two triggers can have the same time, and also two path points. The code does not compare the path with `end`, with the triggers or with the start of the track, so such an event is accepted. | The engine makes these values. A check at the reader finds no user fault. | R-018, with a limit |
| G-H11 | C25 `revision` | A whole number from 1 to 4294967295. 0 gives `invalid_event`; -1 and 4294967296 give `out_of_range`. | Tested. | R-018 |
| G-H12 | C25 fault in a part | A bad part gives its own code, for example `out_of_range` for a score and `invalid_id` for a track. `invalid_event` is only for parts that are good alone and do not agree. | Same rule as in R-015. Tested. | R-018, `Event` table |
| G-H13 | C25 `reason` | Only the empty text counts as missing. A text of spaces only is accepted, except where a row removes the spaces (R-016). The limit of 1,000 characters is for text that a user or another program sends to the API. It does not apply to `reason`. | The platform writes the reason from the fixed sentences of R-039. | Defaults (empty input, sizes) |
| G-H14 | R-329, S23 | Table `events` gets the column `images_deleted_us`, `BIGINT` or null. `save_event` never changes it. | A landed migration never changes (ST-15), so S23 must have it. | Columns of `0001_base.sql`; S23, S25 |
| G-H15 | R-328, R-329 answer | The answers of `/events` and `/events/{id}` have the fields of `Event` and also `saved_at`, `mark` and `images_deleted_at`, each `null` when not set. The two times are `Instant`. `mark` is `correct` or `false_alert`; the last mark wins. A second save or a second delete does not change its time. | `Event` stays as committed. H53 does not have these fields; H14 adds them, and the test of H53 permits more fields. | R-328, R-329; C06, S08, H14, H15 |
| G-H16 | Found for G-H15 | C06 writes `EventMark` in `label.rs`. S08 writes in `saves.rs` also `mark_images_deleted(event, at)` and `user_state(event)`, which gives `{saved_at, mark, images_deleted_at}`. H14 calls `user_state` for each event of the page (200 at most). H15 sets the time only after all files are gone. | No step wrote or read these values. ST-17 permits no built SQL text, so one query for a list of IDs is not simple. | C06, S08, H14, H15 |
| G-H17 | Z18, D18: T3 before a release | The tag `build-<n>` also starts the job `t3` of `ci.yml`, on the tagged commit of `dev`. The integrator pushes this tag already (G-G19). For a new test of `dev` in the same build step, and always on the newest commit of `dev` before a release, the integrator pushes `build-<n>-<k>`. It writes each failed T3 test into the gaps file, and gives the user the T3 result before the user merges `dev` into `main`. | A tag uses the workflow file of its own commit, so `main` needs no file. The user does nothing. It adds no branch and no second workflow. | "Limit of T3", G-17, G-27, G-28, G-30, G-31, G-35; one integrator commit |
| G-H18 | Z18, D18: after the first merge | The workflow file comes to `main` with the first merge. Then the schedule tests `main` each day, not `dev`, and a manual run can select a branch. The tags `build-*` continue to test `dev`. | GitHub starts a schedule only on the default branch. | "Limit of T3" |

### Forms for the next steps

A tester of C16 to K25 did not find these forms in the documents.

| Step | Form |
| --- | --- |
| C16, C17 | `DetectionsMessage`, `TracksMessage` and `EventMessage` are the bodies `T` of `Message<T>`. Their fields are public and have the names of the topic table. There is no constructor, because `EventMessage` has nine fields. There is no check between fields |
| C16 | `full_frame` is `true` or `false`: the model ran on the full frame. `Frame` (K26) has the same type |
| C17 | An element of `tracks[]` is `ZonedTrack {track: Track, zones: Vec<ZoneRef>}`. In JSON the fields of `Track` and `zones` are in one object. Tested |
| C17 | `kinds[]` has the order of the triggers. `end` is `null` for an open event. `reason` is `Event::reason()` |
| C28 | `Topic` has `FromStr`. Only the printed form is read: an ID in another form, another prefix or an unknown name gives `TopicError::UnknownTopic` with the code `unknown_topic` |
| C28 | `TopicFilter` has the variant names of `Topic` with no ID. `accepts(&Topic)` tells if a topic agrees. `Display` gives the text with `+`. It is not read from text |
| K23 | `Clock` is `Clone`, and the copies have one time. `now()` gives an `Instant`. `monotonic()` gives a `std::time::Duration` from the start of the clock, 0 for a new set clock. `sleep(Duration)` is async |
| K23 | `advance(Duration)` moves `now()` and `monotonic()` and ends each sleep whose time has come. It does nothing on a system clock |
| K23 | `new_uuid(&Clock)` gives a `Uuid`. Its time is `now()` in milliseconds, and a time before 1970 counts as 0. Two IDs of one time are different. The crate `uuid` makes the random part, because `crypto.rs` comes only with K10; ST-41 gets this exception |
| K24 | `Bus` is `Clone`. `publish`, `subscribe` and `next` are async, so K03 can keep the same tests for MQTT. `publish` and `subscribe` give a `Result` with `BusError` |
| K24 | `next()` gives `Option<Received>`: `None` when all copies of the `Bus` are gone and no message waits. Each subscription gets each message that its filter accepts, in the order of `publish`. A message with no subscriber is no error |
| K24 | A test of a bad message reads a good message as another body: this gives `missing_field`, and `topic()` stays correct. K03 has the tests for text that is not JSON, for an empty payload and for the limit of 1 MiB, on both kinds of bus |
| K25 | Only a topic with `retained()` is kept, the last message for each topic. A new subscription gets the kept messages that its filter accepts before each new message, in the order of the topic text. `Received` does not show that a message was kept |

### Check of the required tests

A script compared each of the 90 lines of `tools/archtest/required-tests.toml` with the Files of all steps in the order of the chains. Each step that writes a source must have the named test in its Files, or an earlier step must have it. Files of `guardrails` steps did not count, because these made empty files only.

| Result | Steps |
| --- | --- |
| Test file absent | C27 only |
| Test file absent after G-H1 | none |

The other steps that re-plan 2 divided have no fault: K31 with K28, K32 with K29, A33 with A30, R31 with R24, S28 with S22, S23 with S29, D19 with D16, H53 with H55, C17 with C28.

### Plan rows

| Changed row | Change |
| --- | --- |
| C27 | Files: `crates/types/tests/messages.rs` in place of `crates/types/tests/envelope.rs`. Proof: `cargo test -p yw-types --test messages --locked` |
| K24 | Uses: `crates/types/src/problem.rs#read_json` in place of `crates/types/src/problem.rs`; add `crates/types/src/ids.rs#DeviceId`, `crates/types/src/time.rs#Instant` |
| S08 | Uses: add `crates/types/src/label.rs#EventMark` |
| H14 | Uses: add `crates/store/src/saves.rs#user_state` |
| H15 | Uses: add `crates/store/src/saves.rs#mark_images_deleted` |

- `chains.sh --check --strict` passes with these five rows: 144 chains, 467 steps, critical path 173, as before.
- No step is added, removed or moved. This is a revision of the design, not a re-plan of `skeleton`.
- Sizes: C27 about 300 lines (257 now). S23 and S25 get one or two lines more. The other steps of `skeleton` get no new subject.

### Integrator commit on `dev`, before the tag `build-1`

| File | Change |
| --- | --- |
| `.github/workflows/ci.yml` | `on.push` gets `tags: ['build-*']` |
| `.github/workflows/ci.yml`, job `t1` | `if: github.event_name != 'schedule' && github.ref_type == 'branch'`, because `release.yml` runs T1 for a tag |
| `.github/workflows/ci.yml`, job `t3` | The condition gets `\|\| github.ref_type == 'tag'` |
| `.github/workflows/ci.yml`, comment at the top | `t3`: scheduled on `main`, and for each tag `build-*` |

The jobs `t2` and `steps` do not change: their conditions are false for these tags. `actionlint` passes with the three changes. The run with a tag is not tested; `build-1` is the first one.

### New and changed requirements

| ID | Requirement or change | Acceptance check |
| --- | --- | --- |
| R-003 | G-H2, G-H4 | Also: `schema` 0 and 2 give `unknown_value` with status 422; 4294967296 gives `out_of_range`; `"1"` gives `invalid_type`; absent and `null` give `missing_field`. Each message prints each field name one time and reads back equal |
| R-015 | G-H6 | Also: a `Problem` with another `title` than that of its code is read with no change; `status` 65536 gives `out_of_range`; a type with no code gives `invalid_type` |
| R-017 | G-H8 | Also: `_+5`, `_05` and `_-0` give `invalid_id` |
| R-018 | G-H9 to G-H12 | Also: another `id`, `camera_id` or `start` gives `invalid_event`; each of these absent, or `path` absent, gives `missing_field`; equal times are accepted; `revision` 0 gives `invalid_event` and 4294967296 gives `out_of_range`; a score of 2 in a trigger gives `out_of_range` |
| R-328 | G-H15 | Save sets `saved_at`; a second save does not change it. `mark` is `correct` or `false_alert`, and the last one wins. An event with no action has `null` in the three fields |
| R-329 | G-H15 | After the call no image, clip, vector or label image of the event exists; the event entry stays, with the time in `images_deleted_at`. When a file cannot be deleted, `images_deleted_at` stays `null` |

### Documents to change

| File | Items |
| --- | --- |
| `standards.md` | ST-41: exception for the random part of a version 7 ID, which the crate `uuid` makes in `crates/kit/src/ids.rs` |
| `architecture.md` | `Problem` and `Event` rows; `Message` form and the three reserved names; messages of the pipeline with `ZonedTrack`; `Topic` and `TopicFilter`; Rust interfaces of `Clock`, `new_uuid`, `Bus` and `Received`; column `images_deleted_us`; answer fields of `/events`; range of decision IDs |
| `requirements.md` | Rows above; Defaults (empty input, sizes); Edge cases R-003 (the topic is beside the fault), R-015, R-017, R-018, R-328 and R-329; limit of R-018 for the path |
| `guardrails.md` | Section "Limit of T3" with the text below; in G-17 the sentence about the job `t3`; T3 trigger "each tag `build-*`, and the schedule on `main`" |
| `plan.md` | Rows above; notes on C06, C16, C17, C27, C28, K06, K23 to K25, S08, S23, S25, H14 and H15; the integrator commit before `build-1`; the open point of `api-events` goes |

Text for "Limit of T3" in `guardrails.md`:

> `main` is the default branch of GitHub and is for production; `dev` is for development (D18). GitHub starts a schedule or a manual run only when `main` has the workflow file. `main` gets it with the first merge of `dev` by the user. Until then only the tags `build-*` start T3. They test the tagged commit of `dev`. The integrator pushes `build-<n>` after each build step, and `build-<n>-<k>` on the newest commit of `dev` before a release. After the first merge the schedule tests `main` each day, not `dev`, and the tags continue to test `dev`. This applies to G-27, G-28, G-30 and G-35. G-29 and G-31 need a device or a cluster and are run by hand. No step waits for T3. A job on GitHub stops after 6 hours: when T3 needs more, the integrator divides it into one job for each part of `ci/scheduled.sh`.

## Revision 9: gaps found in the clock step, and lint conflicts of the next steps of skeleton (2026-12-30)

The architect made the choices G-I1 to G-I15. D0 to D18, A1 to A46, the rows of `guardrails` and the code of all committed steps do not change. No check changes. "Tested" means a scratch copy of 07494a7 with the uncommitted code of K23, checked with Clippy or the archtest.

### Decisions

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-I1 | K23 blocked by ST-51 | `Clock::sleep` gets the name `Clock::wait`. A test in `crates/` or `services/` has no name `sleep` outside a `t3_` function, also not for a local variable. | The archtest refuses each token `sleep`. Tested: after the change in `clock.rs` and its test, the archtest and the tests of `yw-kit` pass. | `Clock` row; K23 |
| G-I2 | K23 range, parts, first poll | The present code is the rule. The forms are below. | Tested. | `Clock` row, Defaults (Clock); K23 |
| G-I3 | K23 `new_uuid` | Two limits are accepted. From about the year 10889 the ID has only the low 48 bits of the milliseconds; the version stays 7. The crate `uuid` panics when the system gives no random bytes. No test is necessary for them. | The first is tested; the second was read in `uuid` 1.30.0. | `new_uuid` row; K23 |
| G-I4 | C17 revision 0 | The reader of `EventMessage` accepts `revision` from 0 to 4294967295. Only `Event` refuses 0. C17 stays. | The message has no check between fields and no range of its own. The engine makes the value from an `Event`. | Messages of the pipeline |
| G-I5 | C17 copy of `read_reason` | The copy in `msg.rs` is accepted. A third use makes one shared `pub(crate)` function. | No later step of `skeleton` has the two files. The tests of C17 cover the empty reason. | Plan note |
| G-I6 | G-29 | G-29 is run by hand, with a record. No job uses a self-hosted runner. | `ci.yml` forbids it, because the repository is public (D14). The text "Limit of T3" is correct already. | G-29 |
| G-I7 | K26, K32, A20, A32: many fields | `Frame`, `FrameHeader`, `ModelArtifact` and `AdapterReport` have public fields and no constructor with all fields. | Clippy refuses more than 7 arguments, each `bool` argument, and the private field `frame_time` in `Frame`. Tested with `Frame`: private fields fail, public fields pass. | Rust interfaces; K26, K32, A20, A32 |
| G-I8 | All steps: `bool` argument | No function has a `bool` argument, also not a private one. A flag is a public field or an enum. A struct has 3 `bool` fields at most; `AdapterReport` has 3 already. | `max-fn-params-bools = 0` applies to private functions too. Tested. | Plan note |
| G-I9 | K24, K25: async with no await | `Bus` keeps its list of subscribers in a `tokio::sync::Mutex`, and `publish` and `subscribe` await its lock. | Clippy refuses an `async fn` with no `await` (`unused_async`). Tested with `publish`, `subscribe` and `next`. | `Bus` row; K24, K25 |
| G-I10 | K29 `next()` | `FrameReader::next(&self)` is async. `FrameWriter::send(&self, &Frame)` also takes `&self`. | Clippy refuses a public `next(&mut self)` that is not async (`should_implement_trait`). `&self` works in the `Arc` of G-I11. `next` is tested; `send` is not. | `FrameWriter` row; K29 |
| G-I11 | V11, M10, D15, E13, H50: `start(parts)` | `start(parts: Parts)` puts the parts into an `Arc`. The function in a module is `start(&Arc<Parts>, &mut JoinSet<()>)`. | Clippy refuses `parts` by value when the function does not consume it. Tested with V11. | `start(parts)` row; these five steps |
| G-I12 | M10, D15: pure modules | A pure module of `standards.md` gets no `start` function. In these two services: `level`, `regions`, `rate`, `tamper`, `group`, `share`. | `JoinSet` is from `tokio`, and the archtest `pure` refuses it there (ST-21). Tested with `level.rs`. | D-42; M10, D15 |
| G-I13 | S28 helper | `crates/store/tests/common/mod.rs` has one public function, and each test file that has `mod common;` calls it. All else in the file is private and used by it. | Each test file is its own program, and an unused function fails as `dead_code`. Tested. | D-59; S28 |
| G-I14 | F01, R22, D19: `f64` to `f32`, fraction to pixel | One small private function limits the value and converts it. Only this function has `#[expect(clippy::<lint>, reason = "...")]`. The index exceptions in "Exceptions" of `standards.md` use the same form. | Clippy refuses the plain cast. ST-07 permits a named rounding function. Tested. | Plan note; F01, R22, D19 |
| G-I15 | K31, A22, K29, K32, S27 | K31 makes the name of the shared memory from the process ID and a counter. `Registry` has `Default`. K29, K32 and S27 read JSON with `read_json`. | ST-41 refuses a random name; Clippy refuses `new()` with no `Default`; ST-67. Only `Default` is tested. | K31, A22; Uses of K29, K32, S27 |

### Forms for K23

| Item | Form |
| --- | --- |
| `wait(Duration)` | Async. The time counts from the first poll, not from the call: an `advance` before the first poll does not count. `wait` of zero ends at the first poll |
| `wait` on the system clock | Needs a tokio runtime with a timer; with no runtime it panics |
| `advance` past the range | No panic. `now()` stays at the last `Instant`, and `monotonic()` stops at `Duration::MAX`. Then each `wait` ends at its first poll |
| `advance` with a part below 1 microsecond | The part is kept and adds up. `monotonic()` shows it. `now()` shows whole microseconds, rounded down |
| Test of a service that waits | Move the clock in small steps with `tokio::task::yield_now()` between them, because one large step can come before the first poll. Not tested |

### New and changed requirements

No requirement row is new. The row "Clock" of Defaults gets the first four forms above. K23 proves them:

| Case | Expected result |
| --- | --- |
| `advance(Duration::MAX)` two times, from a start of 0, -5, the first and the last `Instant` | `now()` is the last `Instant`; `monotonic()` is `Duration::MAX`; a `wait(Duration::MAX)` is ready at its first poll |
| `advance` of 700 ns, four times | `now()` moves by 0, 1, 2 and 2 microseconds in total; `monotonic()` is 2,800 ns |
| `wait(1 s)` is made, then `advance(1 s)`, then the first poll | Pending; ready after one more `advance(1 s)` |
| `wait(Duration::ZERO)` | Ready at the first poll |

### Where the method is named

| Place | Action |
| --- | --- |
| `architecture.md`, `Clock` row | Change |
| `crates/kit/src/clock.rs`, `crates/kit/tests/clock.rs` | K23 changes the method, its comment, the calls and the local variable `sleep` |
| `decisions.md`, revisions 7 and 8 | Stay as history; this revision wins |
| ST-51, G-12, `edges.rs`, and the fake `sleep` of Z53 | Stay: they name the real sleep |

### Plan rows

| Changed row | Change |
| --- | --- |
| K29, K32, S27 | Uses: add `crates/types/src/problem.rs#read_json` |

- No step is added, removed or moved. The row of K23 does not change.
- `chains.sh --check --strict` was not run with these three rows. Run it before the commit of `plan.md`.

### Check of K24 to X16

| Result | Steps |
| --- | --- |
| Conflict found and corrected above | K24, K25, K26, K29, K31, K32, A20, A22, A32, F01, R22, S28, V11, M10, D15, D19, E13, H50 |
| Trial code passed ESLint and `tsc` | W31 with a sample of the types; W33 with `vi.stubGlobal("fetch", ...)`. A page test cannot use the name `fetch` directly |
| Only the stated form was read against the rules, no conflict found | A21, A23, A24, R03, R29, R30, S24, S26, S27, V12, M11, D17 |
| Not examined: no Rust form in the documents, or not reached | K27, K28, K30, A25 to A31, A33, F02, R23 to R28, R31, S22, S23, S25, S29, D16, E14 to E16, H51 to H53, H55, W32, X15, X16 |

The steps of the last row go to the gaps file. Each of their testers applies G-I1, G-I8 and G-I14.

### Documents to change

| File | Items |
| --- | --- |
| `standards.md` | none |
| `architecture.md` | Rows `Clock`, `new_uuid`, `Bus`, `Frame`, `FrameWriter` and `FrameReader`, `ModelArtifact`, `start(parts)`; `FrameHeader`; `AdapterReport`; `Registry`; `revision` of `EventMessage`; D-42 (no `start` in a pure module); D-59 (one public function); range of decision IDs |
| `requirements.md` | Defaults, row "Clock" |
| `guardrails.md` | G-29, text only: "`tests/system/run.sh` by hand, with a record. No job runs on a self-hosted runner, because the repository is public (D14)" |
| `plan.md` | Rows above; notes on K23 to K26, K29, K31, K32, A20, A22, A32, F01, R22, S28, V11, M10, D15, D19, E13 and H50; note of G-I5; note of G-I8 for all steps |

## Revision 10: the frame bus (2026-12-30)

The architect made the choices G-J1 to G-J14. D0 to D18, A1 to A46, the rows of `guardrails` and the code of all committed steps do not change. No check changes. "Tested" means a prototype on a scratch copy of 8a72c3d on a Mac: Clippy with `-D warnings`, rustfmt, the archtest, `cargo deny check licenses bans sources`, and the tests of K26 with two tests of the free of a slot. The prototype was not compiled or run on Linux.

### Decisions

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-J1 | K26 type of `pixels` | `Frame.pixels` is `bytes::Bytes`. A new frame owns its bytes (`Vec<u8>` with `.into()`, or `collect()`). A received frame is made with `Bytes::from_owner`; the owner frees the slot when the last copy is dropped. | An own type needs `Deref`, `FromIterator`, `From<Vec<u8>>`, `Clone`, `PartialEq` and `Debug`, and `frame.rs` must know the shared memory. Tested. | `Frame` row; K26, K28, K29 |
| G-J2 | K26 dependency | `crates/framebus/Cargo.toml` gets `bytes = "1.9"`. `Cargo.lock` gets one line; the version 1.12.2 is there already. No other crate needs `bytes` to make or read a frame. | `from_owner` is in 1.9 and later. The licence is MIT. Tested: `deny.toml` and the archtest accept it. | K26 |
| G-J3 | R-136 "frame 10 at the next read" | The reader asks for each frame. The writer sends a header only as the answer. A frame that waits is not held, so a newer frame of its camera replaces it. | If the writer sends each header at once, the first three frames hold the slots and the reader gets an old frame. Tested with 10 frames: frame 10, `dropped()` is 9. | Frame bus; K28, K29 |
| G-J4 | K29, K30 messages of the reader | The reader sends `"next"` or `{"free":{"camera":"<id>","handle":2}}`. Each has the length of 4 bytes, as a header has. This replaces `{camera, handle}`. | Two messages need two names. Tested. | Frame bus; K29 |
| G-J5 | K28, K29 memory of a slot | Each slot has its own shared memory. The writer sends the file descriptor with each header, not only with the first one of a camera. A frame of another length gets a new memory for its slot. | A change of the size then needs no version of the ring: a held slot is never replaced. A new reader needs no special case. Tested with a change of the size. | Frame bus; K28, K29, K31 |
| G-J6 | K27 rule, full ring | A new frame replaces the waiting frame of its camera. If none waits, it gets the lowest slot that no reader holds. If a reader holds all three, the new frame is dropped, `dropped()` rises by 1, and `send` gives `Ok`. | S1-R209. Only the waiting frame can be old, so it is always "the oldest one that no consumer holds". Tested. | Frame bus; K27 |
| G-J7 | K26 names | The format is the enum `PixelFormat` with `Rgb24`, `Nv12`, `Device`. `handle` has the type `SlotId(pub u8)`, a plain number in JSON. `FrameHeader` comes with K26. | ST-23. Tested with the test file of K26, which does not change. | `FrameHeader`; K26 |
| G-J8 | K28 size above 7680 x 4320 | K28 refuses it in `Ring::write`, and so in `send`, with `out_of_range`. `width` is from 1 to 7680 and `height` from 1 to 4320. K29 makes the same check on each received header. | The two limits are inclusive (Defaults). The refusal by `send` is tested. | R-136 edge row; K28, K29 |
| G-J9 | Error codes | One type `FrameError` in `frame.rs`, in the table below. K28 makes it; K32 adds two variants. | The callers do the same for each: report the code, then connect again or skip the frame. | Rust interfaces; K28, K32 |
| G-J10 | `format` `device` | The Unix transport refuses `device` with `unsupported_format`. A later chain that shares device memory changes this. | The shared memory cannot hold such pixels. | Frame bus; K28 |
| G-J11 | K30 lost reader | When a connection ends, the writer first frees the slots of that reader and then closes the connection. A `free` for a slot that this reader does not hold is ignored. | A test can read to the end of the connection and then knows that the slots are free, with no sleep (ST-51). Tested: with no free, the test fails. | Frame bus; K30 |
| G-J12 | Held frame after its reader is dropped | The connection stays open until the reader and all its frames are dropped. | If it closed before, the writer could change pixels that are still read. | K29 |
| G-J13 | K24 `BusError` | The present code is the rule: one variant `Json`, with the text "the message cannot be written as JSON" and no `code()`. `subscribe` keeps its `Result`. K03 adds the variants of MQTT, and `code()` if a caller needs it. | `Json` is a fault of the program and does not come from input. The subscribe of MQTT can fail. | `Bus` row; K24, K03 |
| G-J14 | K24 memory of a subscription | Accepted: the local bus has no limit. It is for tests and for the pipeline test in one process (D-3), which end. K03 sets the limit of a subscription of the MQTT bus. | A limit drops messages, and the local bus drops none. | `Bus` row; K24, K03 |

### Forms

**K26, `frame.rs`**

| Item | Form |
| --- | --- |
| `PixelFormat` | Enum `Rgb24`, `Nv12`, `Device`; JSON `rgb24`, `nv12`, `device`. `Copy` |
| `SlotId` | `SlotId(pub u8)`, from 0 to 2. `Copy`. The reader of a header does not refuse 3 or more |
| `Frame` | `{camera: CameraId, frame_time: Instant, width: u32, height: u32, format: PixelFormat, regions: Vec<NormBox>, full_frame: bool, pixels: Bytes}`. `Clone`, `Debug`, `PartialEq`. A clone does not copy the pixels. No log prints a `Frame` |
| `FrameHeader` | The same fields without `pixels`, and `seq: u64`, `handle: SlotId`. `Clone`, `Debug`, `PartialEq`, `Serialize`, `Deserialize` |

**K27, `ring.rs`**: `Slots` is for one camera and has `Default`.

| Function | Result |
| --- | --- |
| `target(&self) -> Option<SlotId>` | The slot that the next frame gets (G-J6). `None`: a reader holds all three |
| `put(&mut self) -> Option<SlotId>` | A new frame waits in the slot of `target()`. `dropped()` rises by 1 when it replaces a waiting frame, and when the result is `None` |
| `take(&mut self) -> Option<SlotId>` | Gives the waiting frame to a reader, which then holds the slot. `None`: no frame waits |
| `free(&mut self, SlotId)` | The slot is free. No effect for a slot that is not held, for 3 or more, and the second time |
| `dropped(&self) -> u64` | The frames that no reader got |

**K31, `ring.rs`**: `SharedMemory`.

| Function | Result |
| --- | --- |
| `new(length: usize) -> io::Result<Self>` | Name `/yw-<process ID>-<counter>`, only for the owner, removed before the function returns. A name that exists: the next number. On Linux `fallocate` reserves the bytes, so a full `/dev/shm` gives an error and does not stop the process. Not tested on Linux |
| `bytes_mut(&mut self) -> &mut [u8]` | Exactly `length` bytes, all 0 at first |
| `file(&self) -> Arc<OwnedFd>` | The file descriptor |
| `open(file: &OwnedFd, length: usize) -> io::Result<Mmap>` | Reads only. `length` above the size of the area gives the kind `UnexpectedEof`. The system can round the size up to a full page, so a test uses one that is much larger |

**K28, `ring.rs`**: `Ring` has the frames of all cameras and has `Default`.

| Function | Result |
| --- | --- |
| `write(&mut self, &Frame) -> Result<(), FrameError>` | Checks the size, the format and the number of bytes, in this order. Then it copies the pixels to the slot. `Ok` also for a full ring. An error changes nothing: the waiting frame, `seq` and `dropped()` stay |
| `take(&mut self) -> Option<(FrameHeader, Arc<OwnedFd>)>` | The waiting frame of the camera that waits longest. A camera keeps its place when a newer frame replaces its waiting frame |
| `free(&mut self, CameraId, SlotId)` | As `Slots::free`. An unknown camera has no effect |
| `dropped(&self) -> u64` | The sum of all cameras |
| `PixelFormat::bytes(self, width: u32, height: u32) -> Result<usize, FrameError>` in `frame.rs` | `rgb24`: width x height x 3. `nv12`: width x height + 2 x (width / 2, rounded up) x (height / 2, rounded up). `device`: `UnsupportedFormat` |

- `seq` starts at 1 for each camera and rises by 1 for each frame that passes the checks, also for a dropped one. The reader can see a gap.
- The memory of a camera stays until the writer is dropped. This limit is accepted.

**Errors**: `FrameError` has `code(&self) -> &str`. Each text but that of `Refused` starts with `<code>: `.

| Variant | Code | Step |
| --- | --- | --- |
| `OutOfRange` | `out_of_range` | K28 |
| `InvalidPixels` (number of bytes) | `invalid_pixels` | K28 |
| `UnsupportedFormat` | `unsupported_format` | K28 |
| `Io(io::Error)` | `io_error` | K28 |
| `HeaderTooLarge` | `header_too_large` | K32 |
| `Refused(Problem)` | the code of the `Problem` | K32 |

**K32, `frame.rs`**

| Function | Result |
| --- | --- |
| `write_message<T: Serialize>(&T) -> Result<Vec<u8>, FrameError>` | The length of 4 bytes, big-endian, then the JSON. More than 65,536 bytes of JSON: `HeaderTooLarge` |
| `take_message<T: DeserializeOwned>(&mut Vec<u8>) -> Result<Option<T>, FrameError>` | Removes the first message from the bytes. `Ok(None)`: not all of it is there, and the bytes stay. A length of 65,537 or more gives `HeaderTooLarge` when only its 4 bytes are there. A length of 0 gives `Refused` with `invalid_json`. The bytes after the message stay |

**K29, `unix.rs`**

| Function | Result |
| --- | --- |
| `FrameWriter::bind(&Path) -> Result<Self, FrameError>` | Not async, but needs a tokio runtime; with no runtime it panics. An old socket file is replaced. Another kind of file gives `Io` and stays |
| `FrameWriter::send(&self, &Frame) -> Result<(), FrameError>` | Not async, does not wait for a reader. With no reader the frame waits |
| `FrameWriter::dropped(&self) -> u64` | As `Ring::dropped` |
| `FrameReader::connect(&Path)`, async, `Result<Self, FrameError>` | No socket: `Io`. It does not try again |
| `FrameReader::next(&self)`, async, `Result<Frame, FrameError>` | Waits with no busy loop. The writer is gone: `Io`. After an error the caller drops the reader and connects again; what a second `next` gives is not defined |

- A `next` that is dropped before its frame came loses nothing: the next call gives that frame. It can then be older than the newest one. This limit is accepted.
- More than one reader can connect. Each frame goes to one reader.
- When the `FrameWriter` is dropped, its connections close. Frames that a reader has stay readable.
- A bad message from a reader closes its connection. The writer and the other readers go on.

**K30, `unix.rs`**: no new public item. Each connection keeps the list of the slots that its reader holds (G-J11).

**For the testers of K29 and K30**

| Case | How a test sees it with no sleep |
| --- | --- |
| A dropped frame frees its slot | Drop the frame, send a frame of a second camera, call `next()`. Its answer proves that the free had its effect, because the messages of one reader stay in order |
| A lost reader | Use a plain `UnixStream`: write the 4 bytes of the length (6) and `"next"`, and read the header. Repeat for three frames. Then call `shutdown()` and read until the end. After that the slots are free |
| No frame waits | `tokio::select!` with `biased;`, first `reader.next()`, then `std::future::ready(())` |
| Identity of a frame | `Frame` has no `seq`; use `frame_time` or the pixels |

A helper outside a `#[test]` function has no `unwrap` (ST-03). No function has a `bool` argument (G-I8).

### New and changed requirements

No requirement row is new. The edge row of R-136 and R-137 changes: "size above 7680 x 4320 refused with `out_of_range`"; "all slots held: the new frame is dropped and counted"; "a dropped frame or a lost reader frees its slots". The codes `invalid_pixels`, `unsupported_format`, `header_too_large` and `io_error` are defined in the R-136 row (G-G6).

| Step | Case | Expected result |
| --- | --- | --- |
| K27 | `put` 10 times, then `take` | One slot is given; `dropped()` is 9 |
| K27 | `put` and `take` three times, then `put` | Slots 0, 1, 2; then `None`, and `dropped()` is 1. After `free(SlotId(1))`, `put` gives 1 |
| K28 | 7680 x 4320 and 7681 x 4320; width 0; `rgb24` 2 x 1 with 5 bytes | Accepted; `out_of_range`; `out_of_range`; `invalid_pixels` |
| K28 | Camera A, camera B, then A again; `take` two times | The newer frame of A, then B |
| K28 | A frame of another size while the reader holds an old one | The old pixels do not change |
| K29 | A clone of `pixels` stays after its frame is dropped | The slot stays held until the clone is dropped |
| K30 | A reader that holds three slots is lost, then one frame is sent | `dropped()` does not rise, and a new reader gets that frame |

### Plan rows

| Row | Files | Uses |
| --- | --- | --- |
| K26 | add `crates/framebus/Cargo.toml`, `Cargo.lock` | add `crates/types/src/geometry.rs#NormBox`, `crates/types/src/problem.rs#read_json` |
| K27 | no change | `crates/framebus/src/frame.rs#SlotId` in place of `crates/types/src/ids.rs#CameraId` |
| K28 | add `crates/framebus/src/frame.rs` | `crates/types/src/ids.rs#CameraId`, `crates/types/src/time.rs#Instant` in place of `crates/framebus/src/frame.rs#Frame` |
| K32 | no change | add `crates/types/src/problem.rs#Problem` |
| K29 | no change | `crates/framebus/src/frame.rs#take_message`, `crates/framebus/src/ring.rs#Ring`, `crates/types/src/ids.rs#CameraId` in place of the present list |
| K30 | remove `crates/framebus/src/ring.rs` | `crates/framebus/src/ring.rs#Ring`, `crates/framebus/src/frame.rs#Frame` in place of the present list |

- The row of K31 does not change. No step is added, removed or moved.
- `chains.sh --check --strict` passes with these rows.
- `unix.rs` of the prototype has 295 lines with K30 and with few comments. K29 has space for about 300 lines of tests below `STEP_MAX` (600).
- K14 can use `write_message`, `take_message`, `Ring::take` and `SharedMemory::open` with no change to `ring.rs`. K14 was not examined.

### Not tested

| Item | Where it is checked |
| --- | --- |
| Linux: `fallocate`, `/dev/shm`, the file descriptor between two containers | The CI run of K31 and K29 for the first two; the containers only in `deploy-compose` |
| `nv12`, a header above 4 KiB, a second reader at the same time, `bind` on a file that is not a socket | K28, K29 |

### Documents to change

| File | Items |
| --- | --- |
| `standards.md` | none |
| `architecture.md` | "Frame bus": rows `FrameHeader`, `format` and Rule; the list "Frame bus on Linux" (G-J3 to G-J6, G-J11). Rust interfaces: rows `Frame`, `FrameWriter` and `FrameReader`, `Bus`; new rows `Slots`, `SharedMemory`, `Ring`, `FrameError`, `write_message` and `take_message`. Range of decision IDs |
| `requirements.md` | R-136: the four codes; edge row of R-136 and R-137 |
| `guardrails.md` | none |
| `plan.md` | Rows above; notes on K24, K26 to K32 and K03 (G-J14) |

## Revision 11: adapters, tracker and rules of the skeleton (2026-12-30)

The architect made the choices G-K1 to G-K22. D0 to D18, A1 to A46, the rows of `guardrails` and the rows of the committed steps C08 to K30 do not change. No check changes. "Tested" means a prototype on a scratch copy of 78e8e77 on a Mac: Clippy with `-D warnings`, rustfmt, the archtest and trial tests. The prototype was not compiled or run on Linux.

### Decisions

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-K1 | A32 families and formats | `ModelFamily` and `NumberFormat` are enums in `crates/types/src/model.rs`. The new step C29 makes them. | `yw-types` needs them for the manifest and the device report, and cannot depend on the adapter crate. Tested. | Rust interfaces; C29, A32, C05, C06 |
| G-K2 | A32 report | `AdapterReport` has the fields below and no `Serialize`. `measured_dps` is `Option<f64>`; the name gives the unit. C05 defines the message type. | The saved tests of A32 compile and pass with no change. Tested. | `AdapterReport`; A32 |
| G-K3 | A32 errors | `AdapterError` has four variants with the codes and texts below. | Tested. | `AdapterError`; A32 |
| G-K4 | A20 `run` | An adapter writes `run_tensor`. `run` is a provided function: an empty group gives an empty list and no model run; an output with a wrong first dimension gives `Failed`. | R-014 then holds for each adapter with one code. Tested with the CPU adapter. | Adapter traits; A20, A27 |
| G-K5 | A21 `open` | `open` does not wait for the first frame. `next_frame` blocks. After an error or the end, each call gives `Ok(None)`. | A camera that is away must not stop the caller at `open`. Tested. | Adapter traits; A21, A30 |
| G-K6 | A22 selection | `Registry` keeps the order of adding. The caller takes the first adapter that has the family and the format. The next one is the fall back of D07. The caller adds the CPU last. | R-101 with no vendor name. Tested with the CPU adapter only. | `Registry`; A22, D07 |
| G-K7 | A23, A24 absent library | `register` adds only what is there and logs a warning for an absent library. | A device without a library must still start. | A23, A24, A27 |
| G-K8 | A25 load | One library for each process. The path and the environment stay in a static `Mutex`. The same path gives the same environment. Another path after a good load gives `Unavailable`. A failed load can be tried again. | ONNX Runtime permits one environment for each process, and the crate `ort` ignores a second path silently. Tested in one process, also with 8 threads. | A25 |
| G-K9 | A25 reason of a fault | `Unavailable` has no text. The log has one `warn` line with the path and the reason. | The caller does the same for each reason. | A25 |
| G-K10 | A27 text of a refused model | `what` is a fixed text. The log has the text of ONNX Runtime. | That text has the full path of the file. | A27 |
| G-K11 | A28 clock | The speed uses `std::time::Instant`, not `Clock`. This is an exception to the row Clock of Defaults. | No decision depends on it, and the adapter does not depend on `yw-kit`. Tested. | Defaults; A28 |
| G-K12 | A26 formats | The CPU reports `fp32` only. A step that proves another format adds it. | A report must not promise a format that no test proves. | A26 |
| G-K13 | A30, A31 times | The time of a frame is `start` plus the time in the stream, and at least 1 microsecond after the last frame. For an address, `start` is the time of `open`, so the times are early by the connect time. X06 measures this, and a decision comes before `livetest-stack`. | FFmpeg gives no wall-clock time. The clip is tested. | A30, A31, X06 |
| G-K14 | D-10 with R-028 | The time and the fall count from the start of the movement to now: 1.5 s or more, and 0.1 box heights or more. | At 1.5 s this is the text of D-10. A slow person who does not stop gives a late trigger and not none. Tested. | R-028; R27 |
| G-K15 | R28 stop | A stop is the time with no new nearest distance, from the last nearer frame to the last frame that is not nearer. At 0.5 s or more the 1.5 s start again. A step back counts until the person is nearer than before. Changed by G-M1. | The result then differs by one frame interval at most (R-035). Tested at 5, 15 and 30 frames per second. | R-029; R28 |
| G-K16 | R26 distance | The distance uses parts of the image width and height, divided by the box height. | No document gives the shape of the image to the rules. This limit is accepted: a distance along x is not equal to one along y. | R26 |
| G-K17 | R27 types | `Moment` and `Hit` are in `engine.rs`, and R27 makes them. | R27 and R28 need them before R29. Tested. | R27, R29 |
| G-K18 | K27, ST-37 | The motion service (M11) logs a rise of `dropped()`, once a minute at most, with the count and the reason "the reader is slower than the camera". | A log line for each frame would be a flood. The service has `tracing`. | Frame bus; M11 |
| G-K19 | K29, K30, ST-37 | The new step K33 logs the other faults of the frame bus. A reader that closes its connection is no fault. | Tested: a bad message and an ignored free give one line each; a normal end gives none. The other frame bus tests pass. | Frame bus; K33 |
| G-K20 | K30 `dropped()` | The code stays: a frame whose header could not be sent is not counted. K33 changes the text to "frames that the ring replaced or refused". | The committed test expects 0. The log has the fault. | Frame bus; K33 |
| G-K21 | K28, K29, K31, K32 | The present code is the rule, see "Frame bus" below. | Nothing speaks against it. | Frame bus |
| G-K22 | K14, U02 | Notes at the two chains, see "Notes of later chains". | No step before these chains needs them. | `plan.md`; K14, U02 |

### Forms

**C29, `crates/types/src/model.rs`**

| Item | Form |
| --- | --- |
| `ModelFamily` | Enum `Yolo26`, `Rfdetr`, `Yolox`; JSON `yolo26`, `rfdetr`, `yolox` |
| `NumberFormat` | Enum `Fp32`, `Fp16`, `Int8`; JSON `fp32`, `fp16`, `int8` |
| Traits of both | `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `Serialize`, `Deserialize`, `ToSchema` |

C06 adds the families of the other models. C05 and C07: a family that an old program does not know must not make it refuse the full report.

**A32, `report.rs`**

`AdapterReport`: `{id: String, device: String, free_memory_bytes: u64, families: Vec<ModelFamily>, formats: Vec<NumberFormat>, measured_dps: Option<f64>, can_train: bool, experimental: bool, shares_frames: bool}`. Public fields, no constructor. `Clone`, `Debug`, `PartialEq`.

`AdapterError`: `Clone`, `Debug`, `PartialEq`, `Eq`, `thiserror::Error`, and `code(&self) -> &'static str`.

| Variant | Code | Text |
| --- | --- | --- |
| `Unavailable` | `unavailable` | "unavailable: the device, its library or its program is not there" |
| `Unsupported { what: String }` | `unsupported` | "unsupported: {what}". A repeat gives the same error |
| `OutOfMemory` | `out_of_memory` | "out_of_memory: the device has too little free memory" |
| `Failed { detail: String }` | `failed` | "failed: {detail}". `detail` has no address and no content of a file |

**A20, `infer.rs`**

| Item | Form |
| --- | --- |
| `ModelArtifact` | `{id: ModelId, file: PathBuf, family: ModelFamily, width: u32, height: u32, outputs: Vec<String>, labels: Vec<Label>, score_low: Score}`. Public fields. `Clone`, `Debug`, `PartialEq` |
| `TensorBatch::new(&[Tensor]) -> Result<Self, AdapterError>` | Images of the shape (C, H, W). Another number of dimensions, or unequal shapes: `Unsupported`. No image: the shape (0) |
| `len()`, `is_empty()`, `tensor() -> &Tensor` | The number of images; no image; the tensor (N, C, H, W) |
| `From<TensorError> for AdapterError` | `Failed` with the text of the error |
| `InferenceAdapter` | `report(&self) -> AdapterReport`; `load(&self, &ModelArtifact) -> Result<Box<dyn LoadedModel>, AdapterError>` |
| `LoadedModel` | `run_tensor(&mut self, images: &Tensor) -> Result<Vec<Tensor>, AdapterError>`, which each adapter writes; `run(&mut self, &TensorBatch) -> Result<Vec<Tensor>, AdapterError>`, provided (G-K4) |

**A21, `decode.rs`**

| Item | Form |
| --- | --- |
| `StreamSource` | `Url(Secret<String>)`, `File(PathBuf)`. `Clone`, `Debug`. `Debug` does not show the address |
| `FrameSpec` | `{camera: CameraId, start: Instant, width: u32, height: u32, format: PixelFormat}`. `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq` |
| `DecodeAdapter` | `report(&self)`; `open(&self, &StreamSource, &FrameSpec) -> Result<Box<dyn FrameSource>, AdapterError>` (G-K5) |
| `FrameSource` | `next_frame(&mut self) -> Result<Option<Frame>, AdapterError>`. `Ok(None)`: the end |

`Box<dyn LoadedModel>` and `Box<dyn FrameSource>` have no `Debug`. A test uses `.err()` or `.ok()` before `unwrap()`.

**A22, `registry.rs`**: `Registry` has `Default`.

| Function | Result |
| --- | --- |
| `add_inference(&mut self, Arc<dyn InferenceAdapter>)`, `add_decode(&mut self, Arc<dyn DecodeAdapter>)` | Adds at the end |
| `inference(&self, ModelFamily, NumberFormat) -> impl Iterator<Item = &Arc<dyn InferenceAdapter>>` | Each adapter whose report has both, in the order of adding. It reads the reports at each call, so a service calls it at a load, not for each frame |
| `decoders(&self) -> impl Iterator<Item = &Arc<dyn DecodeAdapter>>` | Each decoder, in the order of adding |

**A23, A24**: `pub fn register(registry: &mut Registry)` in `lib.rs`. It calls `infer::register` and `decode::register`, which are `pub(crate)` and empty at first. The test adds a fake adapter, calls `register`, and asserts that the fake one is still the first. It must not assert an empty registry, because A27 and A30 fill it.

**A25, `sys.rs`**

| Function | Result |
| --- | --- |
| `default_library() -> PathBuf` | `ORT_DYLIB_PATH`; if it is empty or absent, `libonnxruntime.so` or `libonnxruntime.dylib` |
| `load(library: &Path) -> Result<ort::environment::Environment, AdapterError>` | G-K8, G-K9. An absent file and a file that is not a library give `Unavailable`. Telemetry is off. No other call of `ort` comes before a good load, because it panics |

The test cases are: an absent path, a file that is not a library, the good path, a bad path after the good one, the good path again. They have the same result in each order. An absent program of `ci/tools.lock` fails the test (ST-59).

**A26, `report.rs` and `sys.rs`**

| Function | Result |
| --- | --- |
| `report(measured_dps: Option<f64>) -> AdapterReport` | `id` "cpu"; `device` "<processor type> CPU", for example "aarch64 CPU"; the three families; `[Fp32]`; `can_train` false; `experimental` true; `shares_frames` false |
| `sys::free_memory() -> u64` | Linux: `MemAvailable` of `/proc/meminfo`, times 1024. Mac: free, inactive and speculative pages of `/usr/bin/vm_stat`, times the page size. 0 when the system does not tell it. The two readers of text are private and have tests in `sys.rs` |

The decode adapter uses `report(None)`.

**A27, `infer.rs`**

| Case | Result |
| --- | --- |
| `CpuInference::new(library: &Path) -> Result<Self, AdapterError>` | As `sys::load` |
| `load`, threads | The number of cores minus 1, at least 1 (R-273) |
| `load`, absent file | `Failed`, "the model file is not there" |
| `load`, damaged file | `Unsupported`, "the file is not a model that ONNX Runtime can use" |
| `load`, more than one input, or an input or named output that is absent or not `fp32` | `Unsupported` |
| Too little memory in `load` or `run` | `OutOfMemory`. ONNX Runtime has no code for it; the adapter looks for the texts "bad_alloc" and "Failed to allocate memory". No test |
| `run`, a shape that the model refuses | `Failed` |
| Outputs | By name, in the order of `artifact.outputs` |

The fixture model `two_outputs.onnx` (224 bytes) has the input `images` (n, 3, h, w) and the outputs `mean` (n) and `double` (n, 3, h, w). A test asks for `["double", "mean"]` and gets this order.

**A28**: `report::speed(images: usize, time: Duration) -> Option<f64>`; `None` for a time of 0; 10 images in 100 ms give 100. `CpuInference::report()` has the speed of the last run of all its models. An empty group does not change it.

**A29**: `bright_block.onnx` (1118 bytes) has one output `output` (n, 300, 6). Row 0 is `[left, top, right, bottom, 0.9, 0]` in pixels of the model input, around all pixels whose three channels are above 0.7. With no such pixel its score is 0. The other rows are 0. Both models use opset 17 and IR version 8. A `README.md` in `tests/fixtures/models/` gives the recipe; the generator itself is not in the repository.

**A33, `decode.rs`**: `arguments(source: &StreamSource, spec: &FrameSpec) -> Result<Vec<OsString>, AdapterError>`. It starts no program. No log shows its result, because an address can have a password.

| Part | Arguments |
| --- | --- |
| Start | `-nostdin -hide_banner -nostats` |
| Address only | `-rtsp_transport tcp -timeout 5000000` (microseconds, start value) |
| Input | `-i <address>` or `-i file:<path>` |
| Image | `-map 0:v:0 -vf scale=<w>:<h>,settb=AVTB,showinfo=checksum=0 -fps_mode passthrough` |
| Output | `-pix_fmt rgb24` or `nv12`, then `-f rawvideo pipe:1` |

An address that does not start with `rtsp://` and the format `Device` give `Unsupported`. The image is stretched to the size, so values from 0 to 1 stay correct.

**A30, `decode.rs`**

| Case | Result |
| --- | --- |
| `CpuDecode::new(ffmpeg: PathBuf)` | `const`. `register` uses the name `ffmpeg`, which the system looks for in `PATH` |
| `open`, absent program | `Unavailable` |
| `open`, a size or format that `PixelFormat::bytes` refuses | `Unsupported` |
| End with exit status 0 and no part of a frame | `Ok(None)` |
| Another exit status, or a part of a frame | `Failed`, "FFmpeg stopped with <status>". Never the text of FFmpeg (ST-30). An absent clip gives this at `next_frame`, not at `open` |
| Drop | Stops FFmpeg and waits for its end |

- A thread reads the log of FFmpeg to its end. If nobody reads it, FFmpeg stops.
- The frame has `full_frame` true and an empty `regions`.
- In A30 the time of a frame is `start`. The test of A30 must not assert a time.
- Fixture clip: `tests/fixtures/clips/block.mp4`, 3182 bytes, 320 x 180, 10 frames per second, 30 frames, H.264. A white block of 32 x 64 moves to the right by 6 pixels in each frame. It was made with `ffmpeg -f lavfi -i "color=black:s=320x180:r=10:d=3" -f lavfi -i "color=white:s=32x64:r=10:d=3" -filter_complex "[0][1]overlay=x='20+n*6':y=60:shortest=1" -frames:v 30 -c:v libx264 -bf 2 -pix_fmt yuv420p block.mp4`.

**A31, `decode.rs`**: the time in the stream comes from the text `pts:` of each `showinfo` line, in microseconds. A frame with no time (`NOPTS`), or with a time that is not later, gets the last time plus 1 microsecond. No frame is dropped. With `start` 5 the clip gives 5, 100005, 200005 and so on. The computation is a private pure function with its test in `decode.rs`: for `start` 1000, the times 0, 0, none, 40000, -5, 80000 give 1000, 1001, 1002, 41000, 41001, 81000.

**F01, `letterbox.rs`**

| Item | Form |
| --- | --- |
| `ImageSize`, `Pads` | `{width: u32, height: u32}`; `{left, top, right, bottom: u32}`. `Copy` |
| `Letterbox::new(image: ImageSize, input: ImageSize) -> Result<Self, LetterboxError>` | A side of 0 or above 7680: `OutOfRange`. A small image is made larger. `Copy` |
| `scale(self) -> f64`, `pads(self) -> Pads` | An odd rest gives 1 pixel more at the right and below |
| `input(self, rgb24: &[u8]) -> Result<Tensor, LetterboxError>` | (3, H, W), values from 0 to 1, bilinear; the filled part is 114/255 (start value). A wrong number of bytes: `InvalidPixels` |
| `to_image(self, [f32; 4]) -> Option<NormBox>` | Pixels of the model input to a box of the image, cut at its edges. `None`: no area is left, or a value is not finite |
| `LetterboxError` | `OutOfRange`: `out_of_range`, "out_of_range: each side must have from 1 to 7680 pixels". `InvalidPixels`: `invalid_pixels`, "invalid_pixels: the number of bytes must be width x height x 3". `code(self)` |

**F02, `yolo26.rs`**: `decode(output: &Tensor, images: &[Letterbox], labels: &[Label], score_low: Score) -> Result<Vec<Decoded>, DecodeError>`, with one `Decoded {detections: Vec<Detection>, removed: u32}` for each image.

| Case | Result |
| --- | --- |
| The shape is not (number of `images`, 0 to 300, 6) | `UnsupportedLayout`, code `unsupported_layout`, "unsupported_layout: the shape of the output does not agree with the layout" |
| Order of a row | As A29. A test image confirms it at import (D-20) |
| A score below `score_low` | Removed, not counted. `score_low` itself is kept |
| NaN; a score above 1; a class that is not whole or not in `labels`; no area in the image | Removed and counted |
| Order | From the highest score; equal scores keep the order of the rows |

**R22, `tracker/kalman.rs`**: `Motion::new(at: Instant, bounds: NormBox)`; `predict(&self, at: Instant) -> Option<NormBox>`; `update(&mut self, at: Instant, bounds: NormBox)`. Four filters with constant speed: centre x, centre y, width, height. `predict` changes nothing. It cuts the box at the image edges and gives `None` when no area is left. An earlier time counts as the last time. Start values, in box heights: place error 0.05; speed error of a new track 2.0 for each second; change of the speed 0.5 for each second. Test: at 0.1 image widths per second, with frames each 67 ms and each 200 ms, the prediction is correct within 0.005 after 6 frames.

**R23, `tracker/assign.rs`**

| Function | Result |
| --- | --- |
| `overlap(NormBox, NormBox) -> f64` | The IoU, from 0 to 1 |
| `assign(overlaps: &[Vec<f64>], lowest: f64) -> Vec<Option<usize>>` | One row for each track, from the oldest; one value for each detection. The largest sum of overlaps (S8-R09, Hungarian algorithm). A value below `lowest` is no match; `lowest` itself is one. Equal solutions: the older track gets the match. No row: an empty list |

`assign` needs `#[expect(clippy::indexing_slicing, reason = "...")]`. The prototype agrees with a search of all orders for 300 matrices.

**R31, `tracker/mod.rs`**: `Seen {track: Track, start: Instant, full: NormBox}`, public fields, `Clone`, `Debug`, `PartialEq`. `Numbers::new(CameraId)`; `give(&mut self, at: Instant) -> TrackId`: the time in microseconds, or the last number plus 1 when that is higher. The times 5, 5, 6, 20 give 5, 6, 7, 20.

**R24, R25, `tracker/byte.rs`**: `Tracker::new(CameraId)`; `update(&mut self, at: Instant, &[Detection]) -> Option<Vec<Seen>>`.

- `None`: the frame is not later than the last one and is ignored.
- The result has only the tracks that this frame shows, from the oldest to the newest.
- A detection matches only a track with the same label. The caller of `assign` gives 0 for another label.
- A track with no match for more than 2 s is removed. Exactly 2 s: it stays.
- R24 uses only scores above 0.6. R25 adds a second round with 0.1 to 0.6 for the tracks that are left.
- The tests of R24 must not assert the result of a low score, because R25 changes it.
- A test of a new ID after 2 s uses a place that is more than 1 box height away, because R06 later finds a near person again (R-023).

**R03, `feet.rs` and `zones.rs`**: `feet(&Seen) -> Option<Feet>` with `Feet {point: NormPoint, estimated: bool}`; `None` cannot occur for a valid box. `estimated` is true when `full` is not the box of the track. `zones_at(NormPoint, &[Zone]) -> Vec<&Zone>` is in the order of the IDs; an edge is inside, with a tolerance of 1e-6; a fence is never in the list. R03 also writes the `pub(crate)` function `distance(NormPoint, &Zone) -> f64`, which `zones_at` and R26 use.

**R26, `approach.rs`**: `door_distance(feet: NormPoint, height: f64, door: &Zone) -> f64`: 0 in the door area, else the distance to its nearest edge divided by `height`, the box height above 0.

**R27, R28, `engine.rs` and `approach.rs`**

| Item | Form |
| --- | --- |
| `Moment<'a>` | `{at: Instant, seen: &'a Seen, feet: Feet, head: Option<&'a Head>, zones: &'a [Zone]}`, public fields. `height(&self) -> f64` |
| `Hit` | `{track: TrackId, kind: EventKind, entry: Instant, at: Instant, zone: ZoneRef, score: Score}`, public fields. `entry` is the entry into the zone |
| `Approach` | `Default`. `update(&mut self, &Moment) -> Option<Hit>`: `Some` in each frame in which the rule is true. The state is for one person |

- Of two approach areas at the feet, the one with the nearest door counts. A change of the area, or no area, starts again.
- R27: each frame that is not nearer starts the 1.5 s again. R28 permits a stop below 0.5 s (G-K15). The tests of R27 must not assert a stop.
- A path of 0.1 image heights per second with a box height of 0.3 gives a hit at 1.6, 1.533 and 1.5 s with 5, 15 and 30 frames per second. With a stop of 0.4 s the times are the same. With a stop of 0.6 s from 0.8 s they are 3.0, 2.933 and 2.9 s.

**R29, R30, `engine.rs`**

| Item | Form |
| --- | --- |
| `RuleEngine::new(camera: CameraId, zones: Vec<Zone>)` | Zones of another camera are not used |
| `update(&mut self, &DetectionsMessage) -> Option<Update>` | `None` as in `Tracker::update` |
| `apply(&mut self, at: Instant, &[Seen], &[Head]) -> Update` | The rule stage. R17 calls it with saved tracks |
| `Update` | `{tracks: Vec<ZonedTrack>, hits: Vec<Hit>}`; R30 adds `events: Vec<Event>`. Public fields, `Default` |
| `Fence`, `Peek` | `Default`, with the same `update` as `Approach`; they give `None` until their chains. No `#[expect]` is needed |

- `tracks` has each label. Only the label `person` goes to the rules. Each kind gives one hit for each track (D-7).
- The state of a person goes 30 s after the last frame.
- An event of R30 has revision 1, no end, one trigger, and the path up to now. A point of the path comes each 0.2 s (start value). At 100 points every second point goes, and the time between points doubles.
- `reason::approach(Seconds) -> String` has the time from `entry` to `at`, rounded down as in R-039. A person who stands in the area for 26 s and then approaches gives "27 seconds".

### Frame bus (G-K18 to G-K21)

K33, one `warn` line for each fault, with the code and never with the content of a message:

| Fault | Line |
| --- | --- |
| A connection ends with an error, but not because the reader closed it | One line |
| A reader cannot connect | One line for a row of errors, until a reader connects |
| A `free` for a slot that the reader does not hold | One line; the connection stays open |

The present code is the rule for these cases:

| Step | Rule |
| --- | --- |
| K28 | No test fills the shared memory. The limit is accepted; the result was seen one time in Docker |
| K29 | `send` refuses a header above 65,536 bytes with `header_too_large` before the frame gets a slot. A handle above 2, or a header with no file descriptor, gives `io_error` at the reader. After an error of accept, the writer tries again at the next `send` |
| K31 | A length of 0 is not part of the interface. No test uses it |
| K32 | `write_message` gives `Io` for a value with no JSON form. After `HeaderTooLarge` or `Refused` the bytes stay, and the caller closes the connection |

### New and changed requirements

No row is new.

| Row | Change |
| --- | --- |
| R-028 | Source: add G-K14. Check: add "a slower path gives its trigger when the fall reaches 0.1 box heights" |
| R-029 | Source: add G-K15. Check: add "exactly 0.5 s starts again" |
| R-080, edge row | "a small image is made larger; a wrong number of bytes: `invalid_pixels`" |
| R-100 | Source: add G-K2, G-K3. The codes `unavailable`, `unsupported`, `out_of_memory` and `failed` are defined here (G-G6) |
| R-103 | Source: add G-K8, G-K10. Check: add "an absent library gives `Unavailable`, and a second call with the good path works" |
| R-104 | Check: add "an absent program gives `Unavailable`; an absent clip gives `Failed`, and then `Ok(None)`" |
| R-105 | Source: add G-K13. Check: add "a frame with no time, or an equal time, gets the last time plus 1 microsecond" |
| R-136 | Source: add G-K19. Check: add "a bad message of a reader gives one log line with the code and without its content" |
| Defaults, Clock | Exception: the speed of a model run in an adapter (G-K11) |

### Plan rows

New rows in `skeleton`: K33 directly after K30, then C29, then A32.

```
| K33 | skeleton | Log the faults of the frame bus | R-136 | crates/framebus/src/unix.rs, crates/framebus/src/ring.rs, crates/framebus/Cargo.toml, Cargo.lock, crates/framebus/tests/faults_log.rs | crates/framebus/src/frame.rs#FrameError | docs/reference/digest/cards/video-to-alert-pipeline.md | `cargo test -p yw-framebus --test faults_log --locked` |
| C29 | skeleton | Add the names of the model families with the number formats | R-100 | crates/types/src/model.rs, crates/types/tests/model_names.rs | - | docs/reference/digest/cards/hardware-adapters.md | `cargo test -p yw-types --test model_names --locked` |
```

`crates/framebus/Cargo.toml` gets `tracing = "0.1"` and, for tests, `tracing-subscriber = "0.3"`. Both are in `Cargo.lock` already. `cargo deny check licenses bans sources` passes. In `ring.rs` only the text of `dropped()` changes.

"Add" keeps the present list. A name with no path is in the file named before it.

| Row | Change |
| --- | --- |
| A32 | Uses: `crates/types/src/model.rs#ModelFamily`, `#NumberFormat` in place of `-` |
| A20 | Uses: add `crates/types/src/model.rs#ModelFamily`, `crates/types/src/tensor.rs#TensorError`, `crates/types/src/ids.rs#ModelId`, `crates/types/src/detection.rs#Label`, `#Score` |
| A21 | Uses: add `crates/framebus/src/frame.rs#PixelFormat`, `crates/adapter-api/src/report.rs#AdapterError`, `crates/types/src/secret.rs#Secret`, `crates/types/src/ids.rs#CameraId`, `crates/types/src/time.rs#Instant`. Files stay; `Cargo.toml` gets `yw-framebus.workspace = true` |
| A22, A26 | Uses: add `crates/types/src/model.rs#ModelFamily`, `#NumberFormat` |
| A23, A24 | Uses: add `crates/adapter-api/src/infer.rs#InferenceAdapter` |
| A27 | Uses: add `crates/adapter-api/src/infer.rs#ModelArtifact`, `crates/adapters/cpu/src/sys.rs#load`, `crates/adapters/cpu/src/report.rs#report` |
| A28 | Uses: add `crates/adapter-api/src/infer.rs#InferenceAdapter` |
| A29 | Uses: add `crates/adapter-api/src/infer.rs#ModelArtifact` |
| A33 | Uses: add `crates/framebus/src/frame.rs#PixelFormat` |
| A30 | Uses: add `crates/framebus/src/frame.rs#PixelFormat`, `crates/adapters/cpu/src/report.rs#report` |
| A31 | Reqs: `R-104, R-105` |
| F02 | Uses: add `crates/types/src/detection.rs#Score`, `crates/types/src/tensor.rs#Tensor` |
| R31 | Uses: add `crates/types/src/track.rs#Track`, `crates/types/src/ids.rs#CameraId` |
| R24 | Uses: `crates/rules/src/tracker/kalman.rs#Motion` in place of the file; add `crates/rules/src/tracker/assign.rs#overlap` |
| R03 | Uses: `crates/rules/src/tracker/mod.rs#Seen` in place of the file |
| R26 | Uses: `crates/rules/src/zones.rs`, `crates/types/src/geometry.rs#NormPoint` in place of `crates/rules/src/feet.rs#feet` |
| R27 | Files: add `crates/rules/src/engine.rs`. Uses: add `crates/rules/src/feet.rs#Feet`, `crates/rules/src/tracker/mod.rs#Seen`, `crates/types/src/track.rs#Head`, `crates/types/src/zone.rs#ZoneRef`, `crates/types/src/event.rs#EventKind` |
| R28 | Uses: `crates/rules/src/engine.rs#Moment`, `crates/rules/src/tracker/mod.rs#Seen` in place of the present list |
| R29 | Uses: add `crates/rules/src/feet.rs#feet`, `crates/rules/src/zones.rs#zones_at`, `crates/types/src/msg.rs#ZonedTrack` |
| R30 | Uses: add `crates/types/src/event.rs#Trigger`, `#PathPoint` |

- The rows of A25, F01, R22, R23 and R25 do not change.
- `chains.sh --check --strict` passes with these rows: 144 chains, 469 steps, 90 in `skeleton`.
- Lints: the prototype of each form passes Clippy and the archtest. The casts are in small private functions with `#[expect]` (G-I14). No function has a `bool` argument (G-I8). `Option<Option<T>>` is refused by Clippy.

Sizes: lines of the prototype for each step, without tests. The division of a file between its steps is an estimate. No step needs a division.

| Step | Lines | Step | Lines | Step | Lines |
| --- | --- | --- | --- | --- | --- |
| C29 | 31 | A28 | 20 | R31 | 48 |
| A32 | 61 | A33 | 50 | R24 | 125 |
| A20 | 116 | A30 | 140 | R25 | 10 |
| A21 | 52 | A31 | 50 | R03 | 70 |
| A22 | 42 | F01 | 196 | R26 | 10 |
| A25 | 50 | F02 | 94 | R27 | 130 |
| A26 | 75 | R22 | 140 | R28 | 10 |
| A27 | 135 | R23 | 101 | R29 | 150 |
| K33 | 30 | A23, A24 | 10 for each crate | R30 | 90 |

F01 is the largest one: up to 400 lines of tests keep it below `STEP_MAX` (600).

### Notes of later chains

| Chain | Note |
| --- | --- |
| `framebus-tcp` (K14) | The messages `next` and `free` are the same. The pixels follow the header on the connection, in place of the file descriptor; their number comes from `PixelFormat::bytes`. The slot is held until the last copy of the pixels is dropped, so the tests of R-137 are the same. Not tested |
| `deploy-compose` (U02) | The motion container gets `shm_size: 2gb` (start value). 128 cameras at 1280 x 720 need about 1.06 GB. It is a limit, not a reservation |
| `livetest-stack` (X06) | Decide before the chain starts how the times of a live stream get the connect time (G-K13) |
| `detection-models` (D07) | The fall back is the next adapter of `Registry::inference` |

### Not tested

- Each form on Linux: the load of the `.so`, `/proc/meminfo`, FFmpeg.
- A real RTSP stream. FFmpeg accepted the arguments, and a refused connection gave `Failed` without the address in the text.
- `OutOfMemory`, a full shared memory, and the log line after an error of accept.
- The fixed text of G-K10. The prototype gave the text of ONNX Runtime.
- `Registry` with two fake adapters, and the `register` functions of the eight other adapters.
- The log of M11.
- The start values of R22 with the video of a real camera.

The parts were tested together one time: the clip, the scaling to 160 x 160, `bright_block.onnx` and the decoder gave one correct box for each of the 30 frames.

### Documents to change

| File | Change |
| --- | --- |
| `standards.md` | No change |
| `architecture.md` | "Frame bus": G-K18 to G-K21. "Adapter traits": the code block with `run_tensor`, the text of `TensorBatch`, `AdapterReport`, `AdapterError` and `Registry`. "Rust interfaces of `skeleton`": the forms of C29, A20 to A33, F01, F02, R22 to R31 and R03; the row `StreamSource` has `Url(Secret<String>)`; the row `RuleEngine` has `apply`; the row `Seen` names R31. D-10: add "counted from the start of the movement (G-K14)" |
| `requirements.md` | The rows of "New and changed requirements" |
| `guardrails.md` | No change |
| `plan.md` | The two new rows, the changed rows, the notes for testers of the forms above, the notes of later chains, and the output of `chains.sh` under Waves |

## Revision 12: exact forms from the store to the pipeline test (2026-12-30)

The architect made the choices G-L1 to G-L24. D0 to D18, A1 to A46 and the forms of Revision 11 for F01, F02, R22 to R30 and R03 do not change. No committed code changes and no step is new. "Tested" means a prototype on a scratch copy of 621f285 on a Mac: Clippy with `-D warnings`, rustfmt, the archtest and trial tests. In the prototype the clip `block.mp4` gives one event in `GET /events`.

### Decisions

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-L1 | S22 database library | `Db` holds a `sqlx::AnyPool`. `crates/store/Cargo.toml` gets the feature `any`. `Cargo.lock` does not change. | One SQL text then serves SQLite and PostgreSQL. Tested on both. | Rust interfaces; S22 |
| G-L2 | S22, S23, S29 errors | `StoreError` has four variants with the codes below. | Tested. | Rust interfaces; S22, S23, S29, S27 |
| G-L3 | S23 two starts at one time | For SQLite, one connection runs the migrations in a transaction that starts with `BEGIN IMMEDIATE`. The journal mode stays the default. PostgreSQL has its own lock. | SQLite has no lock for migrations. The mode WAL gave "database is locked" with two starts. Tested with 8 threads. | S23 |
| G-L4 | S24 to S26 division | S24 saves only a new event. S25 adds the update. S27 reads one event and the open events. S26 adds the filters. | Each step then has one behaviour. | S24, S27, S25, S26 |
| G-L5 | D15 `Parts` | The detection service gets the path of the socket, not a `FrameReader`. It connects again after 1, 2, 4, 8, then 10 s. | After an error a reader must be made again (G-J9). | Fields of `Parts`; D15, D17 |
| G-L6 | H50 start | `start(&Arc<Parts>)` and `router(&Arc<Parts>)`. This differs from `start(parts: Parts)` of the other services. | The tasks and the routes use the same parts. | `start` of a service; H50 |
| G-L7 | E15 order of save and message | One task takes the events from an unbounded queue, saves each until the store has it, then sends its message. Changed by G-Q4: the queue has a limit and a stop. | The rules must not wait for the store, and the order stays. Tested. | E15, E16 |
| G-L8 | V12 addresses | Only `rtsp://`, `rtsps://` and `onvif://` are accepted. `${` in an address becomes `%24{`. All listeners are on 127.0.0.1. Changed by G-P11: `srtp` has an empty `listen`. | go2rtc also reads addresses that start a program, and puts variables of the system in place of `${NAME}`. The second was seen with go2rtc 1.11.0. | R-180; V12 |
| G-L9 | A33 password | FFmpeg gets only the address of go2rtc, `rtsp://<go2rtc host>:8554/{camera}_low`, which has no password. The camera address goes only into the go2rtc settings. | An argument is visible in the process list. | R-104; M12, V02, X06 |
| G-L10 | G-K13 connect time | M11 logs the delay of the first frame. X06 decides by a rule: at most 1.0 s passes; more fails the test, and a replan adds a step. The limit is a start value. | X06 is the only step of its chain, so the rule must exist before it. | R-621; M11, X06 |
| G-L11 | A31 jump of the stream time | The motion service opens a camera again when the delay of a frame differs by more than 5 s (start value) from the delay of the first frame. That frame is not sent. | This ends the row of 1-microsecond steps, and also corrects a camera clock that drifts. Tested with a jump. | R-240; M11 |
| G-L12 | K33 | The line of an ignored `free` has the camera ID and the slot number, and no code. It has no limit. The line of a reader that cannot connect has no permanent test. | Only the detection service opens the socket, and its reader sends each `free` one time. The test would lower the file limit of the full process. | Frame bus; K33 |
| G-L13 | A20 number of outputs | `run_tensor` must give exactly one tensor for each name of `outputs`. An adapter that cannot gives `Failed`. `run` does not check it. The host uses the first tensor; with none it gives `unsupported_layout`, and it ignores more. | `LoadedModel` does not know the artifact. The CPU adapter already does this. | R-014; A20, D16 |
| G-L14 | A25 failed environment | A failed build gives `Unavailable` and one `warn` line. The library stays in the process. The same path can be tried again. A process must not try another path after this error; it starts again. | `ort` would use the first library with no message. Read in its source, not seen. Each process has one path (`default_library()`). | `sys.rs`; A25 |
| G-L15 | A27 texts | The texts are in "Texts of the CPU adapter" below. A file that is there but cannot be opened gives `Unsupported`, "the file is not a model that ONNX Runtime can use". | The log line has the true reason. | R-103; A27 |
| G-L16 | A27, R-273 | The thread limit is for each model. The detection service runs one model at a time on the CPU adapter. | One run then uses at most the core count minus 1 threads. | R-273; A27, D05, D13 |
| G-L17 | A28 speed | Only the call of ONNX Runtime is timed, not the copy of the outputs. A failed run, and a run with a time of 0, keep the last speed. | The code does this. | R-100; A28 |
| G-L18 | A30 | `register` always adds the CPU decoder. `open` gives `Unavailable` when FFmpeg is absent. `ffmpeg` in `PATH` must be the program, or a script that starts it with `exec`. Another script is not supported. | A trial with a script without `exec` stayed blocked after the stop of the script. | `CpuDecode`; A30 |
| G-L19 | A31 values and cases | See "Times of decoded frames" below. A first frame with a negative time stays earlier than `start`. FFmpeg that writes no `showinfo` line costs 1 s for each frame and gives one `warn` line. | The differences between the frames stay correct. The arguments of A33 always ask for the line. | A31 |
| G-L20 | H53, H55 query | `limit` and `cursor` are read as text. Empty means absent. Only the printed form of a cursor is accepted. | Each fault then gets its own code. Tested. | R-330; H53, H55 |
| G-L21 | H50 refused requests | `ApiError` logs one `warn` line with `code` and `status` for a 4xx answer that is not 404 or 405, without the input. A 5xx answer logs `error` when it is made. | Row "Log" of Defaults. | H50 |
| G-L22 | W32 errors in the page | `ApiError.code` is the last part of `type`. The page adds two codes: `no_connection` and `unknown_answer`. | The code selects the text (ST-55). Tested. | W32 |
| G-L23 | D17, M11 log lines | A row of frames with the same kind of fault gives one line, until a frame has no fault. | A line for each frame would be a flood (G-K18). | M11, D17 |
| G-L24 | X15, X16 clips | X15 uses `block.mp4`. X16 adds `still.mp4`, in which the block does not move. | Tested: one event, and no event. | X15, X16 |

### Rules for all forms below

- `lib.rs` of `yw-api` has `pub mod` with no comment, so each file there keeps its first line `//! ...`. Without it Clippy refuses the crate (`missing_docs`). The other crates have the comment in `lib.rs`; their files can lose that line, as in the committed steps.
- A module with nothing to start has `pub(crate) fn start(_parts: &Arc<Parts>, _tasks: &mut JoinSet<()>) {}`. Exceptions: the pure modules (G-I12), `host` and `persist` have no such function.
- A helper in a test file gives a `Result` and has no `unwrap` and no `panic!`. G-I1, G-I8 and G-I14 hold.
- A test of a service uses `#[tokio::test]` with one thread. The local bus loses a message that has no subscriber, so a test subscribes first, then starts the service, then calls `yield_now()` many times before it publishes.
- "Closes a wait": the test moves the clock in small steps with `yield_now()` between them (G-I2). A wait for `spawn_blocking` also calls `std::thread::yield_now()`.

### Forms: store

**S28, `tests/common/mod.rs`**: `pub async fn new_database() -> Result<(TempDir, Secret<String>), Box<dyn Error>>`. The folder must live as long as the test.

| Case | Address |
| --- | --- |
| `YW_DB_URL` absent or empty | `sqlite://<folder>/test.db`; the file is not made |
| `YW_DB_URL` set | That address, then `?` or `&`, then `options[search_path]=yw_test_<process ID>_<counter>` |

- The counter is a static `AtomicU32`. A `PgConnection` first runs `SELECT set_config('yw.schema', $1, false)`, then one fixed `DO $$ BEGIN ... END $$` with `EXECUTE format('DROP SCHEMA IF EXISTS %I CASCADE', current_setting('yw.schema'))` and the same for `CREATE SCHEMA %I`. No SQL text is built (ST-17).
- Test `own_database.rs`: two databases each make a table `own`; a second `CREATE TABLE own` in the first one fails. For SQLite the test opens the address with `?mode=rwc`. At this step the test uses `SqliteConnection` or `PgConnection`, because the feature `any` comes with S22.

**S22, `src/db.rs`**

```rust
#[derive(Clone, Debug)]
pub struct Db { pub(crate) pool: AnyPool }
impl Db { pub async fn open(address: &Secret<String>) -> Result<Self, StoreError>; }
```

- `Cargo.toml`: `sqlx` features `["any", "migrate", "postgres", "runtime-tokio", "sqlite", "tls-rustls-aws-lc-rs"]`.
- `open` calls `sqlx::any::install_default_drivers()`. For `sqlite:` it makes the file with `SqliteConnectOptions::create_if_missing(true)`, but not its folder. Then `AnyPool::connect`.
- The type is `sqlx::AnyPool`; `sqlx::any::AnyPool` does not exist.
- From S23 the future of `open` is not `Send`. Call it in `main` or in the test. For two calls at once use `tokio::join!`, not `tokio::spawn`.

| `StoreError` | Code | Text | Step |
| --- | --- | --- | --- |
| `Database(#[from] sqlx::Error)` | `database_error` | "database_error: the database did not do the call" | S22 |
| `Migration(#[source] MigrateError)` | `migration_failed` | "migration_failed: the schema of the database cannot be updated" | S23 |
| `SchemaTooNew` | `schema_too_new` | "schema_too_new: the database is from a newer version of the program" | S29 |
| `InvalidRow(Problem)` | `invalid_row` | "invalid_row: a row of the database does not have the necessary form" | S27 |

`StoreError` has `Debug`, `thiserror::Error` and `pub const fn code(&self) -> &'static str`. It has no `Clone` and no `PartialEq`: a test compares `code()`.

Tests of S22: the file is made and opened again; the copies of `Db` share the pool; an absent folder, `mysql://...` and a text that is no address give `database_error`, and the text of the error does not have the address.

**S23, `src/db.rs` and `migrations/0001_base.sql`**

- `Migrator::with_migrations(vec![Migration::new(1, "base".into(), MigrationType::Simple, SqlStr::from_static(include_str!("../migrations/0001_base.sql")), false)])` in a private function.
- SQLite: `connection.begin_with("BEGIN IMMEDIATE")`, `migrator().run(&mut *transaction)`, `commit`, `close`, then the pool. PostgreSQL: `migrator().run(&pool)`.
- `0001_base.sql.sha256` has the 64 characters of `shasum -a 256`.
- All columns are `NOT NULL` except those marked "null".

| Table | Columns |
| --- | --- |
| `settings` | `name TEXT PRIMARY KEY`, `value TEXT`, `revision BIGINT` |
| `devices` | `id TEXT PRIMARY KEY`, `name TEXT`, `name_key TEXT UNIQUE`, `joined_us BIGINT`, `report TEXT` null, `report_us BIGINT` null |
| `cameras` | `id TEXT PRIMARY KEY`, `name TEXT`, `name_key TEXT UNIQUE`, `settings TEXT`, `password TEXT` null, `created_us BIGINT` |
| `zones` | `id TEXT PRIMARY KEY`, `camera_id TEXT REFERENCES cameras (id) ON DELETE CASCADE`, `name_key TEXT`, `position BIGINT`, `zone TEXT`, `UNIQUE (camera_id, name_key)` |
| `events` | `id TEXT PRIMARY KEY`, `camera_id TEXT` with no foreign key, `track TEXT`, `revision BIGINT`, `start_us BIGINT`, `end_us BIGINT` null, `path TEXT`, `saved_us BIGINT` null, `mark TEXT` null, `images_deleted_us BIGINT` null |
| `event_triggers` | `event_id TEXT REFERENCES events (id) ON DELETE CASCADE`, `kind TEXT`, `at_us BIGINT`, `zone TEXT`, `score DOUBLE PRECISION`, `reason TEXT`, `PRIMARY KEY (event_id, kind)` |

Indexes: `events_by_start ON events (start_us, id)`, `events_by_camera ON events (camera_id, start_us)`.

Tests of S23: an empty database gets all tables; a second `open` changes nothing (one row in `_sqlx_migrations`); two calls with `tokio::join!` both give `Ok`.

**S29**: `impl From<MigrateError> for StoreError`: `MigrateError::VersionMissing(_)` gives `SchemaTooNew`, each other one gives `Migration`. Test: put a row with version 9999 into `_sqlx_migrations` (copy `success` and `checksum` of version 1, `execution_time` 0), then `open` gives `schema_too_new`.

**S24, S27, S25, S26, `src/events.rs`**

```rust
pub async fn save_event(db: &Db, event: &Event) -> Result<(), StoreError>;              // S24, S25
pub async fn find_event(db: &Db, id: EventId) -> Result<Option<Event>, StoreError>;     // S27
pub async fn open_events(db: &Db) -> Result<Vec<Event>, StoreError>;                    // S27
pub async fn list_events(db: &Db, query: &EventQuery) -> Result<Vec<Event>, StoreError>; // S26
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventQuery { pub camera: Option<CameraId>, pub from: Option<Instant>, pub to: Option<Instant>, pub after: Option<EventPlace>, pub limit: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventPlace { pub start: Instant, pub id: EventId }
```

| Step | Behaviour | Test cases |
| --- | --- | --- |
| S24 | One transaction. `INSERT INTO events ... ON CONFLICT (id) DO NOTHING`. Triggers only when a row was added, `ON CONFLICT (event_id, kind) DO NOTHING`. `zone` and `path` are JSON text, `kind` is its JSON name, `score` is `f64::from(Score)` | The rows are read with SQL on a new connection; the same save two times gives one event; with `event_triggers` renamed, the save gives `database_error` and `events` has no row. No assertion about a higher revision |
| S27 | One `SELECT` constant with a join of the triggers, ordered by start (newest first), ID, trigger time, kind. A row becomes JSON and is read with `read_json::<Event>`. `open_events` gives the events of all cameras with `end_us` null | The event is equal to the saved one; an unknown ID gives `None`; two triggers stay in time order; an event with an end is not open; `path` set to `7` gives `invalid_row`. Test values have at most 6 decimals |
| S25 | `ON CONFLICT (id) DO UPDATE SET revision, end_us, path ... WHERE events.revision < excluded.revision`. Changed by G-P8: S30 | Revision 2 with an end and a second trigger replaces revision 1; revision 1 again changes nothing; `saved_us` and `mark` stay |
| S26 | Filters in the subquery: `CAST($n AS TEXT) IS NULL OR camera_id = $n`, the same with `BIGINT` for times. `from` is included, `to` is not. `after`: `start_us < $5 OR (start_us = $5 AND id > $6)`. `ORDER BY start_us DESC, id LIMIT $8` in the subquery | Newest first; equal starts by rising ID; pages of 2 with `after` have no gap and no repeat; `from` and `to`; another camera gives an empty list; `limit` 0 gives an empty list; an event with two triggers counts as one |

### Forms: stream service

**V11**: `Parts {bus: Bus, clock: Clock}` (`Debug`), `pub fn start(parts: Parts) -> JoinSet<()>`. Empty `start` in `discover`, `go2rtc`, `probe`, `ptz`, `status`, `talk`, `times`. Test: `start`, then `shutdown().await`, then the set is empty.

**V12, `go2rtc.rs`**: `CameraStreams {camera: CameraId, high: Secret<String>, low: Secret<String>}` (`Clone`, `Debug`); `settings(&[CameraStreams]) -> Result<Secret<String>, StreamError>`.

```json
{"api":{"listen":"127.0.0.1:1984"},"rtsp":{"listen":"127.0.0.1:8554"},"webrtc":{"listen":"127.0.0.1:8555"},"streams":{"<camera>_high":["<address>"],"<camera>_low":["<address>"]}}
```

`StreamError::UnsupportedAddress`: code `unsupported_address`, "unsupported_address: a camera address must start with rtsp://, rtsps:// or onvif://". Tests: two addresses with a password and `$` stay the same; `${HOME}` becomes `%24{HOME}`; `exec:` is refused, and the error has no part of the address; no camera gives `"streams": {}`.

### Forms: motion service

**M10, `run.rs`**

- `Parts {bus: Bus, clock: Clock, device: DeviceId, registry: Registry, frames: FrameWriter, cameras: Vec<CameraInput>}`. No `Debug`, because `Registry` has none.
- `CameraInput {camera: CameraId, source: StreamSource, width: u32, height: u32}` (`Clone`, `Debug`).
- Empty `start` in `mask`, `probe`, `stills`. Test as V11, with no camera.

**M11, `run.rs`**: one task for each camera, and one for the dropped frames.

| Part | Form |
| --- | --- |
| Open | First decoder of the registry. `FrameSpec {start: clock.now(), format: Rgb24, ...}`. The adapter runs in `spawn_blocking` and gives its frames through `mpsc::channel(1)`. It ends when nobody takes them |
| File | Each frame waits until the clock shows its time. The end of the file ends the task |
| Address | Opened again after 1, 2, 4, 8, then 10 s. A stream with one frame or more starts at 1 s again |
| Shift | Address only: `delay` = `clock.now()` minus the time of the frame. More than 5.0 s from the first delay ends this stream, before the frame is sent |
| Dropped frames | Each 60 s the rise of `FrameWriter::dropped()` (G-K18) |

| Log line | Level | Fields |
| --- | --- | --- |
| "the stream started" (address, first frame) | info | `camera`, `delay_s` |
| "the stream ended" | info | `camera`, `sent` |
| "the stream stopped" | warn | `camera`, `sent`, `code`, `reason` |
| "the stream time left the clock" | warn | `camera`, `shift_s` |
| "the decode thread stopped" | warn | `camera`, `sent`, `reason` |
| "no adapter decodes video" | warn | `camera`, `code` = `unavailable` |
| "a frame was not sent" (G-L23) | warn | `camera`, `code` |
| "frames were dropped" | warn | `count`, `reason` = "the reader is slower than the camera" |

- Manifests: `services/motion/Cargo.toml` gets the dev-dependency `tracing-subscriber = "0.3"`. `Cargo.lock` gets one line in the entry of `yw-motion`. `THIRD-PARTY-NOTICES.md` does not change.
- Tests: `block.mp4` with start 5,000,000 gives frames 100,000 microseconds apart; a reader that waits 24 frames then gets newer frames, and the log has one line "frames were dropped" at the next minute; a fake adapter that gives `Unavailable` is opened at 0, 1, 3, 7, 15, 25 and 35 s; a fake adapter whose time jumps by 6 s is opened again with one shift line before it; `shutdown()` drops the frame source.

### Forms: detection service

**D15, `run.rs`**: `Parts {bus: Bus, clock: Clock, device: DeviceId, registry: Registry, frames: PathBuf, model: ModelArtifact}`; `frames` is the socket of the frame bus. No `Debug`. Empty `start` in `measure`, `overflow`, `pose`, `selftest`, `serve`; none in the pure modules `group` and `share` (G-I12), and none in `host`, which `run` calls. Test as V11.

**D19, `host.rs`**

- `RegionInput::new(frame: &Frame, region: Option<&NormBox>, input: ImageSize) -> Result<Self, HostError>`; `None` is the full frame. `tensor(&self) -> &Tensor`; `scaling(&self) -> Letterbox`; `to_frame(&self, NormBox) -> Option<NormBox>`.
- Each pixel that the region touches belongs to it: the left and top edges are rounded down, the right and bottom edges up.
- The three casts are in private functions with `#[expect]`.

| `HostError` | Code | Text | Step |
| --- | --- | --- | --- |
| `UnsupportedFormat` | `unsupported_format` | "unsupported_format: the model input needs a frame with the format rgb24" | D19 |
| `Scaling(LetterboxError)` | that of the inner error | that of the inner error (`transparent`) | D19 |
| `Adapter(AdapterError)` | the same | the same | D16 |
| `Decode(DecodeError)` | the same | the same | D16 |

`HostError`: `Clone`, `Debug`, `PartialEq`, `Eq`, `code()`. Tests: the full frame and a region at (0.5, 0.5) give the pixels of that area; `to_frame` maps the box (0, 0, 1, 1) of the region to the region; a region smaller than one pixel gives one pixel; `nv12` gives `unsupported_format`; 7 bytes of pixels give `invalid_pixels`.

**D16, `host.rs`**

- `Host::load(&Registry, &ModelArtifact) -> Result<Self, AdapterError>`: first adapter for the family and `fp32`; none gives `Unavailable`. A family other than `Yolo26` gives `Unsupported` with `what` = "the model family has no decoder". It blocks.
- `model(&self) -> ModelId`; `find(&mut self, &Frame) -> Result<Found, HostError>`; `Found {detections: Vec<Detection>, removed: u32}` (`Clone`, `Debug`, `Default`, `PartialEq`).
- `full_frame` gives one run on the full frame, else one group with all `regions`. No region gives an empty `Found` and no model run. The order is that of the regions, then the highest score. Regions that overlap give an object two times.
- `Host` has no `Debug`: a test uses `.err()` or `.ok()` before `unwrap()`.
- Tests with `bright_block.onnx`, input 100 x 100, a frame of 100 x 100 with a white block from (60, 70) to (70, 90): the region (0.5, 0.5, 1, 1) and the full frame each give the box (0.6, 0.7, 0.7, 0.9), tolerance 0.01; two regions give two rows; no region gives an empty result; an empty registry gives `Unavailable`; `Rfdetr` gives `Unsupported`.

**D17, `run.rs`**: one task loads the model in `spawn_blocking`, connects (G-L5), and runs each frame of `FrameReader::next()` in `spawn_blocking`; the host moves into the thread and back. For each frame with a result it publishes `DetectionsMessage {frame_time, model, full_frame, detections, heads: []}` on `Topic::CameraDetections(camera)`, also with no detection.

| Log line | Level | Fields | Then |
| --- | --- | --- | --- |
| "the model was not loaded" | error | `model`, `code`, `reason` | The task ends |
| "the load of the model stopped", "the thread of the model stopped" | error | `reason` | The task ends |
| "the frame bus is not there" | warn | `code`, `reason` | Connect again |
| "a frame has no result" (G-L23) | warn | `camera`, `code`, `reason` | Next frame |
| "rows of the model were removed" (G-L23) | warn | `camera`, `removed`, `code` = `invalid_row` | The message is sent |
| "a message was not sent" | warn | `topic`, `reason` | Next frame |

Tests: a frame of a `FrameWriter` gives one message with its time and box; two frames keep their order; an `nv12` frame gives no message and the next frame does; when the writer is dropped and made again, the next frame gives a message after a wait of 1 s.

### Forms: event engine

**E13, `run.rs`**: `Parts {bus: Bus, clock: Clock, device: DeviceId, db: Db, zones: Vec<Zone>}` (`Debug`). Empty `start` in `follow`, `learn`, `live`, `selftest`, `tracks`; none in `persist`. Test as V11.

**E14, `live.rs` and `tracks.rs`**: `live::start` subscribes to `TopicFilter::CameraDetections` in one task and keeps one `RuleEngine` for each camera, made at its first message with all zones. `tracks::publish(&Parts, CameraId, TracksMessage)` is `pub(crate)`. The events of `Update` are not used until E16.

| Case | Log line | Level, fields |
| --- | --- | --- |
| `read()` gives a `Problem` | "a message was refused" | warn: `topic`, `code` |
| `update()` gives `None` | "a message was ignored" | warn: `topic`, `code` = `late_message` |
| `subscribe` fails | "the engine gets no detections" | error: `topic`, `reason`; the task ends |

Tests: three messages with one person give one track ID; a message with no detection gives an empty list; two cameras have their own tracks; a message with the same time gives no answer, and the next one does.

**E15, `persist.rs`**: `pub fn start(&Arc<Parts>, &mut JoinSet<()>) -> EventQueue`; `EventQueue` (`Clone`, `Debug`) with `push(&self, Event)`, which does not wait.

- `save_event` is tried again after 1, 2, 4, 8, then 10 s with no end. Each failure logs `warn` "an event was not saved" with `event`, `revision`, `code`, `reason`.
- Then `EventMessage` goes to `Topic::Event(id)`: `event`, `camera`, `state`, `revision`, `kinds`, `start`, `end`, `reason`, `track`, all from the `Event`.
- `push` after the end of the task logs `error` "an event was not saved: the task of the store stopped" with `event`.
- Test of a store that fails: make a folder `<database file>-journal` beside the SQLite file. SQLite then cannot write. No message comes in 30 s of the set clock. Remove the folder: the message comes, and `find_event` gives the event. This works also as root. A second test: two events keep their order.

**E16, `live.rs`**: `live::start` calls `persist::start` and pushes each event of `Update.events` after the tracks message. Test: the events in the store have the same IDs, kinds and times as a direct run of `RuleEngine` on the same messages; the test waits for the event messages before it reads the store.

### Forms: API service

**H50**

- `run.rs`: `Parts {bus: Bus, clock: Clock, db: Db}` (`Debug`); `start(&Arc<Parts>) -> JoinSet<()>`. Empty `start` in `auth`, `backup`, `evidence`, `live`, `pages`.
- `app.rs`: `router(&Arc<Parts>) -> axum::Router`: `nest("/api/v1", routes::router())`, `fallback`, `method_not_allowed_fallback`, `with_state`. `routes::router() -> Router<Arc<Parts>>` is `pub(crate)`.
- `ApiError(pub Problem)` (`Clone`, `Debug`, `IntoResponse`, `From<StoreError>`): the content type is `application/problem+json`. Logs as G-L21.
- `openapi.rs`: `groups() -> Vec<(&'static str, utoipa::openapi::OpenApi)>`, empty at first.

| Case | Code | Status | `detail` |
| --- | --- | --- | --- |
| Unknown address | `not_found` | 404 | "The address does not exist." |
| Wrong method | `method_not_allowed` | 405 | "The address does not have this method." |
| `StoreError` | its code | 500 | "The database did not do the call."; the log has "the store did not do a call" with `code`, `reason` |

Tests with `tower::ServiceExt::oneshot`: `/nothing` and `/api/v1/nothing` give 404 with a `Problem`; the service starts and stops.

**H51, H52**: each file of `routes/` has `pub fn router() -> Router<Arc<Parts>> { Router::new() }`; `routes/mod.rs` joins them with `merge`. The test asserts that `app::router` builds and that an unknown address gives 404. It must not assert 404 for the address of a group, because later steps fill it.

**H53, `routes/events.rs`**

- `GET /events` gives `{"items": [Event]}` with the 50 newest events, as `EventList` (`Clone`, `Debug`, `PartialEq`, `Serialize`, `Deserialize`, `ToSchema`).
- `EventsApi` with `#[derive(OpenApi)]`: `info` is fixed (title "Yardwarden API: events", version "1", empty description, licence `AGPL-3.0-only`), so a release does not change the file. The path has the full address `/api/v1/events` and `extensions(("x-permission" = json!("viewer")))`.
- `docs/api/events.json` is `to_pretty_json()` plus a line break. The test compares it, and on a difference writes the correct text to `CARGO_TARGET_TMPDIR/events.json` and names that file.
- Tests: no event gives `{"items":[]}`; two events are in order with `path[]` and `triggers[]`; `POST` gives 405; a store that fails gives 500 `database_error`. For this the test makes the folder `<database file>-journal`, as in E15: SQLite then cannot read. `Db` has no public function that closes it.

**H55, `routes/events.rs`**: `next_cursor: Option<String>` with `#[schema(required)]`; the query has `cursor` and `limit` as `Option<String>`. The route asks the store for `limit` + 1 rows to know if there is a next page. The cursor is `<start_us>_<event_id>`.

| Input | Code | Status | `detail` | `fields` |
| --- | --- | --- | --- | --- |
| `limit` absent or empty | 50 rows | 200 | - | - |
| `limit` not a whole number | `invalid_type` | 400 | "`limit` must be a whole number." | `limit` |
| `limit` below 1 or above 200 | `out_of_range` | 422 | "`limit` must be from 1 to 200." | `limit` |
| `cursor` in another form | `invalid_cursor` | 422 | "`cursor` must be the `next_cursor` of a page." | `cursor` |
| A parameter two times | `invalid_type` | 400 | "The query must have each parameter one time." | empty |

Tests: 53 events in pages of 4 have no gap and no repeat; the last page has `next_cursor` `null`; the cases of the table, also `limit=-1`, `limit=201` and a cursor that starts with `+`. The test of H53 changes only by the field `next_cursor`, so H55 also gets `services/api/tests/events.rs` in its Files.

### Forms: web pages

**W31**: the output of `openapi-typescript` and Prettier, 214 lines. ESLint and `tsc` accept it.

**W32, `client.ts`**: `export type EventList`, `export type Event` from the generated `components`; `export class ApiError extends Error { readonly code: string }`; `listEvents(cursor?: string): Promise<EventList>`; the cursor goes through `encodeURIComponent`.

| Case | `code` |
| --- | --- |
| `fetch` fails | `no_connection` |
| `type` is a text whose last part has the form `[a-z0-9_]{1,64}` | that part |
| No JSON, also with status 200; another `type` | `unknown_answer` |

The tests replace `fetch` with `vi.stubGlobal` and call `vi.unstubAllGlobals` after each test.

**W33, `Events.tsx`**: `export function Events()`. `main.tsx` shows it.

| `eventsText` in `text/events.ts` | Text | Element |
| --- | --- | --- |
| `title` | "Events" | `h1` in `main` |
| `loading` | "The events are loading." | `p role="status"` |
| `empty` | "There are no events." | `p` |
| `failed` | "The events cannot be shown. Load the page again." | `p role="alert"` |
| `zones` | "Zones" | `p`: "Zones: " and the names, each one time |

Each event is a `li` with `<h2><time dateTime="...">` (ISO text; the API gives microseconds) and one `p` for each trigger sentence. Tests: time, sentence and zone; a name with `<b>` is text; no event; a failed call; `axe` finds no fault, with the rule `color-contrast` off because jsdom has no colours.

### Forms: pipeline test

**X15, `tests/pipeline/src/lib.rs`** (replaced by "Form: X15" of Revision 16, G-Q11): `Pipeline::start(clip: PathBuf, zones: Vec<Zone>)`, with the public fields `router` and `bus`, and `next_tracks()`. `next_tracks()` waits for the tracks message of a frame, then moves the clock by 100 ms, so no frame is dropped.

| Value | Form |
| --- | --- |
| Start of the clock | 1,767,225,600,000,000 |
| Order of the start | stream, API, engine, motion, detection. Motion makes the socket; the engine must subscribe before the first detections |
| Model | `bright_block.onnx`, 160 x 160, output `output`, label `person`, `score_low` 0.1 |
| Zones | Door: x 0.9 to 1.0. Approach area: x 0.05 to 0.9, with this door. Both: y 0.1 to 1.0 |
| Result | 30 tracks messages with one track each. One event: start 1,767,225,601,500,000, kind `approach`, `end` `null`, "Person in the approach area for 1 second, moving nearer to the door." |

The test waits for the event message before it calls `GET /api/v1/events`.

**X16** (replaced by "Form: X16" of Revision 16, G-Q12): no event for `still.mp4` with the same zones, and none for `block.mp4` with the door at x 0.0 to 0.05, from which the block moves away. `README.md` of the clips gets the recipe of `still.mp4` (2426 bytes): the command of `block.mp4` with `overlay=x=146:y=60:shortest=1`.

### Texts of the CPU adapter (621f285)

| Case | Error | Text |
| --- | --- | --- |
| Not one input | `Unsupported` | "the model must have one input" |
| Input is not `fp32` | `Unsupported` | "the model input must have fp32 values" |
| A name of `outputs` is absent | `Unsupported` | "the model does not have each named output" |
| Output is not `fp32` | `Unsupported` | "each named output must have fp32 values" |
| Bad file, or a file that cannot be opened | `Unsupported` | "the file is not a model that ONNX Runtime can use" |
| Absent file | `Failed` | "the model file is not there" |
| Failed run | `Failed` | "ONNX Runtime did not run the model" |
| An output is absent after a run | `Failed` | "the run did not give each named output" |
| Negative size | `Failed` | "an output has a negative dimension" |
| The text of ONNX Runtime has "bad_alloc" or "Failed to allocate memory" | `OutOfMemory` | - |

The log lines are "ONNX Runtime did not load the model" and "ONNX Runtime did not run the model" with `model` and `reason`. A refused input or output logs its fixed text with `model`, `inputs`, `outputs`, `wanted`. All are `warn`.

### Times of decoded frames (621f285)

| Item | Value or behaviour |
| --- | --- |
| `LINE_WAIT` | 1 s: the longest wait of a frame for its line |
| `WAITING_TIMES` | 1024 times in the queue. More are counted and dropped, with one `warn` line at the end of the log |
| `LINE_BYTES` | 4096. The rest of a longer line is ignored |
| Match | By `n:`. When FFmpeg starts `n:` from 0 again, the count goes on |
| Frame with no time | The last time plus 1 microsecond; the first frame gets `start` |
| Log | One `warn` line "FFmpeg gave no time for a frame" for a row of such frames, with `camera` and `frame` |
| Negative time | First frame: earlier than `start` by that time. Later frame: the last time plus 1 microsecond |
| Time that jumps back | 1 microsecond steps until the stream passes the old time. For a camera, M11 opens the stream again (G-L11) |

The left edge of the block in `block.mp4` is 26 + 6n pixels, with n = 0 for the first frame.

### New and changed requirements

No row is new.

| Row | Change |
| --- | --- |
| R-014 | Source: add G-L13. Check: add "an adapter that cannot give one tensor for each named output gives `Failed`" |
| R-100 | Source: add G-L17. Check: add "a failed run keeps the last speed" |
| R-103 | Source: add G-L14, G-L15 |
| R-104 | Source: add G-L9, G-L18. Check: add "the address that a service gives to FFmpeg has no user information" |
| R-105 | Source: add G-L19 |
| R-150 | Source: add G-L3. Check: add "two starts at the same time give one schema" |
| R-180 | Source: add G-L8. Check: add "an address with another scheme gives `unsupported_address`" |
| R-240 | Source: add G-L10, G-L11. Check: add "a stream whose time moves more than 5 s from the clock is opened again" |
| R-273 | Source: add G-L16. Check: "One run on the CPU adapter uses at most the core count minus 1 threads, and the detection service runs one CPU model at a time" |
| R-330 | Source: add G-L20. Check: add the table of H55 |
| R-621 | Source: add G-L10. Check: add "`delay_s` of the line 'the stream started' is 1.0 or less" |

### Plan rows

No row is new. "Add" keeps the present list.

| Row | Change |
| --- | --- |
| S28 | Uses: `crates/types/src/secret.rs#Secret` in place of `-` |
| S22 | Files: add `crates/store/Cargo.toml`. Uses: add `crates/types/src/secret.rs#Secret` |
| S27 | Uses: add `crates/types/src/ids.rs#EventId` |
| S25 | Uses: add `crates/types/src/event.rs#Event` |
| S26 | Uses: add `crates/types/src/event.rs#Event`, `crates/types/src/ids.rs#CameraId`, `crates/types/src/time.rs#Instant` |
| V12 | Uses: add `crates/types/src/ids.rs#CameraId`, `crates/types/src/names.rs#Stream` |
| M10 | Uses: add `crates/types/src/ids.rs#DeviceId`, `crates/types/src/ids.rs#CameraId` |
| M11 | Files: add `services/motion/Cargo.toml`, `Cargo.lock`. Uses: remove `crates/types/src/names.rs#stream_name`; add `crates/adapter-api/src/decode.rs#FrameSpec`, `crates/adapter-api/src/report.rs#AdapterError`, `crates/kit/src/clock.rs#Clock`, `crates/types/src/time.rs#Instant`, `crates/framebus/src/unix.rs#FrameReader` |
| D15 | Uses: `crates/types/src/ids.rs#DeviceId` in place of `crates/framebus/src/unix.rs#FrameReader` |
| D19 | Uses: add `crates/families/src/letterbox.rs#ImageSize`, `crates/framebus/src/frame.rs#PixelFormat` |
| D16 | Uses: add `crates/families/src/yolo26.rs#DecodeError`, `crates/adapter-api/src/infer.rs#ModelArtifact`, `crates/adapter-api/src/report.rs#AdapterError`, `crates/types/src/detection.rs#Detection` |
| D17 | Uses: add `crates/framebus/src/unix.rs#FrameWriter`, `crates/kit/src/clock.rs#Clock`, `crates/types/src/msg.rs#Message`, `crates/types/src/topic.rs#Topic`, `services/detection/src/host.rs#Host` |
| E13 | Uses: add `crates/types/src/ids.rs#DeviceId` |
| E14 | Uses: add `crates/kit/src/bus.rs#Received`, `crates/types/src/msg.rs#DetectionsMessage`, `crates/types/src/topic.rs#Topic`, `crates/types/src/topic.rs#TopicFilter` |
| E15 | Uses: add `crates/store/src/events.rs#find_event`, `crates/types/src/event.rs#Event`, `crates/types/src/msg.rs#Message`, `crates/types/src/topic.rs#Topic` |
| E16 | Uses: add `services/engine/src/persist.rs#start`, `crates/store/src/events.rs#list_events` |
| H50 | Uses: add `crates/store/src/db.rs#StoreError` |
| H53 | Uses: add `crates/store/src/events.rs#EventQuery`, `crates/store/src/events.rs#save_event`, `crates/types/src/event.rs#Event`, `services/api/src/app.rs#ApiError` |
| H55 | Files: add `services/api/tests/events.rs`. Uses: add `crates/store/src/events.rs#EventPlace`, `crates/store/src/events.rs#save_event`, `crates/types/src/ids.rs#EventId`, `crates/types/src/time.rs#Instant`, `services/api/src/app.rs#ApiError` |
| X15 | Uses: add `crates/kit/src/clock.rs#Clock`, `crates/kit/src/bus.rs#Subscription`, `crates/store/src/db.rs#Db`, `crates/framebus/src/unix.rs#FrameWriter`, `crates/adapters/cpu/src/lib.rs#register`, `crates/types/src/msg.rs#TracksMessage`, `crates/types/src/zone.rs#Zone` |

- The Files of S23, S29, S24, V11, W31 to W33 and X16 are sufficient. No other `Cargo.toml`, lock file or `package.json` changes.
- `chains.sh --check --strict` passes with these rows: 144 chains, 469 steps, 90 in `skeleton`. The added file of H55 was not in that run; it is in the same chain.

Sizes: lines with tests. The division of a file between its steps, and the lines of tests that the prototype does not have, are estimates. No step needs a division.

| Step | Lines | Step | Lines | Step | Lines |
| --- | --- | --- | --- | --- | --- |
| S28 | 90 | M11 | 430 | H50 | 220 |
| S22 | 90 | D15 | 110 | H51 | 200 |
| S23 | 130 | D19 | 200 | H52 | 200 |
| S29 | 20 | D16 | 190 | H53 | 480 |
| S24 | 170 | D17 | 220 | H55 | 230 |
| S27 | 150 | E13 | 100 | W31 | 214 |
| S25 | 60 | E14 | 150 | W32 | 100 |
| S26 | 140 | E15 | 160 | W33 | 160 |
| V11 | 110 | E16 | 90 | X15 | 210 |
| V12 | 100 | M10 | 100 | X16 | 60 |

H53 is the largest one: about 300 of its lines are `docs/api/events.json`.

### Notes of later chains

| Chain | Note |
| --- | --- |
| `stream-live` (V02) | The go2rtc settings go to a file with the permission 0600, never into an argument. V02 changes the listen addresses for Compose. Port 8554 then has no password, so it stays inside the container network (ST-50) |
| `motion-level` (M12) | The source of a camera is `rtsp://<go2rtc host>:8554/` and `stream_name(camera, Stream::Low)` (G-L9) |
| `livetest-stack` (X06) | `run.sh` reads `delay_s` from the log of the motion container. Above 1.0 it fails with the value (G-L10) |
| `detection-models` (D05), `detection-pose` (D13) | One model at a time on the CPU adapter (G-L16) |
| `web-events` (W14) | The page has no button for the next page until this step; `listEvents(cursor)` is ready |

### Not tested

- Each form on Linux. The CI run is the first test there.
- The log rule of G-L23 in D17, and the 4xx lines of G-L21: the prototype logs each frame, and has no line for a refused request.
- D17 with a writer that is made again, and the retry of its connection.
- E14 and E16 with their own tests; they ran only as parts of the pipeline.
- `block.mp4` with the door at the left (X16).
- H53 without the pages of H55; the prototype has the last form of the file.
- A real RTSP stream: the delay of the first frame, and the limits of 1.0 s and 5 s.
- `onvif://` and `rtsps://` with go2rtc and a camera.

### Documents to change

| File | Change |
| --- | --- |
| `standards.md` | No change |
| `architecture.md` | D-42: `host` and `persist`. "Rust interfaces of `skeleton`": the forms of S22 to S29, V11, V12, M10, M11, D15 to D19, E13 to E16, H50 to H55; the rows "`start(parts: Parts)` of a service" (API: `&Arc<Parts>`) and "Fields of `Parts`" (detection: the socket path); the rows of `sys.rs`, `CpuInference`, `CpuDecode`, "Time of a decoded frame". "Frame bus": G-L12. "Adapter traits": G-L13 |
| `requirements.md` | The rows of "New and changed requirements" |
| `guardrails.md` | No change |
| `plan.md` | The changed rows, a note that points to the forms of this revision, the notes of later chains, and the output of `chains.sh` under Waves |

## Revision 13: approach after a step back, and exact text of finished steps (2026-12-30)

The architect made the choices G-M1 to G-M12. D0 to D18, A1 to A46 and the forms of Revision 12 do not change, except the additions to S23 and S24 below. One step is new in `skeleton` (R32) and one in `perf` (X17). "Tested" means a scratch copy of 46f430a on a Mac: all tests of `yw-rules`, Clippy with `-D warnings`, and rustfmt.

### Decisions

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-M1 | R28 missed approach | From 0.5 s of a stop, each frame that is not nearer than the frame before starts the movement again from its own time and place. The next nearer frame ends the stop, also when it is far from the old nearest place. A stop or step back below 0.5 s stays as in G-K15. | With G-K15 a person who comes back gets a late trigger or none. Tested. | R-029, `Approach` row; new step R32 |
| G-M2 | S22 `not_a_database` | A file that is not a database gives `database_error`. `StoreError` keeps four variants. The file does not change. | The operator does the same for each: correct the address. The source of the error has the text of SQLite. | R-150 edge case; S23 |
| G-M3 | S22 shared pool | S24 tests in `db.rs` that the copies of `Db` share the pool. S24 also removes the `#[expect(dead_code)]` of `pool`. | S24 is the first step that reads the pool, and Clippy then refuses the `#[expect]`. | S24 |
| G-M4 | F01 benchmark | The new step X17 in `perf` measures the five hot paths of "Exceptions" at T3. It has no time limit. | No step measured any of the five. No document gives a limit; X08 and X09 judge the total speed. | `standards.md`, G-27; X17 |
| G-M5 | R05 first box cut | The first box of a track counts as the full box: `full` is the box, `estimated` is false, and the feet are at the box bottom. `Seen` gets no new field. | One box does not show that it is cut, and A24 estimates only from an earlier full height. The yard timer also starts, so no stay is missed. | R-026 edge case; R05 |
| G-M6 | R05 hit with no sentence | R08, R09 and R11 each add their sentence to `reason.rs` and `Person::event` in the same step as the rule. After R11 no kind gives `None`. `rules-peek` comes after `rules-fence`. | A hit is then never on `dev` without its event. The two chains cannot change `engine.rs` at the same time. | R-039; R08, R09, R11, R13 |
| G-M7 | F01 form | The text of F01 below. | The code is the rule. | `Letterbox` row, R-080; T07, T08 |
| G-M8 | R23 form | The text of R23 below. | The code is the rule. | `assign` row |
| G-M9 | R31, G-G12 | The number is the time of the first frame, or the last number of this camera plus 1 when that is higher. This replaces "the next free higher number" in G-G12 and D-8. | Revision 11 and the code. The numbers then always rise. | G-G12, D-8, R-024 |
| G-M10 | R24, R25 form | The text of R24 and R25 below. | The code is the rule. | `Seen`, `Tracker` rows |
| G-M11 | R27 to R30 form | The text of R27 to R30 below. | The code is the rule. | `Moment`, `Approach`, `RuleEngine` rows |
| G-M12 | M12, X15 Uses | The names in "Plan rows". | The steps read them. | M12, X15 |

### Approach (G-M1, R32)

The change in `Approach::update`, in the branch for a stop of 0.5 s or more:

```rust
visit.start = now.at;
visit.start_distance = distance;
visit.nearest_distance = distance; // new; `visit.nearest` keeps its time
```

- `visit.nearest` must keep its time. If it also starts again, the result depends on the frame rate (last column of the first table).
- Comment in the branch: "The next nearer frame ends the stop, also when it is far from the old place."
- Doc comment of `update`: "A stop is the time with no new nearest distance. A step back below 0.5 s counts until the person is nearer than before. From 0.5 s, each frame that is not nearer than the frame before starts the movement again (G-M1)."
- Doc comment of `nearest`: the nearest place of the movement, not of the visit.

First trigger in seconds at 5, 15 and 30 frames per second (simulation):

| Path | G-K15 (committed) | G-M1 | Nearest time also starts again (rejected) |
| --- | --- | --- | --- |
| Near at 1.0 s, back until 4.0 s, then to the door | 8.6, 8.533, 8.5 | 5.6, 5.533, 5.5 | 5.6, 5.733, 5.5 |
| The same, but never as near as at 1.0 s | none | 5.6, 5.533, 5.5 | 5.6, 5.733, 5.5 |
| Out of the door area, back until 5.0 s, then to the door | none | 6.6, 6.533, 6.5 | 6.4, 6.333, 6.5 |
| Stop of 0.4 s, or 0.2 s back and 0.2 s forward | 1.6, 1.533, 1.5 | the same | the same |

Random walks: near, back for 0.6 s or more, then 3 s to the door. 4000 walks for each row, no box noise.

| First walk | Rule | No trigger in the 3 s after the turn, at one rate or more | Largest delay after the turn plus 1.5 s | Rates differ by more than 0.2 s |
| --- | --- | --- | --- | --- |
| 0.3 to 0.95 s | G-K15 | 2921 | 1.50 s | 3 of 1079, at most 0.233 s |
| 0.3 to 0.95 s | G-M1 | 0 | 0.26 s | 58 of 4000, at most 0.233 s |
| 0.95 to 1.4 s | G-K15 | 1042 | 1.50 s | 174 of 2958 |
| 0.95 to 1.4 s | G-M1 | 0 | 0.25 s | 672 of 4000 |

Check against the documents:

| Item | Result |
| --- | --- |
| R-029 | Kept. A stop or step back below 0.5 s does not end an approach |
| R-035 | Kept for its samples: one frame interval at most. Two limits are accepted. A difference can be 0.233 s, which is one interval at 5 plus one at 30 frames per second. When 1.5 s falls in a short stop, one rate can give the trigger there and another only after the turn (656 of the 672 walks above); G-K15 has this limit too |
| D-10, G-K14 | Kept. The fall of 0.1 box heights counts from the new start |

Cost: false triggers of a person who stands still, in 150 stands of 60 s. The noise is random in each frame, in box heights.

| Noise | G-K15 | G-M1 at 5, 15, 30 frames per second |
| --- | --- | --- |
| 0.01 | 0 | 0, 0, 0 |
| 0.02 | 0 | 3, 1, 4 |
| 0.03 | 0 | 52, 46, 40 |

This cost is accepted, because a missed approach is the worst fault and a track gives one approach event at most (D-7). A variant that starts again only after a step back of 0.1 box heights did not lower these numbers, and its delay was up to 0.41 s. If real scenes show such noise, the fall of 0.1 (start value, D-10) is the value to change.

Tests of R32, all in `tests/approach_stop.rs`:

| Test | Change |
| --- | --- |
| `a_step_back_counts_until_the_person_is_nearer_again`, third assertion, `step_back(0.3)` | Expected times 3,000,000, 2,866,666 and 2,800,000 in place of `RESTART_AT_1_4` (3,000,000, 2,933,333, 2,900,000). Why: the stop has 0.5 s at 1.3 s, when the person already walks to the door again. The new rule counts from there and not from the old nearest place at 1.4 s. The comment says this and names G-M1 |
| New: `a_person_who_comes_back_approaches_again`, first path | Box height 0.3. The y of the feet is `0.4 + 0.1 * min(abs(s - 1), max(7 - s, 1))` for 7 s. First hit at 5,600,000, 5,533,333 and 5,500,000; the entry is the first frame |
| The same test, second path | Box height 0.1. The y of the feet is `0.2 + 0.1 * min(s, 6 - s)` for 6 s, so the person starts at the door. First hit at 4,600,000, 4,533,333 and 4,500,000; the entry is the first frame |

With the committed rule both changed tests fail. With the new rule all tests of `yw-rules` pass. No other assertion changes, also not in `approach.rs`, `engine.rs` and `event_of_trigger.rs`.

### Forms: store

- **S23**, one more test, only for SQLite: a file `test.db` with the text "this is not a database, only text" gives `database_error`, and its bytes are the same after the call. SQLite gives its error 26 at `BEGIN IMMEDIATE`, thus before the migrations, so the variant is `Database` and not `Migration`. If S23 is already committed, S29 takes this test in `newer_schema.rs`.
- **S24**, one unit test in `src/db.rs`: open a SQLite file in a temporary folder, clone the `Db`, call `close().await` on the pool of the first one; `is_closed()` of the pool of the copy is true.
- S24 removes the `#[expect(dead_code, ...)]` of `pool`. If the code of S23 already reads the field, S23 removes it.

### Forms: rules and families

**F01**
- Each side of the scaled image is rounded to the nearest pixel and is at least 1. `scale()` is the value before this rounding.
- Bilinear samples use pixel centres: pixel `n` of the scaled image is at `(n + 0.5) * step - 0.5` in the image, cut to the image. `step` is the image length divided by the rounded length.
- `to_image` takes left, top, right, bottom. It subtracts the pad and divides by the rounded size.
- The Python worker must scale in the same way where it prepares images for an exported model (T07, T08).

**R23**
- A value below `lowest` is left out before the largest sum is found.
- With equal solutions the older track gets the match; after that, a track gets the earlier detection. When the ties of more tracks depend on each other, the places of all tracks count, and the place of an older track counts more.
- Overlaps are compared with 9 decimals.

**R24, R25**
- The box of a `Seen` track is the detected box of this frame, not the filtered one.
- A lost track whose predicted box is fully out of the image gets no match by overlap. An object that comes back in less than 2 s then gets a new ID, until R06.
- A detection that the tracker does not use because of its low score is normal work and not a fault: no count and no log line (ST-37).

**R27 to R30**

| Step | Text |
| --- | --- |
| R27 | `Moment::height()` is the height of `seen.full`, as in `feet`, not of the box of the track. Of two approach areas whose doors are equally near, the one with the lowest ID counts |
| R28 | In a frame of a stop below 0.5 s the rule is judged as in each other frame, with the present time and distance. It can be or become true there |
| R29 | At exactly 30 s the state of a person stays. The caller of `apply` gives times that rise; at an earlier time no time has passed |
| R30 | The frame of the trigger is a point of the path only when its time comes. The path is halved as soon as it has 100 points, and keeps its first point. Up to 120 s the reason has seconds; above that it has whole minutes, rounded down, with no seconds: 121 s gives "2 minutes" |

**R05**
- The first box of a track is its first full box. `full` differs from the box only when R05 estimated the bottom from an earlier full height.
- An estimated bottom below the image is cut to y 1.0. When `full` is then equal to the box, `estimated` is false.
- The form of `estimated` in R03 and the committed tests of `zones.rs` do not change.
- Limit: a person who first appears with hidden legs has feet at the visible bottom of the box, so the zones can be wrong until a higher box is seen.

**R08, R09, R11**: the arms of `Person::event`

| Step | Arm | Sentence of R-039 |
| --- | --- | --- |
| R08 | `FenceCrossing` leaves `return None` | Fence line |
| R09 | `FenceCrossing`: the kind of `hit.zone` selects the sentence, `Fence` or `Yard` | Yard, with the time from `entry` to `at` |
| R11 | `Peeking` leaves `return None`; the arm goes away | Head turned, or head not visible. `Peek` keeps which of its two rules was true and tells it by a `pub(crate)` method. `Hit` gets no field |

- Each of the three steps has a test through `RuleEngine::apply`: one hit gives one event, with the full sentence.
- R11 also corrects the doc comment of `event`, which says that the other rules give no hit yet.
- R13 keeps the reason of an event with more than one trigger and the texts at the limits of the times.

### Form: X17

`tests/system/tests/t3_hot_paths.rs` has one function for each path, with the prefix `t3_` and `#[ignore]`. Each runs its path 100 times, checks that the result has the expected size, and prints `hot_path=<name> median_us=<n> max_us=<n>`. The sizes are start values.

| Path | Input |
| --- | --- |
| `letterbox.rs` | 1920 x 1080 to 640 x 640 |
| `nms.rs` | 8400 boxes |
| `tracker/assign.rs` | 50 tracks and 50 detections |
| `ring.rs` | write, take and free of one `rgb24` frame of 1280 x 720 |
| `level.rs` | two images of 640 x 360 |

A change of one of these files for speed cites this line before and after the change.

### New and changed requirements

No row is new.

| Row | Change |
| --- | --- |
| R-024 | Source: add G-M9. Edge case of "R-022, R-024": "time not above the last number of the camera: the last number plus 1" in place of "the next free higher number" |
| R-026 | Source: add G-M5. Edge case: "first box already cut: it counts as the full box, `estimated` false, box bottom used" |
| R-029 | Source: add G-M1. Check: add "a person who goes back for 0.5 s or more and then walks to the door gets a trigger 1.5 s after the turn, tolerance 0.3 s, also when the person is never as near as before" |
| R-039 | Source: add G-M6. Check: add "each hit gives one event with its sentence" |
| R-080 | Source: add G-M7. Check: add "the scaled size is rounded to the nearest pixel and is at least 1" |
| R-150 | Source: add G-M2. Edge case: "file that is not a database: `database_error`, and the file does not change" |

### Plan rows

"Add" keeps the present list.

| ID | Chain | Step | Reqs | Files | Uses | Refs | Proof |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R32 | skeleton, after S22 | Start an approach again from the present place after a long stop | R-029, R-035 | crates/rules/src/approach.rs, crates/rules/tests/approach_stop.rs | crates/rules/src/engine.rs#Moment | docs/reference/digest/cards/intrusion-rules.md | `cargo test -p yw-rules --test approach_stop --locked` |
| X17 | perf, after X09 | Measure the hot paths | - | tests/system/tests/t3_hot_paths.rs, tests/system/Cargo.toml, Cargo.lock | crates/families/src/letterbox.rs#Letterbox, crates/families/src/nms.rs#nms, crates/rules/src/tracker/assign.rs#assign, crates/framebus/src/ring.rs#Ring, services/motion/src/level.rs#changed_pixels | docs/reference/digest/cards/build-and-test-plan.md | `cargo test -p yw-system --test t3_hot_paths --locked -- --list` |

| Row | Change |
| --- | --- |
| Chain `rules-peek` | After: `rules-fence` in place of `rules-track` |
| S24 | Files: add `crates/store/src/db.rs` |
| R08, R09, R11 | Files: add `crates/rules/src/engine.rs`, `crates/rules/src/reason.rs` |
| M12 | Uses: add `crates/types/src/names.rs#stream_name`, `crates/types/src/names.rs#Stream` |
| X15 | Uses: add `services/api/src/run.rs#start`, `crates/adapter-api/src/decode.rs#StreamSource`, `crates/adapter-api/src/infer.rs#ModelArtifact`, `crates/adapter-api/src/registry.rs#Registry` |

- `chains.sh --check --strict` passes with these rows: 144 chains, 471 steps, 91 in `skeleton`, 14 waves, critical path 176.
- X17 adds `yw-families` to the dev-dependencies of `yw-system`. `Cargo.lock` gets one line, and no package from outside is new.
- Sizes in lines with tests: R32 about 35, X17 about 150 (estimate). S23 and S24 grow by about 20 each, R08, R09 and R11 by about 25 each (estimates).

### Not tested

- G-M1 with the box noise of a real camera. The scenes and the live test of build step 2 are the first check; count the approach events of persons who stand still.
- The tests of G-M2 and G-M3 with `sqlx`. The `sqlite3` program gives error 26 for such a file; `close` and `is_closed` are public in `sqlx` 0.9.1.
- X17, and the changes of R05, R08, R09 and R11.

### Documents to change

| File | Change |
| --- | --- |
| `decisions.md` | This revision. G-G12: the text of G-M9. G-K15: add "changed by G-M1" |
| `standards.md` | "Exceptions": "a benchmark at T3 (step X17)" |
| `architecture.md` | D-8: the text of G-M9. Rows `Letterbox`, `overlap`/`assign`, `Seen`, `Tracker`, `feet`, `Moment`, `Approach`, `RuleEngine`, `reason::approach`: the forms above, by reference to "Revision 13". Row `StoreError`: a file that is not a database gives `database_error` |
| `requirements.md` | The rows of "New and changed requirements" |
| `guardrails.md` | G-27: add "X17 prints the time of each hot path, with no limit" |
| `plan.md` | The new and changed rows. Notes of S23, S24, R05, R08, R09, R11, R13, R32, X17, T07 and T08 that point to this revision. The output of `chains.sh` under Waves |

## Revision 14: a test of the write lock, and rows of the plan (2026-12-30)

The architect made the choices G-N1 to G-N6. D0 to D18, A1 to A46 and the forms of Revisions 12 and 13 do not change, except the additions to S27 below. No step is new, and no committed code changes. "Read" means that the committed code of f50f82b was compared with the plan; nothing was built.

### Decisions

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-N1 | S27 Files | S27 gets `crates/store/src/db.rs`. | `StoreError` has no `InvalidRow` yet, and S27 adds it. | S27 |
| G-N2 | Files of the other steps | The Files of S25, S26 and V11 to X16 stay. | Read: each part that a form of Revision 12 adds is in a file of its step. | - |
| G-N3 | S23, G-L3 | S27 adds one unit test to `db.rs`: another connection holds the write lock for the full call. The form is below. | The code of the error shows if the lock comes before the migrations. The test needs no sleep (ST-51) and no race. | R-150; S27 |
| G-N4 | S27 order of triggers | Triggers of one time are read in the order of the JSON names of their kinds: `approach`, `fence_crossing`, `peeking`. R12 makes events in the same order. `Event::new` does not change. | No document requires the saved order, and the kind is the key of a trigger in its event. With R12 an event of the engine is read back equal. | Ties, R-037, R-152; S27, R12 |
| G-N5 | R08, R09, R11 Reqs | Add R-039. | Each step tests its sentence (G-M6). | R08, R09, R11 |
| G-N6 | X17, `changed_pixels` | M03 makes `changed_pixels` of `level.rs` `pub`. | X17 calls it from another crate. The other four functions of X17 have their own rows; `assign` and `Ring` are `pub` already. | M03 |

### Form: test of the write lock (G-N3, S27)

A unit test in `src/db.rs`, only for SQLite, with its own file in a temporary folder, as in `a_copy_shares_the_pool`:

1. A second connection makes the file (`create_if_missing(true)`) and starts a transaction with `begin_with("BEGIN IMMEDIATE")`.
2. `Db::open` gives `database_error`.
3. The second connection rolls back. `Db::open` then gives `Ok`.

| Start of the transaction in `update_sqlite` | Where the call waits | Code in line 2 |
| --- | --- | --- |
| `BEGIN IMMEDIATE` | At the start | `database_error` |
| `BEGIN` | At the first statement of the migrations | `migration_failed` |
| No transaction | At the first statement of the migrations | `migration_failed` |

- The call waits 5 s, the default of `sqlx`, so the test takes 5 s. It has no limit of its own.
- The test passes with the committed code, because it protects code of S23. The tester gives this as the reason.

### New and changed requirements

No row is new.

| Row | Change |
| --- | --- |
| R-150 | Source: add G-N3. Edge case: "write lock of the SQLite file held by another program for more than 5 s: `database_error`" |
| R-152 | Source: add G-N4. Check: add "triggers of one time are read in the order of the names of their kinds" |
| R-037 | Source: add G-N4. Edge case of "R-037, R-038": "triggers in time order, equal times by the name of the kind" |
| Defaults, Ties | Add "Triggers of one event have no ID: equal times are ordered by the name of the kind" |

### Plan rows

"Add" keeps the present list.

| Row | Change |
| --- | --- |
| S27 | Reqs: add R-150. Files: add `crates/store/src/db.rs`. Proof: `cargo test -p yw-store --lib --test event_read --locked` |
| R08, R09, R11 | Reqs: add R-039 |

S27 grows by about 30 lines (estimate).

### Not tested

- The test of G-N3 with `sqlx`. A trial with the SQLite library of Python showed where each start waits. The codes come from the code of `sqlx` 0.9.1 and `db.rs`.

### Documents to change

| File | Change |
| --- | --- |
| `decisions.md` | This revision |
| `standards.md`, `guardrails.md` | No change |
| `architecture.md` | Row `StoreError`: the held write lock. Row "`events.rs` of `yw-store`": the order of triggers |
| `requirements.md` | The rows of "New and changed requirements" |
| `plan.md` | The changed rows, and the notes of S27, R08, R09, R11, R12 and M03 |

## Revision 15: a divided detection step, one log capture for tests, and faults of finished steps (2027-01-02)

The architect made the choices G-P1 to G-P14. D0 to D18, A1 to A46 and the forms of Revisions 12 to 14 do not change, except where "Forms" below says so. Five steps are new in `skeleton` (K34, D20, S30, V14, H56) and one in `motion-level` (M13). No row of a committed step changes. "Read" means the committed code of 0cc64f6 (`skeleton` at step D16). "Tested" means one of two trials on a Mac: a crate in a scratch folder with the lint tables and `clippy.toml` of the workspace, tokio 1.55.1 and tracing 0.1.45 (Clippy with `-D warnings`, three tests, five runs of `cargo test`); or the program go2rtc 1.11.0 of `ci/tools.lock`. In this revision "step D17" is the plan step; D17 alone is the user decision about sizes.

### Decisions

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-P1 | Step D17 too big | Step D17 is divided. D17 loads the model, connects one time, runs each frame and sends the message. The new step D20 connects again and logs a row of faults one time. "Tests of D17 and D20" gives each saved test its step. | The saved tests have 508 lines and the code about 120, above the limit of 600. After the division the estimates are 405 and 210. | Task of the detection service; D17, D20 |
| G-P2 | Log capture written by hand; manifests of D17, E14, E15, H50 | The new step K34 writes `log::capture` of `yw-kit`, before step D17. D17, D20, E14, E15 and H56 use it. No `Cargo.toml` and no lock file changes. K05 keeps it; this replaces "K05 writes it" in G-B17. The test of M11 keeps its own capture. | Each service has `yw-kit`, and `yw-kit` has `tracing` and tokio. The helper has five users (ST-26). `required-tests.toml` accepts code in `log.rs` with a test in `crates/kit/tests/log.rs`. Tested. | Kit functions; K34, K05 |
| G-P3 | Sizes of E13 to X16 | "Sizes" has the new estimates. H50 is divided: the new step H56 has `From<StoreError>` and the log lines of G-L21. The line of a refused request is "a request was refused". No other step is divided. | Only H50 has a high value above 600. The prototype of Revision 12 had no line for a refused request, and the tests of log lines grew most (M11, step D17). | `app.rs` of the API; H50, H56 |
| G-P4 | G-L23 in the detection service | The fault state is for each camera. A frame with removed rows ends a row of frames with no result, and the reverse. `removed` in the line is the number of the first frame of the row. A lost connection gives the line "the frame bus is not there". The wait starts at 1 s again after a connection that gave a frame. G-Q1: the state stays after a lost connection. | One camera with bad frames must not give a line for each frame while another camera is good. The saved tests agree with each of these rules. | Task of the detection service; D20 |
| G-P5 | Lines that the local bus cannot cause | "a message was not sent" (D17, E14, E15) and "the engine gets no detections" (E14) stay in the code and have no test in `skeleton`. | `publish` and `subscribe` of the local bus give no error for these messages. | D17, E14, E15; note of `kit-bus` |
| G-P6 | D19, D16 text | The text of D19 and D16 below. | The code is the rule. Read. | `RegionInput`, `Host` rows |
| G-P7 | S27: row with no trigger; who logs `InvalidRow` | An `events` row with no trigger row is not an event: no read function gives it, and no line reports it. One row that cannot be read makes the call fail with `invalid_row`. The caller logs the error with `reason = ?error`, which has the `Problem`: H56 for each route, E15 for a save, E03 for `open_events`. | `save_event` writes an event and its triggers in one transaction, so such a row comes only from outside the program. `StoreError` has no source for `InvalidRow`, and its `Debug` text has the `Problem`. Read. | R-152; `StoreError` row; H56, E15, E03 |
| G-P8 | S25: higher revision with an earlier first trigger or a changed trigger | The new step S30 makes a higher revision replace `start_us` and all trigger rows. R12 gets no limit. | With the committed code such a revision gives rows that each read refuses with `invalid_row`, and `list_events` then fails for all events. The store must not depend on a rule of the engine. | R-153; `events.rs` row; S30 |
| G-P9 | S26 Refs | The row of S26 stays, because the step is committed. H53 and H55 get `docs/reference/digest/cards/intrusion-rules.md`, which has S1-R268. | Refs serve the tester and the implementer of a step. | H53, H55 |
| G-P10 | V12 text | A scheme that is not in lower case gives `unsupported_address`. An empty address also gives `unsupported_address`; `missing_field` comes from the check of the camera input in the API. | The code is the rule. Read. The text of the error names the three schemes in lower case. | R-180 |
| G-P11 | V12: other ports of go2rtc | The new step V14 adds `"srtp": {"listen": ""}` to the settings. | go2rtc 1.11.0 opens UDP port 8443 on all addresses by default (ST-50). With the new settings it has only the four sockets of "Form: V14". Tested. | R-180; `settings` row; V14 |
| G-P12 | M11 text | The text of M11 below. The reason of "frames were dropped" stays. | The code is the rule. Read. The ring refuses a frame only when the reader holds all three slots of the camera, so the reader is slow in both cases. | Camera task of the motion service |
| G-P13 | M11: old decoder with no more frames | No step. The time limit of A33 ends it: FFmpeg gets `-timeout 5000000` for an address, so it stops after 5 s with no data, and `next_frame` then ends the thread. The motion service does not stop a decoder itself. | `next_frame` blocks, and the trait has no stop. The limit is in the committed arguments. Read. | Camera task of the motion service |
| G-P14 | M11: frames that are not sent have no count; the shift line has no `sent` | The new step M13 in `motion-level` adds `unsent` to the three lines of a stream that ends, and `sent` and `unsent` to the shift line. | ST-37, and the edge case "damaged frame dropped and counted" of R-240. No event is lost, so the step is not in `skeleton`. | R-240; M13 |

### Form: K34 (log lines of a test)

`crates/kit/src/log.rs`:

```rust
pub async fn capture() -> Capture;
#[derive(Debug)]
pub struct Capture { /* private */ }
impl Capture {
    pub fn lines(&self, message: &str) -> Vec<Line>; // the lines with this text, the oldest first
    pub fn all(&self) -> Vec<Line>;                  // all lines, the oldest first
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line { pub level: tracing::Level, pub fields: BTreeMap<String, String> }
```

- The first call makes the subscriber of the process with `tracing::subscriber::set_global_default`, in a `std::sync::Once`. The subscriber is a private type with `impl tracing::Subscriber`. `tracing-subscriber` is not used.
- The lines are in a private `static` with a `std::sync::Mutex`. A poisoned lock is used as it is (`PoisonError::into_inner`).
- One `Capture` lives at a time in a process. `capture` awaits a private `static` `tokio::sync::Mutex<()>` (`const_new`), keeps its guard in the `Capture`, and then removes all lines. Under `cargo test` the tests of one file that use it run one after the other. Under nextest each test has its own process.
- A `Capture` has the lines of all threads, also of `spawn_blocking`.
- `fields` has each field as text. The text of the line has the name `message`.
- If the process has another global subscriber already, `capture` logs one `warn` line "the process has another log subscriber", and the `Capture` has no line.

The subscriber:

```rust
impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().to_owned(), value.to_owned());
    }
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.0.insert(field.name().to_owned(), format!("{value:?}"));
    }
}
impl tracing::Subscriber for Keeper {
    fn enabled(&self, _: &Metadata<'_>) -> bool { true }
    fn new_span(&self, _: &Attributes<'_>) -> Id { Id::from_u64(1) }
    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn event(&self, event: &Event<'_>) { /* a `Fields` visitor, then one `Line` */ }
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}
}
```

| Field in the code | Text in `fields` |
| --- | --- |
| `code = "io_error"` | `io_error`, with no quotes |
| `%camera` | The `Display` text |
| `?error` | The `Debug` text |
| `sent = 3_u64`, `shift_s = -6.5`, `open = true` | `3`, `-6.5`, `true` |

Tests of K34 in `crates/kit/tests/log.rs`, each with `#[tokio::test]`:

| Test | Assertion |
| --- | --- |
| A line has its level and its fields as text | One `warn!` with the five kinds of field above: `lines` gives one line with the level `WARN` and exactly these names and texts, `message` included |
| Lines of other threads are kept | One line each from `spawn_blocking`, from `std::thread::spawn` and from `tokio::spawn`: each is there, and `all` has three lines |
| A new capture starts with no line | One line, drop the `Capture`, `capture` again: `all` is empty. Then 50 lines with `yield_now()` between them: `lines` has 50 |

Rules for a test file that uses `capture`:

- Each test that starts a service calls `capture` before the start and keeps the `Capture` to its end, also when it reads no line. If not, its lines go into the capture of another test.
- A line of a `spawn_blocking` thread can come after the message of the same frame. A test waits for a line with `yield_now()` and `std::thread::yield_now()` before it counts the lines.
- A test asserts the names of all fields of a line. `reason` is a free text: a test asserts a part of it, or only that it is there.

K05 keeps `capture`, `Capture` and `Line`, and adds its tests to `crates/kit/tests/log.rs`. The log marker tests use `all`.

### Forms: detection service

**D19, `host.rs`, as coded**

- `to_frame` takes a box in parts of the region as it was cut in whole pixels. This is the output of `scaling().to_image`, not a box in tensor pixels.
- `to_frame` gives `None` when the box has no area in the frame after rounding to 6 decimals.
- A frame with the format `Device` or `Nv12` gives `unsupported_format`.
- A frame whose number of bytes does not agree with its size gives `invalid_pixels`, also when the region has all of its own bytes.
- The edges are computed from the `f32` value with no tolerance. 0.1 of 640 pixels is slightly above pixel 64 as `f32`, so a right or bottom edge there gives one more pixel.

**D16, `host.rs`, as coded**

- `load` looks for the adapter first, then checks the family. A family with no adapter gives `Unavailable`. A family with an adapter and no decoder gives `Unsupported`.
- A frame with no region and `full_frame` false gives an empty `Found` and no run, also when its format is not `rgb24`. Step D17 then sends a message with no detection.
- A box that has no area after the change to the full frame counts in `removed`.

**D17, `run.rs`**: the form of Revision 12, with these limits until D20:

- The task connects one time. When `FrameReader::connect` or `next()` gives an error, it logs "the frame bus is not there" and ends.
- Each frame with no result logs "a frame has no result". Each frame with removed rows logs "rows of the model were removed". The tests of D17 must not assert the number of these lines, because D20 changes it.
- The message has `at` = `clock.now()` and the device of `Parts`.
- The test keeps a `Capture` of K34 in its rig in place of `Capture`, `LOG` and `ONE` of the saved file.

**D20, `run.rs`**

- Connection: after an error of `connect` or of `next()`, the task logs "the frame bus is not there" with `code` and `reason`, waits, and connects again. The waits are 1, 2, 4, 8, then 10 s (G-L5). After a connection that gave one frame or more, the wait is 1 s again.
- Fault state, one for each camera: no fault, no result with a code, or removed rows.

| Frame | Line | New state |
| --- | --- | --- |
| `find` gives an error, and the state is not "no result" with this code | "a frame has no result" with `camera`, `code`, `reason` | No result with this code |
| `find` gives an error, and the state has this code | None | The same |
| `removed` above 0, and the state is not "removed rows" | "rows of the model were removed" with `camera`, `removed`, `code` = `invalid_row` | Removed rows |
| `removed` above 0, and the state is "removed rows" | None | The same |
| A result with `removed` 0 | None | No fault |

- A frame with removed rows has a result, so its message is sent.
- A shutdown ends the task and drops the registry and the loaded model.

**Tests of D17 and D20**: the functions of the saved file `detect.rs`. Both steps have `services/detection/tests/detect.rs`.

| Test | Step | Adapter |
| --- | --- | --- |
| `each_frame_gives_a_message_with_its_time_and_boxes` | D17 | CPU |
| `a_model_that_does_not_load_ends_the_task` | D17 | Fake |
| `a_row_of_nv12_frames_gives_no_message_and_one_line` | D20 | CPU |
| `each_kind_of_fault_has_its_line_and_a_lost_thread_ends_the_task` | D20 | Fake |
| `the_service_connects_again_after_the_waits_until_a_shutdown` | D20 | Fake |

- D17 takes the helpers that its two tests use: the rig, `message`, `no_message`, `ended`, `until`, `settle`, `frame`, `logged`, and the fake adapter with its `load` field. D20 adds `Act`, the list of acts and the count of runs to the fake adapter.
- In step D17 the run of the fake model gives no row.

### Forms: store

**S27, as coded**

- The `SELECT` joins the triggers. An `events` row with no row in `event_triggers` is left out: `find_event` gives `None`, and `open_events` and `list_events` do not have it. No line reports it.
- One row that cannot be read as an `Event` makes the full call fail with `invalid_row`. No read function leaves a bad event out.

**S30, `src/events.rs`**: `save_event` of a higher revision.

- The statement of S25 also sets `start_us = excluded.start_us`.
- When the statement added or changed the row, `DELETE FROM event_triggers WHERE event_id = $1` runs before the triggers are written. The write of a trigger keeps `ON CONFLICT (event_id, kind) DO NOTHING` (ST-36). All is in the transaction of S24.
- `camera_id` and `track` stay: the ID of an event comes from them.
- `saved_us`, `mark` and `images_deleted_us` stay, as in S25.
- The doc comment of `save_event` says "and it replaces the start and all triggers" in place of "and it adds only the triggers of new kinds".

Tests of S30 in `crates/store/tests/event_revisions.rs`. The two committed tests do not change.

| Case | Result of `find_event` |
| --- | --- |
| Revision 2 has a trigger of a new kind that is earlier than the saved start | Revision 2, with the new start. `list_events` with `from` at the new start has it |
| Revision 2 has another time for the saved kind | Revision 2 |
| Revision 2 does not have a kind of revision 1 | Revision 2; the kind is gone |
| After revision 2, revision 1 with other triggers | Revision 2 |

### Forms: stream service

**V12, as coded**

- `settings` compares the start of an address as it is. `RTSP://`, `Rtsp://`, `RTSPS://` and `ONVIF://` give `unsupported_address`.
- An empty address gives `unsupported_address`.

### Form: V14

```json
{"api":{"listen":"127.0.0.1:1984"},"rtsp":{"listen":"127.0.0.1:8554"},"srtp":{"listen":""},"webrtc":{"listen":"127.0.0.1:8555"},"streams":{"<camera>_high":["<address>"],"<camera>_low":["<address>"]}}
```

| Part of go2rtc 1.11.0 | Default | With these settings |
| --- | --- | --- |
| `api`, `listen` | `:1984`, TCP | 127.0.0.1, TCP |
| `api`, `tls_listen` and `unix_listen` | None | None |
| `rtsp`, `listen` | Set by the settings | 127.0.0.1, TCP |
| `webrtc`, `listen` | `:8555`, TCP and UDP | 127.0.0.1, TCP and UDP |
| `srtp`, `listen` | `:8443`, UDP, all addresses; it receives video from HomeKit cameras | None |
| `rtmp`, `listen` | None | None |
| `homekit`, `wyoming` | No listener without their own section | None |

- The defaults come from the source of go2rtc 1.11.0 (`internal/api`, `internal/webrtc`, `internal/srtp`, `internal/rtmp`, `internal/homekit`, `internal/wyoming`). An empty `listen` of `srtp` makes its start function return.
- Tested: go2rtc 1.11.0 with these settings and other port numbers has four sockets, all on 127.0.0.1: TCP for `api`, `rtsp` and `webrtc`, and UDP for `webrtc`.
- V14 changes the helper `with_streams` of `services/stream/tests/go2rtc.rs`, and adds the four addresses of "V12, as coded" to the list of refused addresses. The second part passes before the code; the tester gives this as the reason.
- A new version of go2rtc in `ci/tools.lock` needs this check again.

### Forms: motion service

**M11, `run.rs`, as coded**

| Item | Behaviour |
| --- | --- |
| `shift_s` | The delay of the frame minus the delay of the first frame. Above 0: the frame time fell behind the clock. Below 0: the frame time went ahead |
| `sent` | Only the frames that `FrameWriter::send` accepted |
| A frame that `send` refuses | One line "a frame was not sent" for a row of one code. A new code gives a new line, also after the stream is opened again. Not counted until M13 |
| "no adapter decodes video" | One time for each camera. Its task ends, and the camera gets no frame until the service starts again |
| A file that fails | Not tried again. The task ends with "the stream stopped" |
| After a shift | The task leaves the old decoder and opens the stream again after the wait. The old decoder ends at its next frame, or when FFmpeg stops (G-P13) |
| "frames were dropped" | `count` is the rise of `FrameWriter::dropped()`: frames that a newer frame replaced, and frames that the ring refused because the reader held all three slots of the camera |

**M13, `run.rs`** (chain `motion-level`)

| Line | Fields after M13 |
| --- | --- |
| "the stream ended" | `camera`, `sent`, `unsent` |
| "the stream stopped" | `camera`, `sent`, `unsent`, `code`, `reason` |
| "the decode thread stopped" | `camera`, `sent`, `unsent`, `reason` |
| "the stream time left the clock" | `camera`, `sent`, `unsent`, `shift_s` |

- `unsent` is the number of frames of this stream that `FrameWriter::send` refused. The frame that shows a shift is in neither number.
- Tests in `services/motion/tests/decode.rs`: a fake adapter gives two good frames, one frame with a wrong number of bytes, and the end: the line "the stream ended" has `sent` 2 and `unsent` 1. The test of the shift also asserts `sent` and `unsent` of its line.

### Forms: API service

**H50**: the form of Revision 12 without `From<StoreError>` and without the log lines. `ApiError(pub Problem)` has `Clone`, `Debug` and `IntoResponse`. Its tests: `/nothing` and `/api/v1/nothing` give 404 with a `Problem` and the content type `application/problem+json`; an `ApiError` with the status 422 gives that status and its `Problem` as the body; the service starts and stops. The status 405 has its test in H53, which is the first step with a route.

**H56, `app.rs`**

| Case | Line | Level, fields |
| --- | --- | --- |
| `ApiError::from(StoreError)` | "the store did not do a call" | error: `code` = the code of the error, `reason` = `?error` |
| An `ApiError` with a status from 400 to 499, other than 404 and 405, becomes an answer | "a request was refused" | warn: `code`, `status` |
| Status 404 or 405 | None | - |
| Status 500 or more | None from the answer. The code that makes the error logs it | - |

- `From<StoreError>` gives the status 500, the code of the error and the `detail` "The database did not do the call."
- For `InvalidRow` the `reason` has the `Problem` of the row (G-P7).
- No line has a part of the request.
- Tests in `services/api/tests/api_errors.rs`: `StoreError::InvalidRow(Problem::new("invalid_event", 422, ...))` gives 500 `invalid_row` and one `error` line whose `reason` has `invalid_event`; a `database_error` from `Db::open` of an absent folder gives 500 `database_error` and one line; a `Problem` with 422 gives one `warn` line with `code` and `status` = `422`; 404 and 405 give no line.

### Sizes

Lines that `step.sh` counts: code and tests, not lock files, `docs/api/*.json` and binary fixtures.

- Code: the prototype of Revision 12, plus the parts that it does not have.
- Tests: 150 lines of helpers for a test that starts a service, 30 for each case, 20 for each log line. For D17 and D20: the saved file.
- High value: the sum times 1.25.
- For D16, M11, D19 and the undivided step D17 this method gives 440, 660, 410 and 600 lines. They have 404, 560, 364 and about 630.

| Step | Code | Tests | Sum | High value | Revision 12 |
| --- | --- | --- | --- | --- | --- |
| K34 | 100 | 60 | 160 | 200 | - |
| D17 | 100 | 305 | 405 | 450 | 220 |
| D20 | 45 | 165 | 210 | 265 | - |
| S30 | 15 | 130 | 145 | 180 | - |
| V14 | 5 | 25 | 30 | 40 | - |
| E13 | 75 | 55 | 130 | 165 | 100 |
| E14 | 85 | 370 | 455 | 570 | 150 |
| E15 | 90 | 310 | 400 | 500 | 160 |
| E16 | 25 | 260 | 285 | 355 | 90 |
| H50 | 185 | 180 | 365 | 455 | 220 |
| H56 | 40 | 220 | 260 | 325 | - |
| H51 | 212 | 45 | 257 | 320 | 200 |
| H52 | 198 | 20 | 218 | 275 | 200 |
| H53 | 100 | 330 | 430 | 540 | 480, with `events.json` |
| H55 | 90 | 345 | 435 | 545 | 230 |
| W31 | 214 | 0 | 214 | 214 | 214 |
| W32 | 60 | 190 | 250 | 310 | 100 |
| W33 | 95 | 230 | 325 | 405 | 160 |
| X15 | 160 | 180 | 340 | 425 | 210 |
| X16 | 15 | 100 | 115 | 145 | 60 |
| M13 | 15 | 60 | 75 | 95 | - |

- Without the division, H50 has a sum of 585 and a high value of 730.
- A step is divided when its high value is above 600. E14 has the largest value, 570.
- The manifests of `yw-detection`, `yw-engine`, `yw-api` and `yw-pipeline` have each crate that the forms need. Read.

### New and changed requirements

No row is new.

| Row | Change |
| --- | --- |
| R-152 | Source: add G-P7. Check: add "an `events` row with no trigger row is not read" |
| R-153 | Source: add G-P8. Check: add "a higher revision replaces the start and all triggers, also when its first trigger is earlier, when a trigger of a saved kind has changed, and when a kind is gone" |
| R-180 | Source: add G-P10, G-P11. Check: add "a scheme that is not in lower case, and an empty address, give `unsupported_address`; the settings have `srtp` with an empty `listen`" |
| R-240 | Source: add G-P14. Check: add "the line of a stream that ends, and the shift line, have the numbers of sent and of refused frames" |
| Edge cases, "R-152, R-153", column Inv | "`events` row with no trigger row: not read" in place of "D" |
| Edge cases, "R-180, R-187", column Inv | Add "in the go2rtc settings, another scheme, a scheme not in lower case or an empty address: `unsupported_address`" |

### Plan rows

"Add" keeps the present list. The new rows of `skeleton` come after D16, in this order with the changed rows: K34, D17, D20, S30, V14, E13 to E16, H50, H56, H51 to X16.

| ID | Chain | Step | Reqs | Files | Uses | Refs | Proof |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K34 | skeleton | Give a test the log lines of its process | - | crates/kit/src/log.rs, crates/kit/tests/log.rs | - | - | `cargo test -p yw-kit --test log --locked` |
| D20 | skeleton | Continue after a fault of a frame or of the frame bus | R-261 | services/detection/src/run.rs, services/detection/tests/detect.rs | crates/framebus/src/unix.rs#FrameReader, crates/framebus/src/unix.rs#FrameWriter, crates/kit/src/clock.rs#Clock, crates/kit/src/log.rs#capture, services/detection/src/host.rs#Host, crates/adapter-api/src/report.rs#AdapterError, tests/fixtures/models/ | docs/reference/digest/cards/video-to-alert-pipeline.md | `cargo test -p yw-detection --test detect --locked` |
| S30 | skeleton | Replace the triggers of an event with those of a higher revision | R-153 | crates/store/src/events.rs, crates/store/tests/event_revisions.rs | crates/store/src/db.rs#Db, crates/store/tests/common/mod.rs, crates/types/src/event.rs#Event | docs/reference/digest/cards/health-and-alert-delivery.md | `cargo test -p yw-store --test event_revisions --locked` |
| V14 | skeleton | Close the SRTP port of go2rtc | R-180 | services/stream/src/go2rtc.rs, services/stream/tests/go2rtc.rs | - | docs/reference/digest/cards/security-and-privacy.md | `cargo test -p yw-stream --test go2rtc --locked` |
| H56 | skeleton | Log the refused requests of the API | - | services/api/src/app.rs, services/api/tests/api_errors.rs | services/api/src/app.rs#ApiError, crates/store/src/db.rs#StoreError, crates/store/src/db.rs#Db, crates/types/src/problem.rs#Problem, crates/kit/src/log.rs#capture | docs/reference/digest/cards/services-architecture.md | `cargo test -p yw-api --test api_errors --locked` |
| M13 | motion-level, before M04 | Count the frames that the frame bus refuses | R-240 | services/motion/src/run.rs, services/motion/tests/decode.rs | crates/framebus/src/unix.rs#FrameWriter | docs/reference/digest/cards/video-to-alert-pipeline.md | `cargo test -p yw-motion --test decode --locked` |

| Row | Change |
| --- | --- |
| D17 | Uses: add `crates/kit/src/log.rs#capture`, `crates/adapters/cpu/src/lib.rs#register`, `crates/adapter-api/src/registry.rs#Registry`, `crates/adapter-api/src/infer.rs#InferenceAdapter`, `crates/adapter-api/src/report.rs#AdapterError`, `crates/types/src/topic.rs#TopicFilter` |
| E14, E15 | Uses: add `crates/kit/src/log.rs#capture` |
| H50 | Uses: remove `crates/store/src/db.rs#StoreError` |
| H53, H55 | Refs: add `docs/reference/digest/cards/intrusion-rules.md` |

- `chains.sh --check --strict` passes with these rows: 144 chains, 477 steps, 96 in `skeleton`, 14 waves, critical path 181.
- H56 has no requirement row. Its tests prove the row Log of Defaults in `requirements.md`.

### Notes of later chains

| Chain | Note |
| --- | --- |
| `kit-bus` (K05) | K05 keeps `capture`, `Capture` and `Line` of K34 (G-P2) |
| `kit-bus` (K03) | The first test with a broker that is stopped asserts the line "a message was not sent" of one service (G-P5) |
| `rules-event` (R12) | The store accepts each higher revision (G-P8). G-N4 stays |
| `engine-live` (E03) | An error of `open_events` is logged with `reason = ?error` (G-P7) |
| `motion-level` (M13) | `unsent`, and `sent` in the shift line (G-P14) |
| `api-live`, to decide before the chain starts | go2rtc 1.11.0 has two public STUN servers as the default of `webrtc.ice_servers`. The chain decides if the settings get an empty list (ST-50) |

### Not tested

- K34 in `yw-kit`, and with a service. The trial crate has the same code and lints.
- S30 with `sqlx` on SQLite and PostgreSQL.
- The state of each camera of G-P4 with two cameras. The saved tests of the faults have one camera.
- The time limit of G-P13 with go2rtc and a camera that stops. The argument is in the committed code of A33.
- go2rtc with an empty `ice_servers` list.
- H56, and H50 without `From<StoreError>`.
- M13.

### Documents to change

| File | Change |
| --- | --- |
| `decisions.md` | This revision. G-B17: add "changed by G-P2". G-L8: add "changed by G-P11". Row S25 of "Forms: store" of Revision 12: add "changed by G-P8" |
| `standards.md`, `guardrails.md` | No change |
| `architecture.md` | The list of decision IDs at the top. Kit functions: `log::capture` (K34). "Rust interfaces of `skeleton`": the paragraph above the table; a new row for `capture`; the rows `StoreError`, "`events.rs` of `yw-store`", "`CameraStreams`, `settings`", "Camera task of the motion service", `RegionInput`, "`Host`, `Found`", "Task of the detection service", "`app.rs`, `openapi.rs` of the API" |
| `requirements.md` | The list of decision IDs at the top. The rows of "New and changed requirements" |
| `plan.md` | The new and changed rows. Notes of K34, D17, D20, S30, V14, H50, H56, M13, S26, K05, K03, R12, E03 and `api-live`. The sizes. The output of `chains.sh` under Waves |

## Revision 16: gaps of D20 to W33, the stop of the event engine, route files, and the pipeline steps (2027-01-02)

The architect made the choices G-Q1 to G-Q13. D0 to D18, A1 to A46 and the forms of Revisions 12 to 15 do not change, except where "Forms" below says so. One step is new in `skeleton` (A34, before X15). Eight steps are new in other chains: E18, E19 and E20 in `engine-run`; H57 and H58 in the new chain `api-groups`; C30 in the new chain `types-contract`; W35 in the new chain `web-answers`; W34 in the new chain `web-time`. No committed step is built again. The row of W32 changes only in its Reqs. "Read" means the committed code of c3b7693 (`skeleton` at step W33). "Tested" means one of four trials on a Mac with the programs of `ci/tools.lock`: a prototype of X15 and X16 on a scratch copy of c3b7693 (Clippy with `-D warnings` for the library, `cargo test`); the same copy with the correction of A34; an empty route description in `routes/session.rs` of that copy; or Node 22.16 for a time text.

### Decisions

| ID | Closes | Decision | Reason | Documents and steps |
| --- | --- | --- | --- | --- |
| G-Q1 | D20, G-P4: fault state after a lost connection | The fault state of a camera lives as long as the task. A lost connection of the frame bus does not end a row: after a new connection, a frame of the camera with the same fault gives no second line. | The code is the rule. Read. The fault is of the frames of the camera; the line "the frame bus is not there" reports the connection. | Task of the detection service |
| G-Q2 | S25, S30 Refs | The rows of S25 and S30 stay, because the steps are committed (as G-P9). E05 and L01 get `docs/reference/digest/cards/cluster-and-failover.md`, which has S1-X48. | Refs serve the tester and the implementer of a step. Each other step with a requirement from S1-X48 is committed (C08) or has a card with the item (K13, E12, L14, H46, Q15, O16, X13). | E05, L01 |
| G-Q3 | E14: Defaults, bad message; comment of `tracks` | Defaults: a bad message is ignored, with one `warn` line that has the topic and the code, and no value of the message. E14 is the rule for `skeleton`: one line for each message, and no count. E05 adds the count and one line for a row of messages ("Form: E05"). E02 changes the comment of `tracks` in `lib.rs` to "Track messages and saved tracks." | The code is the rule. Read. The `detail` of a refused message can name a place in the input, so the line has the code only. R-289 needs a count that a test can read. | Defaults; R-289; `live`, `tracks` row; E05, E02 |
| G-Q4 | E15: stop, restart, queue with no limit, event that cannot be saved | Three new steps in `engine-run`, before E17. E18: the queue has at most 1,000 events (start value), and the lines show how many wait. E19: `EventQueue::close` saves and sends the waiting events for 5 s at most (start value) and logs each lost event. E20: the start sends the message of each open event again. E17 calls `close` before it stops. An event that cannot be saved keeps its place: no event is put aside. | ST-37. S1-R167 has its purpose only if a saved event also gets its message; receivers accept a message two times (R-418, Defaults Repeat). The statements of `save_event` bind only texts and numbers that both databases accept, so one event that fails alone is a fault of the program. To put it aside by a guess can lose an alert; to keep it loses none while the program runs, and a stop logs it. D5 and D10 do not change. | R-291, R-292, R-293; `EventQueue` row; E18, E19, E20, E17, E03 |
| G-Q5 | H50: ST-55; a status that is not valid; H56 | ST-55 is for text that a person reads in a page, an alert or a push message. The `detail` of a `Problem` and the text of an error type are for a developer: the code that finds the fault writes them, and no page shows them. As coded, a `Problem` with a number that `StatusCode::from_u16` refuses is answered with 500, with its body as it is and with no line. H03 changes this: a number that is not from 400 to 599 gives 500 and one `error` line. | `app.rs`, `routes/events.rs` and the error types of the crates agree with the new text. Defaults, Error text: the pages show their own text for each code (G-G5). G-L21: a 5xx answer is logged where it is made, and only the answer finds this fault. | ST-55; `app.rs` row; H03 |
| G-Q6 | H52: file of each address | "Files of the route groups" in `architecture.md` gives each address its file, its base and its contract file. `/live` is in `video.rs`, with its handler in `src/live.rs`. `/worker/...` is in `workers.rs`, in the contract `jobs`. `internal.rs` and `enrich.rs` have the base `/internal/v1`; H18 takes them out of `routes::router()`. `/settings` gets a row in the HTTP API table. The new chain `api-groups` (H57, H58) gives each route file its description and its contract file, and gives `groups()` all names. | Each API step has its route file and its contract file in its Files, and not `openapi.rs`, so that chains share no file (D-41). The committed `groups()` has one name, and the committed `routes::router()` puts all groups below `/api/v1`. Tested: an empty description. | HTTP API; R-323; H57, H58, H16, H18; notes of H05, H48, H49 |
| G-Q7 | H53: `end` not in `required`; Rust link in the text of `EventId` | The new step C30 (chain `types-contract`) gives `end` of `Event` `#[schema(required)]`, and gives `EventId` a comment with no link. `docs/api/events.json` changes in the same step. W14 makes `gen/events.ts` again. Rule for all groups: a field that is `null` when it is not set is always in the answer and in `required`; no description has a Rust link. | The API always sends `end`. A contract file is for a reader with no Rust. `skeleton` does not need the step for its review: the API and the file agree, and the page accepts both forms. | R-330; `Event` row; C30, W14, H14, H57 |
| G-Q8 | H55: cases of the query | The text of "Form: H55, as coded". H14 adds the cases to `event_pages.rs`. | The code is the rule. Read. H14 is the first step that changes `routes/events.rs` again. | R-330; `EventList` row; H14 |
| G-Q9 | W32: form of the client; Reqs | The text of "Form: W32, as coded". The Reqs of W32 become `-`: its tests prove the form of G-L22. The new step W35 (chain `web-answers`) makes `listEvents` give `unknown_answer` for a 2xx answer with no list `items`. | The code is the rule. Read. The Reqs column serves the review, which has not run; W33 proves the reason and the zone of R-522, and W14 the other parts. With the committed code such an answer reaches the page, which then reads `items` of it and shows nothing. | R-522; W32, W35 |
| G-Q10 | W33: texts; `Events.test.tsx` in W14; hub time zone | The text of "Form: W33, as coded". W14 gets `Events.test.tsx`, `client.ts` and `client.test.ts`. The new step W34 (chain `web-time`) shows the start of each event in the hub time zone. Until W34 the list uses the time zone of the browser, with its name in the text. | The code is the rule. Read. W14 changes the paragraphs that the committed tests compare, and it needs new calls of the client. The hub time zone comes from the settings route of H13, which `skeleton` does not have. | Defaults Time; R-535; W14, W34; notes of C04, H13 |
| G-Q11 | X15: form against the finished code | "Form: X15" of this revision replaces part X15 of Revision 12. | Part X15 did not give the camera, the error type, the source of FFmpeg and of ONNX Runtime, and the way to know that the engine takes detections. Tested: the committed code gives the event of Revision 12. | X15 |
| G-Q12 | X16: form against the finished code | "Form: X16" of this revision replaces part X16 of Revision 12. A third case is new: a clip that gives no frame is an error with the name of its file. | Edge case "damaged clip" of R-620 had no step. Tested. | R-620; X16 |
| G-Q13 | X15, X16: the load of the model has no end | The new step A34, before X15: the CPU adapter starts one program at a time. | Found in the prototype. On a Mac, `free_memory` runs `vm_stat` and reads its output to the end. A program that another thread starts in the same moment gets a copy of that pipe. In the pipeline this program is FFmpeg, which does not end before the clock moves, and the clock does not move before the model is loaded. Tested: 5 of about 150 runs of two pipelines had no end without A34, and none of 400 with it. `skeleton` must have the step: without it the checks of X15 and X16 can wait with no end. | R-104; `sys.rs` row; A34 |

### Forms: committed steps, as coded

**D20, `run.rs` (G-Q1)**: the map of the fault states is made one time, before the first connection. A connection that is lost and made again does not change it.

**E14, `live.rs` (G-Q3)**: each refused message gives the line "a message was refused" with `topic` and `code`. Each late message gives the line "a message was ignored" with `topic` and `code` = `late_message`. No line has `reason`. There is no count. E05 changes the number of lines.

**H50 and H56, `app.rs` (G-Q5)**

| Text in `services/api/` | Place | Kind |
| --- | --- | --- |
| "The address does not exist.", "The address does not have this method.", "The database did not do the call." | `app.rs` | `detail` of a `Problem` |
| "The query must have each parameter one time.", "`limit` must be a whole number.", "`limit` must be from 1 to 200.", "`cursor` must be the `next_cursor` of a page." | `routes/events.rs` | `detail` of a `Problem` |

- No page shows `detail`. The client of W32 keeps only the code.
- `IntoResponse`: `StatusCode::from_u16` accepts 100 to 999. Another number gives the status 500. The body is the `Problem` as it was made, with its own number. There is no log line until H03.

**H55, `routes/events.rs` (G-Q8)**

| Query | Result |
| --- | --- |
| A parameter that the route does not know, also two times | Ignored |
| `limit=%2B5`, `limit=005` | 5 rows |
| `limit=+5` | `invalid_type`: `+` in a query is a space |
| `limit=-0` | `out_of_range` |
| `limit` and `cursor` are both bad | One `Problem`: that of `limit` |
| A known parameter two times, and another one is bad | One `Problem`: "The query must have each parameter one time." |

- The order of the checks is: a known parameter two times, then `limit`, then `cursor`.
- The description of the route lists the answers 200, 400, 422 and 500, the last three with the content type `application/problem+json`.

**W32, `client.ts` (G-Q9)**

| Item | Behaviour |
| --- | --- |
| `ApiError` | `name` = "ApiError", `message` = the code, `code`. It has no other field: `detail`, `title`, `status` and `fields` of a `Problem` are not kept |
| A body that stops after the headers | `no_connection`: the read of the text is in the same `try` as `fetch` |
| A 2xx answer with JSON of another form | Given to the caller as it is, until W35 |
| A status that is not 2xx, with a `Problem` | The code of the `Problem`. The status is not used |
| Stop of a request | None. `listEvents` takes no `AbortSignal`. A page that has ended ignores the answer |
| Query | `?cursor=` and the cursor through `encodeURIComponent`. An empty cursor gives no query |

**W33, `Events.tsx` (G-Q10)**

| Item | Behaviour |
| --- | --- |
| Text of the time | `new Intl.DateTimeFormat("en", {dateStyle: "medium", timeStyle: "full"})` of the start, in the time zone of the browser, with the name of the zone. W34 changes the zone |
| `dateTime` of `time` | `toISOString()` of the start in milliseconds: UTC |
| Order in a `li` | `h2` with the time; one `p` for each trigger, in the order of `triggers[]`; then one `p` with the zones |
| Zones line | "Zones: " and the names of the zones of the triggers, in the order of `triggers[]`, each name one time, with ", " between them. Two zones with the same name give the name one time |
| Open event | The same entry. No text tells that the event is open |
| Order of the events | That of the answer |
| Next page | Not asked for. W14 adds the control |

### Form: A34 (G-Q13)

`crates/adapters/cpu/src/sys.rs`:

```rust
/// Starts a program. One start runs at a time in this process.
pub(crate) fn start_program(command: &mut Command) -> io::Result<Child>;
```

- `start_program` holds a private `static` `std::sync::Mutex<()>` during `command.spawn()`. A poisoned lock is used as it is.
- `free_memory` on a Mac: `vm_stat` with `stdin` and `stderr` null and `stdout` piped, through `start_program`, then `wait_with_output()`. The result is the same as before.
- `start` of `decode.rs` starts FFmpeg through `start_program`. Its log line and its errors do not change.
- Cause: macOS has no call that makes a pipe closed for new programs in one operation. The standard library makes the pipe and then sets this mark, so a program that another thread starts between the two gets the pipe. Linux is not affected, and `free_memory` starts no program there.
- Limit: a program that another crate starts in the same process is not covered. In `skeleton` only the CPU adapter starts programs.

Test in `crates/adapters/cpu/tests/program_start.rs`, one `#[test]`:

1. The test writes a script `wait.sh` into a temporary folder: `#!/bin/sh`, then `exec /bin/sleep 120`, with the mode 0755. `CpuDecode::new` gets its path. The script takes the arguments of FFmpeg, writes nothing, and does not end during the test.
2. A thread that is not scoped does the work and sends the number of started programs at its end. In a `thread::scope`, 4 threads each call `open` 100 times (a file `no.mp4` of the folder, 320 x 180, `rgb24`) and keep each frame source, and 4 other threads each call `report(None)` 100 times. Then the frame sources are dropped.
3. The test waits for the number with `recv_timeout` of 60 s. No number gives the failure "a started program holds a pipe of another program". The number must be 400.

- Without A34 on a Mac, a report waits for a program that the test keeps, or the drop of a frame source waits for the log of a program that another one holds. Tested: without the lock 6 of 8 runs fail; with the lock 8 of 8 pass, each in less than 1 s.
- On Linux the test passes with and without the code. The tester gives this as the reason, and on a Mac runs the test more than one time to see the failure.
- After a failure the programs end by themselves after 120 s.

### Form: X15 (G-Q11)

`tests/pipeline/src/lib.rs`. The manifest of `yw-pipeline` has each crate that the form needs; no `Cargo.toml` and no lock file changes.

```rust
/// The time of the clock at the start: 2026-01-01T00:00:00Z.
pub const START: i64 = 1_767_225_600_000_000;
/// The camera of the clip.
pub const CAMERA: &str = "018f0000-0000-7000-8000-000000000003";

#[derive(Debug, thiserror::Error)]
pub enum PipelineError { NoTool(&'static str), Start(String), NoBus }

pub struct Pipeline { pub router: axum::Router, pub bus: Bus, /* private */ }
impl Pipeline {
    pub async fn start(clip: PathBuf, zones: Vec<Zone>) -> Result<Self, PipelineError>;
    pub async fn next_tracks(&mut self) -> Result<Message<TracksMessage>, PipelineError>;
}
```

| `PipelineError` | Text | Case |
| --- | --- | --- |
| `NoTool` | The name, then " is absent: run `bash ci/tools.sh`, then `eval \"$(bash ci/tools.sh --env)\"`" | "FFmpeg": `YW_TOOLS` is not set. "ONNX Runtime": `ORT_DYLIB_PATH` is not set (ST-59) |
| `Start` | "the pipeline did not start: {0}" | An error of the database, the bus, the frame bus or a fixed value |
| `NoBus` | "the bus is gone" | The subscription ended |

| Value | Form |
| --- | --- |
| Device, model, probe camera | `018f0000-0000-7000-8000-000000000001`, `...0002`, `...0008` |
| Database | `sqlite://<temporary folder>/pipeline.db`. The pipeline keeps the folder |
| Bus, clock | `Bus::local()`, `Clock::set` at `START`. Each service gets a copy |
| Order of the start | `TopicFilter::CameraTracks` is subscribed; then stream, API (`router`, then `run::start`), engine, the probe, motion, detection |
| Probe | The engine subscribes in its task, and the local bus keeps no message. `start` publishes `DetectionsMessage` with no detection on `Topic::CameraDetections` of the probe camera, with `frame_time` 1, 2, ..., and `yield_now()` after each, until a tracks message is there. Then it starts motion and detection. This is the method of `ready` in `services/engine/tests/live.rs` |
| Motion | `FrameWriter::bind` of `<temporary folder>/frames.sock`. A registry with only `CpuDecode::new(<YW_TOOLS>/bin/ffmpeg)`. One `CameraInput`: `CAMERA`, `StreamSource::File(clip)`, 320 x 180 |
| Detection | A registry from `yw_adapter_cpu::register`. `frames` is the path of the socket. Model: `tests/fixtures/models/bright_block.onnx` from `CARGO_MANIFEST_DIR`, `Yolo26`, 160 x 160, output `output`, label `person`, `score_low` 0.1 |
| `next_tracks` | Waits for the next message of `Topic::CameraTracks(CAMERA)`, passes over the answers to the probe, and then moves the clock by 100 ms. So the motion service sends the next frame only after the tracks of this one, and no frame is dropped |
| Stop | A drop of the `Pipeline` drops the five task sets |

- The zones of a test have the camera `CAMERA`.
- `Pipeline` has no `Debug`, because `Router` and the task sets have no useful text.
- A doc comment writes the name of the program as `` `FFmpeg` ``; Clippy refuses it without the marks (`doc_markdown`).

Test in `tests/pipeline/tests/clip_to_event.rs`, one `#[tokio::test]` with one thread. Each wait has a limit of real time with `yield_now()` and `std::thread::yield_now()`, as `within` of `services/engine/tests/live.rs`.

1. `capture()` of K34 first; the test keeps it.
2. Zones from JSON: door `...0005`, name "Front door", x 0.9 to 1.0; approach area `...0006`, name "Path", x 0.05 to 0.9, with this door; both y 0.1 to 1.0.
3. `Pipeline::start` with `tests/fixtures/clips/block.mp4`; then `bus.subscribe(TopicFilter::Event)`.
4. 30 calls of `next_tracks`. Message n (from 0) has `frame_time` = `START` + n x 100,000 and one track: ID `<CAMERA>_1767225600000000`, label `person`, score 0.9, box left (26 + 6n) / 320, right (58 + 6n) / 320, top 60 / 180, bottom 124 / 180, each with the tolerance 0.001.
5. One `EventMessage` on `Topic::Event`: `state` open, `revision` 1, `kinds` `[approach]`, `start` 1,767,225,601,500,000, `end` none, `reason` "Person in the approach area for 1 second, moving nearer to the door.", and the track of line 4.
6. `GET /api/v1/events` with `tower::ServiceExt::oneshot`: status 200, `next_cursor` `null`, one item:

| Field | Value |
| --- | --- |
| `id` | `10fdc1c8-bb51-8635-ade2-0dc6494a8f9f`, which is `EventId::for_track(CAMERA, START)` |
| `camera_id`, `track` | `CAMERA`, `<CAMERA>_1767225600000000` |
| `revision`, `start`, `end` | 1, 1,767,225,601,500,000, `null` |
| `triggers` | One: `kind` `approach`, `at` = `start`, `score` 0.9, the `reason` of line 5, `zone` = `{id: ...0006, kind: approach, name: "Path"}` |
| `path` | 8 points, at `START` + 0, 200,000, ..., 1,400,000, each with the box of its frame (n = 0, 2, ..., 14) |

7. The log has no line at the level `warn` or `error`, and one `info` line "the stream ended" with `sent` = `30`.

Tested: the prototype has 205 lines in `lib.rs`, and the values above are its output.

### Form: X16 (G-Q12)

`tests/pipeline/src/lib.rs`: `PipelineError` gets `Clip(String)`, "the clip {0} gives no frame", with the name of the file and not its folder. Before it starts a service, `start` opens the clip with `CpuDecode` in `spawn_blocking` (`FrameSpec` with `CAMERA`, `START`, 320 x 180, `rgb24`) and asks for one frame. A result that is not a frame gives `Clip`.

Tests in `tests/pipeline/tests/other_clips.rs`, each with `capture()` first:

| Test | Clip | Door, x | Assertions |
| --- | --- | --- | --- |
| A block that does not move | `still.mp4` | 0.9 to 1.0 | 30 tracks messages with one track each; then 2,000 times `yield_now()` and `std::thread::yield_now()`; no message on `TopicFilter::Event`; `GET /api/v1/events` gives `{"items": [], "next_cursor": null}` |
| A block that moves away from the door | `block.mp4` | 0.0 to 0.05 | The same |
| A clip that gives no frame | A file `damaged.mp4` with the text "this is not a video", and an absent file `absent.mp4`, both in a temporary folder | 0.9 to 1.0 | `start` gives an error with the text "the clip damaged.mp4 gives no frame", and the same with `absent.mp4` |

- The approach area is x 0.05 to 0.9 in each test.
- `tests/fixtures/clips/still.mp4`: 2426 bytes. `README.md` of the clips gets its recipe: the command of `block.mp4` with `overlay=x=146:y=60:shortest=1`. Tested: the FFmpeg of `ci/tools.lock` gives 2426 bytes, and gives `block.mp4` again with the same bytes.
- Under `cargo test` the three tests run in one process, one after the other, because each holds the `Capture`. Two pipelines in one process need A34.

### Form: E05 (G-Q3), chain `engine-live`

`live.rs`: one state for each topic, as in D20: no fault, or the code of the last refused or late message and the number of messages of the row.

| Message | Line | New state |
| --- | --- | --- |
| Refused or late, and the state does not have this code | The line of E14 with `topic` and `code` | This code, count 1 |
| Refused or late, and the state has this code | None | The count rises by 1 |
| Accepted, or another code, and the count of the row is 2 or more | `warn` "messages were ignored" with `topic`, `code` and `count` of the row that ends | No fault, or the new row |
| Accepted, and the count is 1 | None | No fault |

- "Counted" in R-289 is the field `count`.
- Test in `services/engine/tests/late.rs`: three messages with an older `frame_time`, then a newer one: one line "a message was ignored", one line "messages were ignored" with `count` = `3`, and the tracks and events of the run without the three messages. One late message, then a newer one: one line "a message was ignored" and no second line.

### Forms: event queue (G-Q4), chain `engine-run`

All tests are in `services/engine/tests/persist.rs`, with its rig.

**E18, `persist.rs`**

```rust
/// The most events that wait in the queue (start value).
pub const QUEUE_LIMIT: usize = 1_000;
impl EventQueue {
    pub fn push(&self, event: Event);  // does not wait
    pub fn waiting(&self) -> usize;    // the events in the queue, without the one that the task saves now
}
```

- The channel is `tokio::sync::mpsc::channel(QUEUE_LIMIT)`. `push` uses `try_send`. `waiting` is `max_capacity()` minus `capacity()`.

| Case | Line | Level, fields |
| --- | --- | --- |
| `push` with 1,000 events in the queue | "an event was not saved: the queue is full" | error: `event`, `revision`, `waiting` |
| `push` after the end of the task | "an event was not saved: the task of the store stopped" | error: `event`, as in E15 |
| A save that fails | "an event was not saved" | warn: `event`, `revision`, `code`, `reason`, `waiting` |

- A refused event has no row and no message. A later revision of the event has all parts of it.
- No event is put aside. While a save fails, each later event waits, also that of another camera. A stop (E19) or a restart ends this.
- Tests: the helper `warned` of the committed tests also asserts `waiting`: 0 for a lone event, 1 for the first of two. New: the store fails; one push; after the first line, 1,000 pushes: `waiting()` is 1,000; one more push gives the line of a full queue with `waiting` = `1000`; the store works again: 1,001 messages in the order of the pushes, `waiting()` is 0, and the refused event is not in the store.

**E19, `persist.rs`, `live.rs`, `run.rs`**

```rust
/// The longest time that `close` gives the store (start value).
pub const STOP_LIMIT: Duration = Duration::from_secs(5);
impl EventQueue { pub async fn close(&self) -> usize; }            // persist.rs
pub(crate) fn start(parts: &Arc<Parts>, tasks: &mut JoinSet<()>) -> EventQueue;  // live.rs
pub fn start_with_queue(parts: Parts) -> (JoinSet<()>, EventQueue); // run.rs
pub fn start(parts: Parts) -> JoinSet<()>;                          // run.rs, as before: the first part of `start_with_queue`
```

| After `close` | Behaviour |
| --- | --- |
| `push` | Refused: `error` "an event was not saved: the queue is closed" with `event`, `revision` |
| The task | Saves and sends the events that wait, in their order. A wait between two tries ends at once, and the waits start at 1 s again: tries at 0, 1 and 3 s after the call. No try starts 5 s or more after the call, on `Clock::monotonic` |
| Each event that is left at 5 s | `error` "an event was lost at the stop" with `event`, `revision`: first the event in work, then the queue in its order. Then the task ends |
| Result of `close` | The number of lost events, when the task has ended. 0 when each event is saved and sent |
| A second `close`, also on a copy | Waits for the same end, then gives 0 |
| The task ended before the call | 0 at once |

- The queue tells the task with a `tokio::sync::watch` channel, and the task gives the number back with a second one. The time of the call is the time at which the task sees the change.
- `start(parts)` keeps its behaviour: a drop of its task set loses the waiting events with no line. A program uses `start_with_queue` and `close`.
- Tests: three pushes, then `close` gives 0, with three rows and three messages in the order of the pushes; a push after `close` gives its line, no row and no message; with a store that fails and two events, `close` gives lines of a failed save at 0, 1 and 3 s, and at 5 s gives 2 and the two lines of lost events in the order of the queue, and the task has ended; with a store that works again before 1 s, `close` gives 0 and both messages; `start_with_queue` gives the queue of the service: a push gives its message, and `close` gives 0.

**E20, `persist.rs`**

- Before the first event of the queue, the task reads `open_events` and sends the `EventMessage` of each: the oldest start first, equal starts by rising ID. The message has the time of the clock at the send.
- Then one `info` line "the open events were sent again" with `count`, also with 0.
- A read that fails gives `warn` "the open events were not read" with `code` and `reason = ?error`, and is tried again after 1, 2, 4, 8, then 10 s. The events of the queue wait.
- A `close` ends the tries of the read: the next start sends the messages. The task then goes on with the queue.
- Limit: a stop after the save of a revision with an end and before its message loses that message. The event is closed in the store, so the start does not send it. The message of each earlier revision was sent, or is sent again while the event is open.
- E03 uses the same read and sends no second message.
- Tests: a store with two open events and one closed event, saved before the start: two messages in the order of the starts, then the line with `count` = `2`, then the message of a pushed event; a store that fails at the start gives lines at 0, 1 and 3 s and no message, and then, when it works, the open events and after them the pushed event. The rigs of `persist.rs` and of `services/engine/tests/live.rs` wait for the line "the open events were sent again" before they make the store fail; no assertion of a committed test changes.

**E17, `main.rs`**: the program starts the service with `start_with_queue`. After SIGTERM or SIGINT it awaits `close()`, then `shutdown()` of the task set, and then ends with exit 0, also when `close` gave a number above 0.

### Forms: API service

**H03, `app.rs` (G-Q5)**, chain `api-auth`: in `IntoResponse`, a `Problem` with a number that is not from 400 to 599 gives the status 500, its body as it was made, and one `error` line "a problem has no error status" with `code` and `status`. Tests in `services/api/tests/api_errors.rs`: the numbers 0, 99, 200, 399, 600 and 1000 each give 500 and one line; 400 and 599 keep their status and give no such line.

**H14, tests (G-Q8)**, chain `api-events`: H14 adds the rows of "H55, as coded" to `services/api/tests/event_pages.rs`. They pass before the code of H14; the tester gives this as the reason.

**H57, H58: descriptions of the route groups (G-Q6)**, chain `api-groups`

Each route file other than `events.rs` gets:

```rust
/// The description of the routes of this group.
#[derive(OpenApi)]
#[openapi(info(
    title = "Yardwarden API: <group>",
    version = "1",
    description = "",
    license(name = "AGPL-3.0-only", identifier = "AGPL-3.0-only")
))]
pub(crate) struct <Group>Api;
```

- `<group>` is the name of the file. `<Group>` is this name with a capital first letter: `AlertsApi`, `RuletestApi`. `workers.rs` has `WorkersApi` with the title of `jobs`.
- `groups()` of `openapi.rs` gives each name with `<Group>Api::openapi()`, in the order of the letters. `jobs` is `JobsApi::openapi().merge_from(WorkersApi::openapi())`. There is no name `workers`.
- Each new name gets `docs/api/<group>.json`: `to_pretty_json()` and a line break, with `"paths": {}`.

| Step | Files of `routes/` | Names in `groups()` after the step |
| --- | --- | --- |
| H57 | `alerts`, `audit`, `backup`, `cameras`, `cluster`, `community`, `devices`, `enrich`, `evidence`, `guests`, `health`, `internal`, `jobs`, `labels` | 15, with `events` |
| H58 | `models`, `modes`, `people`, `playback`, `recording`, `routines`, `ruletest`, `search`, `session`, `settings`, `setup`, `talk`, `users`, `video`, `workers`, `zones` | 30 |

- Test `services/api/tests/groups.rs`: the names of `groups()` are the list, in its order; each description is equal to its file, and on a difference the test writes the correct text to `CARGO_TARGET_TMPDIR/<group>.json` and names that file, as in H53; no description has the character `[` with a backtick after it, which is the start of a Rust link.
- From H58 on, a step of a route group changes its route file and its contract file only. It adds its paths to the `paths(...)` of its `<Group>Api`. A path has its full address and `x-permission` (ST-32).
- Tested: a description with no path compiles, and gives `"paths": {}` and `"components": {}`. `merge_from` keeps the `info` of the first description.

**H16, H18 (G-Q6)**

- H16 (chain `api-live`) declares `GET /live` in `routes/video.rs` and in the description `video`. The handler and its task are in `src/live.rs`.
- H18 (chain `api-internal`) changes `routes/mod.rs`: `routes::router()` does not merge `internal` and `enrich`. A new `pub(crate) fn internal() -> Router<Arc<Parts>>` merges these two. `app.rs` nests it at `/internal/v1` in the router of the internal and the device listener. The paths of the two descriptions have the full address `/internal/v1/...`.

### Form: C30 (G-Q7), chain `types-contract`

- `crates/types/src/event.rs`: the field `end` of `Event` gets `#[schema(required)]`. The JSON form and the reader do not change.
- `crates/types/src/ids.rs`: the comment of `EventId` is "ID of an event: UUID version 8, computed from the camera and the number of the track."
- `docs/api/events.json`: `required` of `Event` has `end` after `start`; the description of `EventId` is the new text. The test of H53 writes the correct file to `CARGO_TARGET_TMPDIR/events.json`.
- Test `crates/types/tests/event_schema.rs`: the schema of `Event` (`utoipa::PartialSchema`) as JSON has `end` in `required`, and `end` is an `Instant` or `null`; the description of `EventId` has no `[` with a backtick after it.
- `web/src/api/gen/events.ts` is older than the contract file until W14 makes it again. No check compares the two before W14.

### Forms: web pages

**W35, `client.ts` (G-Q9)**, chain `web-answers`: after the JSON of a 2xx answer is read, `listEvents` gives `ApiError("unknown_answer")` when the value is not an object with a list `items`. The elements are not checked: the contract test of the API covers them (ST-33). Tests in `client.test.ts`, each with the status 200: `{}`, `{"items": null}`, `{"items": {}}`, `[]`, `"text"` and `null` give `unknown_answer`; the two good answers of the committed test stay.

**W14 (G-Q7, G-Q10)**, chain `web-events`

- Files: also `web/src/pages/Events.test.tsx`, `web/src/api/client.ts` and `web/src/api/client.test.ts`.
- W14 makes `gen/events.ts` again; `end` is then a necessary field. The case "absent" of the test "show an open event" goes, with this reason in the commit message; the case `null` stays.
- The tests of `Events.test.tsx` that compare all paragraphs of an entry change with the new content of an entry. No other assertion of that file is removed.
- `client.ts` gets the calls of the event page. Each new call gives the codes of "Form: W32, as coded".

**W34 (G-Q10)**, chain `web-time`

```ts
// web/src/logic/time.ts
export function instantText(micros: number, timeZone: string): string;
// web/src/api/client.ts
export type Settings = components["schemas"]["Settings"]; // from gen/settings.ts
export function getSettings(): Promise<Settings>;
```

- `instantText` is `new Intl.DateTimeFormat("en", {dateStyle: "medium", timeStyle: "full", timeZone})` of the time in milliseconds. A zone name that the browser refuses (`RangeError`) gives the text for `UTC`.
- `getSettings` reads `GET /api/v1/settings`. Its errors are those of `listEvents`. The answer has `time_zone`, an IANA name.
- `Events.tsx` asks for the settings and for the events at the same time. It shows `loading` until both are there, and `failed` when one call fails. The text of `time` is `instantText(event.start, settings.time_zone)`. `dateTime` stays the ISO text in UTC.

| Start | `time_zone` | Text |
| --- | --- | --- |
| 1,767,229,201,500,000 | `Europe/Berlin` | "Jan 1, 2026, 2:00:01 AM Central European Standard Time" |
| The same | `America/New_York` | "Dec 31, 2025, 8:00:01 PM Eastern Standard Time" |
| The same | `UTC`, and a name that is refused | "Jan 1, 2026, 1:00:01 AM Coordinated Universal Time" |

- A test compares a text after it makes each white-space character a normal space, because versions of ICU differ in this character. Tested: Node 22.16 gives the three texts with normal spaces, and a `RangeError` for `Mars/Phobos` and for an empty name.
- Tests: `web/src/logic/time.test.ts` with the table; `client.test.ts` for `getSettings`; `Events.test.tsx`: the two zones of the table give their texts in the `time` of an entry, and a failed settings call gives `failed`.
- W34 needs `docs/api/settings.json` of H13 with `GET /settings` and the field `time_zone` for each role.

### Sizes

The method of Revision 15. For A34, X15 and X16 the code is that of the prototype.

| Step | Code | Tests | Sum | High value | Revision 15 |
| --- | --- | --- | --- | --- | --- |
| A34 | 25 | 75 | 100 | 125 | - |
| X15 | 205 | 150 | 355 | 445 | 340, high 425 |
| X16 | 35 | 170 | 205 | 255 | 115, high 145 |
| E18 | 30 | 110 | 140 | 175 | - |
| E19 | 90 | 200 | 290 | 365 | - |
| E20 | 45 | 150 | 195 | 245 | - |
| H57 | 200 | 90 | 290 | 365 | - |
| H58 | 215 | 20 | 235 | 295 | - |
| C30 | 5 | 45 | 50 | 65 | - |
| W35 | 12 | 45 | 57 | 70 | - |
| W34 | 75 | 190 | 265 | 330 | - |

- Added to steps that exist: E05 about 60 lines, H03 about 35, H14 about 40, E02 1 line. No step has a high value above 600.
- `docs/api/*.json`, `still.mp4` and lock files are not counted.

### New and changed requirements

| Row | Change |
| --- | --- |
| R-291 | New: the limit and the count of the event queue (E18) |
| R-292 | New: the stop of the event queue (E19) |
| R-293 | New: the messages of open events at the start (E20) |
| R-535 | New: the event list shows times in the hub time zone (W34) |
| R-104 | Source: add G-Q13. Check: add "while 400 programs start and stay, each of 400 calls of `report` returns, and each program stops" |
| R-289 | Source: add G-Q3. Check: "A row of messages with an older `frame_time` than the last one gives one line 'a message was ignored' and, at its end, one line 'messages were ignored' with the number of the row in `count`; the tracks and events are those of the run without these messages" |
| R-323 | Source: add G-Q6, G-Q7. Check: add "`groups()` has the 30 names; no description has a Rust link" |
| R-330 | Source: add G-Q7, G-Q8. Check: add "`end` is in `required` of `Event`", and the rows of "H55, as coded" |
| R-522 | Source: add G-Q9, G-Q10. Check: add "W33: the list shows the time of the start, one sentence for each trigger, and the names of the zones. W35: a 2xx answer with no list `items` gives `unknown_answer`. W14: the path, the rule, the score and the buttons" |
| R-620 | Source: add G-Q11, G-Q12. Check: add "a clip that gives no frame gives an error with the name of its file" |
| Defaults, "Error behaviour, bad message" | "Ignore it, with one `warn` line that has the topic and the code, and no value of the message. A row of messages of one topic with the same code gives one line, and a count at its end, from the step that adds the count (E05 for the engine)" |
| Defaults, "Empty and missing input" | Add "A field of an answer that is `null` when it is not set is always present, and is in `required` of its schema (G-Q7)" |
| Defaults, "Time" | Add "Until W34 the event list uses the time zone of the browser. The hub time zone is `time_zone` of the general settings, an IANA name, with the default `UTC` (G-Q10)" |
| Defaults, "Log" | Add "An answer that is made from a `Problem` with a number that is not from 400 to 599 has the status 500 and one `error` line (H03, G-Q5)" |
| Edge cases | New rows for R-291, R-292, R-293 and R-535 |

### Plan rows

"Add" keeps the present list. A34 comes after W33 and before X15. E18, E19 and E20 come before E17. H57 comes before H58.

| ID | Chain | Step | Reqs | Files | Uses | Refs | Proof |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A34 | skeleton | Start one program at a time in the CPU adapter | R-104 | crates/adapters/cpu/src/sys.rs, crates/adapters/cpu/src/decode.rs, crates/adapters/cpu/tests/program_start.rs | crates/adapters/cpu/src/report.rs#report, crates/adapter-api/src/decode.rs#DecodeAdapter, crates/adapter-api/src/decode.rs#StreamSource, crates/adapter-api/src/decode.rs#FrameSpec | docs/reference/digest/cards/hardware-adapters.md | `cargo test -p yw-adapter-cpu --test program_start --locked` |
| E18 | engine-run | Limit the queue of events that wait for the store | R-291 | services/engine/src/persist.rs, services/engine/tests/persist.rs | crates/store/src/events.rs#save_event, crates/kit/src/log.rs#capture | docs/reference/digest/cards/video-to-alert-pipeline.md | `cargo test -p yw-engine --test persist --locked` |
| E19 | engine-run | Save the waiting events before a stop | R-292 | services/engine/src/persist.rs, services/engine/src/live.rs, services/engine/src/run.rs, services/engine/tests/persist.rs | crates/kit/src/clock.rs#Clock, crates/kit/src/log.rs#capture, crates/store/src/events.rs#find_event | docs/reference/digest/cards/video-to-alert-pipeline.md | `cargo test -p yw-engine --test persist --locked` |
| E20 | engine-run | Send the messages of open events again at the start | R-293 | services/engine/src/persist.rs, services/engine/tests/persist.rs, services/engine/tests/live.rs | crates/store/src/events.rs#open_events, crates/types/src/msg.rs#EventMessage, crates/kit/src/log.rs#capture | docs/reference/digest/cards/video-to-alert-pipeline.md, docs/reference/digest/cards/health-and-alert-delivery.md | `cargo test -p yw-engine --test persist --test live --locked` |
| H57 | api-groups | Describe the route groups from alerts to labels | R-323 | services/api/src/routes/, services/api/src/openapi.rs, services/api/tests/groups.rs, docs/api/alerts.json, docs/api/audit.json, docs/api/backup.json, docs/api/cameras.json, docs/api/cluster.json, docs/api/community.json, docs/api/devices.json, docs/api/enrich.json, docs/api/evidence.json, docs/api/guests.json, docs/api/health.json, docs/api/internal.json, docs/api/jobs.json, docs/api/labels.json | docs/api/events.json | docs/reference/digest/cards/services-architecture.md | `cargo test -p yw-api --test groups --locked` |
| H58 | api-groups | Describe the route groups from models to zones | R-323 | services/api/src/routes/, services/api/src/openapi.rs, services/api/tests/groups.rs, docs/api/models.json, docs/api/modes.json, docs/api/people.json, docs/api/playback.json, docs/api/recording.json, docs/api/routines.json, docs/api/ruletest.json, docs/api/search.json, docs/api/session.json, docs/api/settings.json, docs/api/setup.json, docs/api/talk.json, docs/api/users.json, docs/api/video.json, docs/api/zones.json | docs/api/events.json | docs/reference/digest/cards/services-architecture.md | `cargo test -p yw-api --test groups --locked` |
| C30 | types-contract | Make the end of an event a necessary field of its description | R-330 | crates/types/src/event.rs, crates/types/src/ids.rs, crates/types/tests/event_schema.rs, docs/api/events.json | services/api/tests/events.rs | docs/reference/digest/cards/services-architecture.md | `cargo test -p yw-types --test event_schema --locked && cargo test -p yw-api --test events --locked` |
| W35 | web-answers | Refuse an answer that is not a list of events | R-522 | web/src/api/client.ts, web/src/api/client.test.ts | web/src/api/gen/events.ts | docs/reference/digest/cards/live-view-and-playback.md | `npm --prefix web test -- src/api/client.test.ts` |
| W34 | web-time | Show the times of the event list in the hub time zone | R-535 | web/src/logic/time.ts, web/src/logic/time.test.ts, web/src/api/client.ts, web/src/api/client.test.ts, web/src/api/gen/settings.ts, web/src/pages/Events.tsx, web/src/pages/Events.test.tsx | docs/api/settings.json, web/src/text/events.ts | docs/reference/digest/cards/live-view-and-playback.md | `npm --prefix web test -- src/logic/time.test.ts src/api/client.test.ts src/pages/Events.test.tsx && cd web && npm exec --no -- openapi-typescript ../docs/api/settings.json \| npm exec --no -- prettier --stdin-filepath settings.ts \| cmp - src/api/gen/settings.ts` |

| Chain | Scope | After |
| --- | --- | --- |
| types-contract | The description of an event has its end as a necessary field and no Rust link | skeleton |
| api-groups | Each route group has its description and its contract file | types-contract |
| web-answers | The API client refuses a good status with an answer that is not a list of events | skeleton |
| web-time | The event list shows its times in the hub time zone | web-base, api-cameras, web-answers |

| Row | Change |
| --- | --- |
| Chain `api-auth` | After: add `api-groups` |
| Chain `web-events` | After: add `web-time` |
| X15 | Uses: add `crates/adapters/cpu/src/decode.rs#CpuDecode`, `crates/kit/src/bus.rs#Bus`, `crates/kit/src/log.rs#capture`, `crates/types/src/msg.rs#DetectionsMessage`, `crates/types/src/msg.rs#EventMessage`, `crates/types/src/topic.rs#TopicFilter`, `crates/types/src/ids.rs#EventId`, `services/motion/src/run.rs#CameraInput` |
| X16 | Uses: add `crates/adapters/cpu/src/decode.rs#CpuDecode`, `crates/adapter-api/src/decode.rs#FrameSpec`, `crates/kit/src/log.rs#capture`, `crates/types/src/topic.rs#TopicFilter`, `services/api/src/app.rs#router` |
| E17 | Uses: add `services/engine/src/run.rs#start_with_queue`, `services/engine/src/persist.rs#EventQueue` |
| E02 | Files: add `services/engine/src/lib.rs` |
| E05 | Refs: add `docs/reference/digest/cards/cluster-and-failover.md`. Uses: add `crates/kit/src/log.rs#capture` |
| L01 | Refs: add `docs/reference/digest/cards/cluster-and-failover.md` |
| H03 | Files: add `services/api/tests/api_errors.rs`. Uses: add `crates/types/src/problem.rs#Problem`, `crates/kit/src/log.rs#capture` |
| H14 | Files: add `services/api/tests/event_pages.rs` |
| H16 | Files: add `services/api/src/routes/video.rs`, `docs/api/video.json` |
| H18 | Files: add `services/api/src/routes/mod.rs` |
| W14 | Files: add `web/src/pages/Events.test.tsx`, `web/src/api/client.ts`, `web/src/api/client.test.ts`. Uses: add `web/src/logic/time.ts` |
| W32 | Reqs: `-` in place of R-522 |

- `chains.sh --check --strict` passes with these rows: 148 chains, 486 steps, 97 in `skeleton`, 14 waves, critical path 182. The output is under Waves in `plan.md`.

### Notes of later chains

| Chain | Note |
| --- | --- |
| `engine-live` (E03) | E20 reads the open events and sends their messages. E03 gives the same events to the rules and sends no second message (G-Q4) |
| `engine-live` (E05, E02) | "Form: E05"; the comment of `tracks` (G-Q3) |
| `deploy-compose` (U02) | The container of the event engine has a stop time of 10 s or more, which is the default of Compose: `close` needs 5 s (G-Q4) |
| `api-auth` (H05) | `/api/v1/openapi.json` joins the descriptions of `groups()` (G-Q6) |
| `types` (C04), `api-cameras` (H13) | The general settings have `time_zone`, an IANA name with the default `UTC`. `GET /api/v1/settings` gives it to each role (G-Q10) |
| `api-models` (H48), `api-devices` (H49), to decide before the chain starts | `workers.rs` has `/worker/...` and `GET /worker/v1/ca` for the worker listener only, and `devices.rs` has `POST /join/v1/device` for the join listener only. The chain decides how each gets its own router; H48 and H49 do not have `app.rs` and `routes/mod.rs` (D-46, D-49, D-55) |
| `web-live`, `web-playback`, to decide before the chain starts | The pages of R-510 to R-521 show times in the hub time zone. The chain decides if it comes after `web-time` and uses `instantText` (G-Q10) |
| `web-base` (W03) | A new call of the client is in the Files of its step, as in W14 and W34. W03 has `client.ts` only in its Uses: to decide before the chain starts |

### Not tested

- E18, E19, E20 and E05. The forms come from the committed code of `persist.rs` and `live.rs` and from their tests.
- H57 and H58 with all 30 names, and the changes of H16 and H18. One empty description was tried.
- C30: the text that `utoipa` gives for `required` with `#[schema(required)]` on `end`. `next_cursor` of H55 has the same mark and is in `required`.
- W34 and W35. The three time texts come from Node 22.16.
- A34 on Linux. The prototype of X15 and X16 ran on a Mac only; the CI run is the first test on Linux.
- X16 with the test of a damaged clip under nextest. The three tests ran under `cargo test`.

### Documents to change

| File | Change |
| --- | --- |
| `decisions.md` | This revision. G-L7: add "changed by G-Q4". Parts X15 and X16 of Revision 12: add "replaced by G-Q11, G-Q12". G-P4: add "G-Q1" |
| `standards.md` | ST-55 |
| `architecture.md` | The list of decision IDs at the top. "Rust interfaces of `skeleton`": the paragraph above the table; the rows "Task of the detection service", "`live`, `tracks` of the engine", `EventQueue`, "`app.rs`, `openapi.rs` of the API", `EventList`, `sys.rs`; new rows for `Pipeline` and for the web client. Types: `Event`. HTTP API: the row `/settings`, the rule for `null` fields, and "Files of the route groups" |
| `requirements.md` | The list of decision IDs at the top. The rows of "New and changed requirements" |
| `guardrails.md` | No change |
| `plan.md` | The new and changed rows and chains. Notes of A34, X15, X16, E18 to E20, E17, E05, E02, E03, H03, H14, H16, H18, H57, H58, H05, C30, W14, W32, W34, W35 and U02. "Build steps of S1". The list "To decide before the chain starts". The output of `chains.sh` under Waves |
