# Architecture: my-feature

`D-n` is a design decision of this file. `D0` to `D18`, `A1` to `A46`, `G-A1` to `G-A11`, `G-B1` to `G-B20`, `G-C1` to `G-C13`, `G-D1` to `G-D12`, `G-E1` to `G-E20`, `G-F1` to `G-F11`, `G-G1` to `G-G20`, `G-H1` to `G-H18`, `G-I1` to `G-I15`, `G-J1` to `G-J14`, `G-K1` to `G-K22`, `G-L1` to `G-L24`, `G-M1` to `G-M12`, `G-N1` to `G-N6`, `G-P1` to `G-P14` and `G-Q1` to `G-Q13` are entries of `decisions.md`.
"Start value" has the meaning that `decisions.md` gives it.

## Scope

Yardwarden version 1.0: eleven services, nine hardware adapters, web pages, a training worker, and cluster and update tools for home video security. The design covers all 13 build steps of S1. A paid cloud service, calls to the police, identification of strangers by face and training from zero are not included (S1-X02 to S1-X05).

## Sources

| Digest items | What they determine |
| --- | --- |
| S1 (all items) | Scope, services, rules, values, build order |
| S8-F01, S8-C05, S8-C06, S8-R03, S8-R04, S8-R09, S8-R11, S8-X02, S8-X03 | Track matching; a tracks message has only the tracks that its frame shows |
| S13-I09, S13-I10, S13-C09, S13-I26, S13-R02, S13-X05 | YOLO26 output decoding |
| S12-R30, S12-X06, S12-R44 | Speed and accuracy measured on the same model file |
| S11-F06, S11-F15, S11-F16, S11-R01, S11-R22 | Camera check measures |
| S2-F01, S2-C15, S2-R24, S2-R49, S2-X02 | Group size control |
| S3-D03, S3-R03, S3-R11, S4-F13, S8-D06 | Comparison of face and appearance vectors |
| S5-R01, S5-R07, S5-C02 | Sound model input and output |
| S7-F12, S7-I09, S7-R27, S7-R31 | Event search by text |
| S14-R58 | The witness stores the etcd log (A38) |

`conflicts.md` entries that affect this goal: CF-001 to CF-058. Each has a result in `decisions.md`. No entry is unresolved. CF-059 to CF-259 concern helper documents only and do not affect the design, except CF-192 to CF-205 and CF-132, which D-20 and D-9 of this file avoid.

## Constraints

| Subject | Constraint | Source |
| --- | --- | --- |
| Languages | Rust for services, adapters and tools; Python for the worker; TypeScript for the pages | D2, `docs/adr/0001` |
| Recordings | Raw copy of the camera stream, never masked, never encoded again | D4, `docs/adr/0002`, S1-R115 |
| First hub | Linux x86, 4 or more cores, no accelerator, one RTSP camera with two streams | D3 |
| External programs | go2rtc, FFmpeg, an MQTT broker, PostgreSQL, Patroni, etcd, chrony | S1-R04, S1-R113, S1-X19, S1-R173 |
| Votes | No own voting or database copy code | S1-X19 |
| Licence | Repository AGPL-3.0; each dependency compatible | S1-X43 |
| Model files | Supplied only with a licence that permits free use and sharing | D7 |
| NVIDIA libraries | The project does not distribute them. A script gets them from PyPI on the training computer | D13 |
| Repository access | The repository is public. Version 1.0 stays the only public release | D14, S1-R306 |
| Internet | Detection, rules and recording work with none | S1-R52 |
| Compatibility | Two versions that follow each other work together | S1-R179 |
| Speed | Values S1-C01 to S1-C15; time targets S1-C46 to S1-C49 | A1 |
| Repository | No product code exists. No existing public interface has callers | `git ls-files` |

## Components

| Prefix | Component | Owns | Responsibility | Kind |
| --- | --- | --- | --- | --- |
| C | Types | `crates/types/` | IDs, units, messages, topics, settings, problems | pure |
| R | Rules library | `crates/rules/`, `tools/ruletest/` | Tracker, zones, rules, reasons, levels, routines, schedules, rule test | pure; the tool is effectful |
| F | Model families | `crates/families/` | Input scaling, output decoding, NMS, filters, catalog entries | pure |
| A | Adapters | `crates/adapter-api/`, `crates/adapters/` | Adapter traits, conformance suite, nine adapters | effectful |
| K | Service kit | `crates/kit/`, `crates/framebus/` | Bus, HTTP base, health, logs, keys, clock, spool, lease, frame bus | effectful |
| S | Store | `crates/store/` | Schema, migrations and queries for SQLite and PostgreSQL | effectful |
| V | Stream service | `services/stream/` | go2rtc control, camera connection, discovery, talk channel, movement commands | effectful |
| P | Recorder | `services/recorder/` | Files, pre-buffer, retention, disk protection, NAS copy, fingerprints | effectful; `plan.rs`, `space.rs` pure |
| M | Motion service | `services/motion/` | Decode, masks, motion level, regions, rate, camera check | effectful; `level.rs`, `regions.rs`, `rate.rs`, `tamper.rs` pure |
| D | Detection service | `services/detection/` | Model host, frame groups, accelerator choice, overflow, pose, test image | effectful; `group.rs`, `share.rs` pure |
| E | Event engine | `services/engine/` | Runs the rules library on live detections, saves events, publishes tracks | effectful |
| N | Enrichment service | `services/enrichment/` | Best frame, faces, plates, appearance, sound, text search vectors, summaries | effectful |
| H | Web and API | `services/api/`, `docs/api/` | HTTP API, sign-in, roles, settings, activity log, backup, evidence, live events | effectful |
| O | Coordinator | `services/coordinator/` | Camera assignment, load balance, health view, cluster state, clocks, outside watch | effectful; `balance.rs`, `survive.rs`, `estimate.rs` pure |
| L | Alert service | `services/alert/` | Alert list, paths, response, second check, Home Assistant | effectful; `decide.rs` pure |
| B | Playback service | `services/playback/` | Timeline, video, clips, previews, burn-in copy | effectful; `bars.rs` pure |
| Q | Model service | `services/models/` | Catalog, files, labels, jobs, comparison, approval, rollback | effectful; `score.rs` pure |
| W | Web pages | `web/` | Browser and phone pages | effectful; `web/src/logic/` pure |
| T | Training worker | `worker/` | Training on a separate computer | effectful; `split.py`, `coco.py` pure |
| U | Device agent and deployment | `crates/agent/`, `deploy/` | Compose, native install, restart, updates, shared address, disk health, broker, etcd and Patroni set-up | effectful |
| X | System tests and test tools | `tests/`, `tools/livetest/` | Pipeline test, simulated cameras, failure tests, live test report | effectful |
| Z | Guardrails | `ci/`, `tools/archtest/`, root manifests, `.devteam/config`, `.github/workflows/` | Checks | effectful |

The eleven services are V, P, M, D, E, N, H, O, L, B, Q (S1-R98). The device agent is a host program, not a service.

### Module map

The guardrails chain creates each crate, its dependencies and each module file below as an empty module. Later chains fill the files (D-1).

| Crate | Modules |
| --- | --- |
| `crates/types/src/` | `ids`, `time`, `geometry`, `detection`, `track`, `zone`, `event`, `mode`, `motion`, `camera`, `settings`, `capacity`, `health`, `alert`, `model`, `label`, `user`, `cluster`, `evidence`, `secret`, `topic`, `msg`, `names`, `tensor`, `problem` |
| `crates/rules/src/` | `tracker/{mod,kalman,assign,byte}`, `feet`, `zones`, `approach`, `fence`, `head`, `peek`, `join`, `cross`, `reason`, `level`, `routine`, `schedule`, `engine`, `replay` |
| `crates/families/src/` | `letterbox`, `nms`, `filter`, `manifest`, `yolo26`, `rfdetr`, `yolox`, `user`, `pose`, `embed` |
| `crates/adapter-api/src/` | `report`, `infer`, `decode`, `registry`, `conformance` |
| `crates/adapters/<name>/src/` | `infer`, `decode`, `report`, `sys` for `cpu`, `nvidia`, `intel`, `apple`, `jetson`, `amd`, `coral`, `hailo`, `rockchip` |
| `crates/kit/src/` | `bus`, `tls`, `http`, `health`, `log`, `config`, `clock`, `crypto`, `ids`, `spool`, `lease`, `notify`, `proc` |
| `crates/framebus/src/` | `ring`, `unix`, `tcp`, `frame` |
| `crates/store/src/` | `db`, `settings`, `users`, `sessions`, `cameras`, `zones`, `events`, `tracks`, `segments`, `motion`, `alerts`, `labels`, `models`, `jobs`, `audit`, `routines`, `guests`, `devices`, `people`, `search`, `saves` |
| `services/stream/src/` | `go2rtc`, `status`, `times`, `discover`, `probe`, `talk`, `ptz`, `run` |
| `services/recorder/src/` | `writer`, `prebuffer`, `plan`, `space`, `sweep`, `volume`, `nas`, `fingerprint`, `clips`, `stills`, `index`, `run` |
| `services/motion/src/` | `level`, `mask`, `regions`, `rate`, `tamper`, `probe`, `stills`, `run` |
| `services/detection/src/` | `host`, `group`, `share`, `overflow`, `pose`, `selftest`, `serve`, `measure`, `run` |
| `services/engine/src/` | `live`, `persist`, `tracks`, `selftest`, `follow`, `learn`, `run` |
| `services/enrichment/src/` | `best`, `faces`, `plates`, `appearance`, `sound`, `vectors`, `summary`, `run` |
| `services/api/src/` | `app`, `auth`, `openapi`, `live`, `routes/{session,video,playback,cameras,zones,events,modes,alerts,users,guests,settings,recording,models,labels,jobs,workers,people,search,ruletest,setup,cluster,health,backup,audit,evidence,talk,routines,community,internal,enrich,devices}`, `pages`, `backup`, `evidence`, `run` |
| `services/coordinator/src/` | `assign`, `balance`, `estimate`, `survive`, `health`, `clock`, `switch`, `outside`, `rollout`, `run` |
| `services/alert/src/` | `outbox`, `decide`, `push`, `email`, `local`, `respond`, `second_check`, `hass`, `daily`, `run` |
| `services/playback/src/` | `timeline`, `bars`, `stream`, `convert`, `preview`, `clip`, `burnin`, `run` |
| `services/models/src/` | `catalog`, `fetch`, `upload`, `deploy`, `labels`, `jobs`, `score`, `compare`, `approve`, `run` |
| `crates/agent/src/` | `restart`, `update`, `address`, `disk`, `install`, `native`, `join`, `migrate`, `standby`, `run` |

Each service crate has a library and one `main.rs`. `run.rs` starts the modules of the service (D-42).
`main.rs` reads `kit::config::Config`, connects to the bus and starts the library. A bad setting gives one log line with its code and exit 2. After the start there is one log line `started`. SIGTERM and SIGINT stop the program with exit 0 (G-E10). The program of the device agent does the same for `yw-agent run`.
The web package has `web/src/pages/`, `parts/`, `logic/`, `api/`, `text/`, and `web/src/sw/` with its own `tsconfig.json` and its own build, `web/vite.sw.config.ts`, for the service worker (D-53). The browser tests are in `web/e2e/`. The worker package has `client`, `main`, `coco`, `split`, `job`, `train_yolo`, `train_rfdetr`, `export`.

## Interfaces

No interface exists before this design, so no caller observes a present behaviour. Each interface below is public between components. All other items are private to their crate.

### Types (`yw-types`)

| Type | Shape |
| --- | --- |
| `CameraId`, `DeviceId`, `UserId`, `ZoneId`, `ModelId`, `JobId` | UUID. `kit::ids` makes version 7. Input: each text form of `uuid` 1.30.0, with any version. Output: lower case with hyphens. Code compares IDs as values, never as text; a path and a topic have the printed form (G-E5). All are in `ids.rs` |
| `EventId` | UUID version 8 from the first 16 bytes of SHA-256 of `camera_id|track_number`. `EventId::for_track(camera, number as an instant)` makes it (D-8, G-G13) |
| `TrackId` | Camera and number. The number is signed, 64 bits. JSON, topics and the database have one text: `<camera_id>_<number>`, with the number in decimal form. Another text gives `invalid_id` (G-G11), also a number with `+`, with a zero in front, or `-0` (G-H8). D-8 gives the value of the number |
| `Track` | One object in one frame: `{track, box, label, score}`, with `track` as the text of `TrackId`. It has no path, no speed and no zones. The tracker has the start, the last seen time and the last full box. `RuleEngine` has the path and the rule times (G-G14, G-G15) |
| `Head` | `{track, nose, left_eye, right_eye, left_ear, right_ear}`. Each point is `{point {x, y}, score}` in values of the full image, or `null`. In `track.rs` |
| `Instant` | Signed 64-bit UTC microseconds. JSON: integer. `since(self, earlier) -> Option<Seconds>`; `None` when `earlier` is later |
| `Seconds` | Finite number, 0 or more, with fractions. `try_from(f64)`, read with `get()` |
| `Millis` | `Millis(pub u64)`, no check |
| `Fps` | Whole number 1 to 30 (S1-C50), for a setting or a set rate. In `camera.rs`. A measured stream rate is a plain number in its message |
| `Score` | 0.0 to 1.0 |
| `Label` | Name of an object class, 1 to 64 characters: lower-case ASCII letters, digits, `-`, `_`, and single spaces between words. COCO names stay as they are, for example `traffic light`. The type checks the form only; `labels[]` of the model manifest is the only list of names (G-E1, G-E2) |
| `ImageLabel` | Label of a training image, in `label.rs` |
| `Name` | Name of a camera, zone or person: 1 to 64 characters after the spaces at both ends are removed, and no control character; else `invalid_name`. JSON prints it without these spaces. In `names.rs`. The type checks the form; the store and the API check that it is unique (G-F4) |
| `Percent` | 0 to 100, with fractions. In `settings.rs`. Not for load, which can be above 100 |
| `NormPoint` | `{x, y}`, each 0.0 to 1.0 of the full image. Private fields, read methods |
| `NormBox` | `{left, top, right, bottom}`, each 0.0 to 1.0, `left < right`, `top < bottom`, also after rounding to 6 decimals (A16, G-E3). Private fields, read methods |
| `Detection` | `{label, score, box}` (S1-I32) |
| `Tensor` | `f32` values and a shape, row-major. The product of the shape is the number of values: a dimension of 0 has no values, an empty shape is one value. NaN and infinite values are permitted; the decoder removes the row, and a vector with such a value is refused (G-E8) |
| `Zone` | `{id, camera_id, kind, name, points[], inward?, facing_deg?, door_id?}`; `kind` = `door`, `approach`, `yard`, `window`, `fence`, `mask` (A23). `name` is a `Name`. `inward`, for `fence` only: `left` or `right`, the side of a person who goes along the line in the image from the first point to the last; for a line from left to right, `right` is below the line (G-F1). `facing_deg`, for `window` only: 32-bit float, 0 or more and less than 360 (D-11, G-F5). `door_id`, for `approach` only. A field that the kind does not use is refused, and `null` counts as absent (G-F5). One value holds one zone, so the API checks `door_id` against the set (G-F11) |
| `ZoneRef` | `{id, kind, name}`, with the kind and the name at that time, so a deleted zone stays readable in an event. Lists are in the order of the ID. In `zone.rs` |
| `Mode` | `home`: people of the home are in it and awake. `away`: nobody of the home is in it. `night`: the people of the home are in it and asleep. The mode changes only the alert level (S1-I49 to S1-I51), never the recording of an event (G-G18) |
| `EventKind` | `approach`, `fence_crossing`, `peeking` |
| `Event`, `Trigger`, `EventState`, `PathPoint` | The table "Event" below. In `event.rs` (G-G17) |
| `Level` | `record_only` < `notify` < `urgent` |
| `Problem` | RFC 9457 object plus `fields[]`. `read_json(input)` reads all JSON input from bytes and gives the code of each fault, by "Codes of JSON errors" in `requirements.md` (G-E4, G-G1). It looks at the input when the `serde_json` error does not show the difference. A `Problem` is also read from JSON; a `type` that is not an address of the platform or has no code is refused with `invalid_type` (G-G8). The reader accepts each code that is not empty, a `title` that does not agree with the code, and a `status` from 0 to 65535. The status of the HTTP answer counts (G-H6) |
| `Secret<T>` | `Debug`, `Display` and JSON give `[redacted]`. JSON is read but not written, so a value that is stored as JSON is lost (ST-29) |

The text of each value error of `yw-types` that has a `Problem` code starts with `<code>: `. The errors of `Tensor`, `Secret` and the ID text have no code in their text. `six_decimals` in `geometry.rs` is the only rule for 6 decimals; `Score` and `Percent` use it.

`Event`:

| Field | Form |
| --- | --- |
| `id`, `camera_id` | Come from `track`. When read: another value gives `invalid_event`, an absent one `missing_field` (G-H9) |
| `track` | Text of `TrackId` |
| `revision` | Whole number from 1 to 4294967295 (G-H11). Rises by 1 at each new trigger and at the close |
| `start` | Time of the first trigger. When read: another value gives `invalid_event`, an absent one `missing_field` (G-H9). The recorder has only 10 s in memory before it (S1-C42) |
| `end` | `null` while the event is open; then the time of the last frame with the person (R-038). The JSON always has the field. From C30 it is in `required` of the schema (G-Q7) |
| `triggers[]` | `{kind, at, zone, score, reason}`, in time order, each kind one time, one at least. `zone` is a `ZoneRef`. `score` is the score of the person in the trigger frame |
| `path[]` | `{at, box}`, 100 points at most, in time order, from the start of the track |

- The state is `closed` when `end` has a value, else `open`.
- The reason of the event is the sentences of its triggers with a space between them.
- A bad part gives its own code, for example `out_of_range` for a score and `invalid_id` for a track. `invalid_event` is for parts that are good alone and do not make an event: a wrong order, a kind two times, a wrong number of triggers or path points, revision 0, or parts that do not agree (G-H12).
- Two triggers can have the same time, and also two path points. The path is not compared with `end`, the triggers or the start of the track (G-H10).
- The API adds the saved state, the mark and the time of the image deletion to its answers; `Event` does not have them (G-H15).
- The feet of a path point are the bottom centre of `box`. When the feet are hidden, `box` has the estimated bottom.
- Path (start values): a new point after 0.2 s at least. At 100 points, each second point goes and the interval doubles.

### Bus messages (MQTT 5, JSON, UTF-8)

Prefix `yw/v1/`. Each message is one JSON object with `schema`, `at` (`Instant`), `device` and the fields of its topic. `schema` is 1. A change that an old reader cannot read gets a new number, and a reader refuses each other number with `unknown_value` (G-H2). Consumers ignore unknown fields.

`Message<T>` has private fields. `Message::new(at, device, body)` sets `schema` to 1. Read methods: `schema()`, `at()`, `device()`, `body()` (G-H3). No body `T` has a field `schema`, `at` or `device` at its top level; below the top level these names are permitted (G-H4).

| Topic | From -> to | QoS | Retained | Payload fields |
| --- | --- | --- | --- | --- |
| `camera/{camera}/status` | V -> all | 1 | yes | `state` (`online`, `offline`, `wrong_password`, `no_low_stream`), `fps`, `width`, `height`, `codec`, `since` |
| `camera/{camera}/motion` | M -> H, W | 0 | no | `second`, `level` |
| `camera/{camera}/detections` | D -> E, N | 0 | no | `frame_time`, `model`, `full_frame`, `detections[]`, `heads[]` |
| `camera/{camera}/tracks` | E -> M, W | 0 | no | `frame_time`, `tracks[] {track, box, label, score, zones[]}` |
| `camera/{camera}/health` | M -> O, L | 1 | yes | `problem` (`none`, `dark`, `focus`, `moved`), `reference` (`day`, `night`) |
| `camera/{camera}/sound` | N -> E, L | 1 | no | `label`, `score`, `start`, `end` |
| `event/{event}` | E -> L, N, P, W | 1 | no | `event`, `camera`, `state` (`open`, `closed`), `revision`, `kinds[]`, `start`, `end`, `reason`, `track` |
| `enrich/{event}` | N -> L, E | 1 | no | `known_person`, `plate`, `match`, `summary` |
| `alert/{event}` | L -> all | 1 | no | `event`, `level`, `camera_name`, `reason`, `late`, `revision` |
| `mode` | H -> all | 1 | yes | `mode`, `until`, `source` |
| `mode/set` | any client -> H | 1 | no | `mode` |
| `settings` | H -> all | 1 | yes | `revision` |
| `assign/{camera}` | O -> V, P, M, D | 1 | yes | `video_device`, `second_recorder`, `detect_device`, `epoch` |
| `device/{device}/report` | D, P -> O | 0 | no | `capacity`, `load`, `free_bytes`, `adapters[]`, `cameras[]`, `clock_offset_ms` |
| `service/{device}/{service}/health` | all -> O | 0 | no | `ok`, `check`, `output_age_ms`, `version` |
| `service/{device}/{service}/restart` | O -> U | 1 | no | `reason` |
| `warning` | all -> L, H | 1 | no | `code`, `subject`, `text`, `urgent` |

Messages of the pipeline (`msg.rs`):

| Message | Fields |
| --- | --- |
| `DetectionsMessage` | `frame_time`; `model` (`ModelId`); `full_frame`, `true` when the model ran on the full frame, else `false`; `detections[]` (`Detection`); `heads[]` (`Head`), empty with no pose model. `heads[]` has the points, not an angle; the engine computes the angle |
| `TracksMessage` | `frame_time`; `tracks[]` (`ZonedTrack`). `ZonedTrack` is `{track: Track, zones: Vec<ZoneRef>}`; in JSON the fields of `Track` and `zones` are in one object |
| `EventMessage` | `event`, `camera`, `state`, `revision`, `kinds[]` in the order of the triggers, `start`, `end` (`null` for an open event), `reason` (`Event::reason()`), `track`. The reader accepts `revision` from 0 to 4294967295; only `Event` refuses 0 (G-I4) |

- The three messages are bodies `T` of `Message<T>`. Their fields are public. They have no constructor and no check between fields.
- The engine sends one tracks message for each detections message, also with an empty list.
- `tracks[]` has only the tracks that this frame shows (S8-X03). The motion service keeps the region of a track for 2 s after its last message (S1-C52, D-9).
- `{service}` in a topic is one of a fixed list of eleven names, the folder names in `services/`.
- `Topic` is read from its text with `FromStr`, because the messages do not name the camera. Only the printed form is read. An ID in another form, another prefix or an unknown name gives `TopicError::UnknownTopic` with the code `unknown_topic`.
- `TopicFilter` has the variant names of `Topic` with no ID. `accepts(&Topic)` tells if a topic agrees. `Display` gives the text with `+` in place of each ID. It is not read from text.

### Frame bus

| Item | Shape |
| --- | --- |
| Producer, consumer | M, D on the same device |
| Linux | Unix socket `/run/yardwarden/frames.sock` for headers; shared memory ring for pixels |
| Mac with a native detection service | TCP on the loopback address, port 7431, same headers, pixels follow the header |
| `FrameHeader` | `{camera, frame_time, seq, width, height, format, regions[], full_frame, handle}`: the fields of `Frame` without `pixels`, and `seq` and `handle`. Public fields, no constructor with all fields (G-I7) |
| `format` | `rgb24`, `nv12`, or `device` when both adapters share device memory (S1-R217). The Unix transport refuses `device` with `unsupported_format`; a later chain that shares device memory changes this (G-J10) |
| Rule | The ring has 3 slots for each camera. A new frame replaces the waiting frame of its camera, which is the oldest one that no consumer holds (S1-R209). If none waits, it gets the lowest slot that no reader holds. If a reader holds all three, the new frame is dropped, `dropped()` rises by 1, and `send` gives `Ok` (G-J6) |

Frame bus on Linux:

- Each header and each message of the reader is a length of 4 bytes, big-endian, and then JSON of 64 KiB at most.
- `seq` is a 64-bit number. It starts at 1 for each camera and rises by 1 for each frame that passes the checks, also for a dropped one, so the reader can see a gap.
- `width` is from 1 to 7680 and `height` from 1 to 4320, both 32-bit numbers. The writer refuses another size with `out_of_range`, and the reader makes the same check on each header (G-J8).
- `regions[]` has boxes. `handle` is the slot number, from 0 to 2.
- The reader sends `"next"` to ask for a frame. The writer sends a header only as the answer. A frame that waits is not held, so a newer frame of its camera replaces it (G-J3, G-J4).
- The reader sends `{"free":{"camera":"<id>","handle":2}}` to free a slot (G-J4). A `free` for a slot that this reader does not hold is ignored (G-J11) and gives one log line (G-K19).
- Each slot has its own shared memory. The writer opens it with a new name, removes the name at once, and sends the file descriptor with each header. A frame of another length gets a new memory for its slot, so a held slot is never replaced (G-J5).
- More than one reader can connect. Each frame goes to one reader.
- When a connection ends, the writer first frees the slots of that reader and then closes the connection (G-J11). A bad message from a reader closes its connection; the writer and the other readers go on.
- `rgb24` has width x height x 3 bytes. `nv12` has width x height + 2 x (width / 2, rounded up) x (height / 2, rounded up) bytes. There are no filler bytes.
- The memory of a camera stays until the writer is dropped. This limit is accepted.
- `dropped()` counts the frames that the ring replaced or refused. A frame whose header could not be sent is not counted; the log has the fault (G-K20).
- The motion service logs a rise of `dropped()`, once a minute at most, with the count and the reason "the reader is slower than the camera" (G-K18, ST-37).
- The frame bus logs its other faults with one `warn` line, never with the content of a message (G-K19, ST-37): a connection that ends with an error, with the code; a reader that cannot connect, with the code, one line for a row of errors until a reader connects; a `free` for a slot that the reader does not hold, with the camera ID and the slot number and no code, one line for each (G-L12). A reader that closes its connection is no fault.
- `send` refuses a header of more than 65,536 bytes with `header_too_large` before the frame gets a slot. After an error of accept, the writer tries again at the next `send` (G-K21).
- A handle above 2, or a header with no file descriptor, gives `io_error` at the reader (G-K21).
- `write_message` gives `Io` for a value with no JSON form. After `HeaderTooLarge` or `Refused` the bytes stay, and the caller closes the connection (G-K21).
- A shared memory of length 0 is not part of the interface. No test fills the shared memory; this limit is accepted (G-K21).

### Adapter traits (`yw-adapter-api`)

```rust
pub trait InferenceAdapter: Send + Sync {
    fn report(&self) -> AdapterReport;
    fn load(&self, artifact: &ModelArtifact) -> Result<Box<dyn LoadedModel>, AdapterError>;
}
pub trait LoadedModel: Send {
    fn run_tensor(&mut self, images: &Tensor) -> Result<Vec<Tensor>, AdapterError>;    // each adapter writes it
    fn run(&mut self, batch: &TensorBatch) -> Result<Vec<Tensor>, AdapterError> { .. } // provided (G-K4)
}
pub trait DecodeAdapter: Send + Sync {
    fn report(&self) -> AdapterReport;
    fn open(&self, source: &StreamSource, spec: &FrameSpec) -> Result<Box<dyn FrameSource>, AdapterError>;
}
pub trait FrameSource: Send {
    fn next_frame(&mut self) -> Result<Option<Frame>, AdapterError>;
}
pub fn register(registry: &mut Registry);   // one for each adapter crate
```

The forms and the cases of each item are in "Forms" of "Revision 11" in `decisions.md`.

- `TensorBatch` is in `infer.rs`. `new(&[Tensor])` joins the images of a group, each of shape (C, H, W), to one tensor (N, C, H, W). Unequal shapes or another number of dimensions give `Unsupported`. No image gives the shape (0). `len()`, `is_empty()`, `tensor()` read it.
- `run_tensor` gives one tensor for each model output, in the order of `output.names[]` of the manifest, each with N as its first dimension. `run` calls it. With N = 0 `run` gives an empty list and does not run the model. An output with a wrong first dimension gives `Failed` (G-K4). `run_tensor` gives exactly one tensor for each name of `outputs`; an adapter that cannot gives `Failed`. `run` does not check the number (G-L13).
- A `TensorError` becomes `Failed` in an adapter and `unsupported_layout` in a decoder (G-E8).
- `open` does not wait for the first frame. `next_frame` blocks. `Ok(None)` is the end; after an error or the end, each call gives `Ok(None)` (G-K5).
- `Box<dyn LoadedModel>` and `Box<dyn FrameSource>` have no `Debug`.

`AdapterReport`, in `report.rs`: `{id: String, device: String, free_memory_bytes: u64, families: Vec<ModelFamily>, formats: Vec<NumberFormat>, measured_dps: Option<f64>, can_train: bool, experimental: bool, shares_frames: bool}` (S1-I33). `Clone`, `Debug`, `PartialEq`. Its fields are public, with no constructor with all fields (G-I7). It has no `Serialize`; C05 defines the message type (G-K2). The name of `measured_dps` gives the unit; it is `None` before the first measurement.

`AdapterError`, in `report.rs`: `Clone`, `Debug`, `PartialEq`, `Eq`, `code(&self) -> &'static str` (G-K3). Each text starts with `<code>: `.

| Variant | Code | Rule |
| --- | --- | --- |
| `Unavailable` | `unavailable` | The device, its library or its program is not there. It has no reason; the log has it (G-K9) |
| `Unsupported { what: String }` | `unsupported` | A repeat gives the same error |
| `OutOfMemory` | `out_of_memory` | The device has too little free memory |
| `Failed { detail: String }` | `failed` | `detail` has no address and no content of a file |

`Registry`, in `registry.rs`, has `Default` (G-I15) and keeps the order of adding. `add_inference(Arc<dyn InferenceAdapter>)` and `add_decode(Arc<dyn DecodeAdapter>)` add at the end. `inference(&self, ModelFamily, NumberFormat) -> impl Iterator<Item = &Arc<dyn InferenceAdapter>>` gives the adapters whose report has both; `decoders(&self) -> impl Iterator<Item = &Arc<dyn DecodeAdapter>>` gives all decoders. The caller takes the first one; the next one is the fall back of D07. The caller adds the CPU last (G-K6). `inference` reads the reports at each call, so a service calls it at a load, not for each frame.

`register` adds only what is there and logs a warning for an absent library (G-K7). Exception: the CPU decoder is always added (G-L18).

### Rust interfaces of `skeleton`

The cases of the items of C29, A20 to A33, F01, F02, R03 and R22 to R31 are in "Forms" of "Revision 11" in `decisions.md`, by step. Those of S22 to S29, V11, V12, M10, M11, D15 to D19, E13 to E16 and H50 to H55 are in the paragraphs "Forms" of "Revision 12", which also has the forms of S28, W31 to W33, X15 and X16. "Revision 13" adds to the forms of F01, R23 to R25, R27 to R30, S23 and S24, and has those of R32, R05, R08, R09, R11 and X17. "Revision 15" has the forms of K34, D20, S30, V14, H56 and M13, the division of D17 and of H50, and the text of the committed steps S27, V12, M11, D19 and D16. "Revision 16" has the forms of A34, X15, X16, E05, E17 to E20, H03, H57, H58, C30, W34 and W35, and the text of the committed steps D20, E14, H50, H56, H55, W32 and W33; its forms of X15 and X16 replace those of Revision 12. A newer revision goes before the older ones.

| Item | Form | Step |
| --- | --- | --- |
| `Clock` | `system()`, `set(at)`. `Clone`, and the copies have one time. `now()` gives an `Instant`. `monotonic()` gives a `std::time::Duration` from the start of the clock, 0 for a new set clock. `wait(Duration)` is async; its time counts from the first poll, not from the call, and a `wait` of zero ends at its first poll (G-I1, G-I2). On the system clock `wait` needs a tokio runtime with a timer; with no runtime it panics. `advance(Duration)` moves `now()` and `monotonic()` of a set clock and ends each `wait` whose time has come; it does nothing on a system clock. Past the range it does not panic: `now()` stays at the last `Instant`, `monotonic()` stops at `Duration::MAX`, and then each `wait` ends at its first poll. A part below 1 microsecond is kept and adds up: `monotonic()` shows it, and `now()` shows whole microseconds, rounded down | K23 |
| `kit::ids::new_uuid(&Clock)` | `Uuid` of version 7. Its time is `now()` in milliseconds; a time before 1970 counts as 0. Two IDs of one time are different. The crate `uuid` makes the random part (ST-41). The caller puts it in the ID type. Two accepted limits: from about the year 10889 the ID has only the low 48 bits of the milliseconds; `uuid` panics when the system gives no random bytes (G-I3) | K23 |
| `Bus` | `local()`. `Clone`. `publish(&Topic, &Message<T>)` and `subscribe(TopicFilter)`, which gives a `Subscription`, are async and give a `Result` with `BusError`. The local bus drops no message. A message with no subscriber is no error. The list of subscribers is in a `tokio::sync::Mutex`, and both functions await its lock (G-I9). `BusError` has one variant `Json`, with the text "the message cannot be written as JSON" and no `code()`; K03 adds the variants of MQTT, and `code()` if a caller needs it (G-J13). The local bus has no limit of memory, because it is for tests and for the pipeline test (D-3). K03 sets the limit of a subscription of the MQTT bus (G-J14) | K24, K03 |
| `Subscription` | `next()` is async and gives `Option<Received>`: `None` when all copies of the `Bus` are gone and no message waits. Each subscription gets each message that its filter accepts, in the order of `publish` | K24 |
| `Received` | `topic()`, `payload()`, `read::<T>()`. `read()` gives the `Problem` of `read_json` with no change and no topic. The service that reads the message counts it and logs the code with `topic()` (G-H5) | K24 |
| Kept messages of the local bus | Only a topic with `retained()` is kept, the last message for each topic. A new subscription gets the kept messages that its filter accepts before each new message, in the order of the topic text. `Received` does not show that a message was kept | K25 |
| `capture`, `Capture`, `Line` in `kit::log` | For tests. `capture()`, async, gives a `Capture` with the log lines of all threads of the process from this call on. One `Capture` lives at a time in a process: the next call waits, and starts with no line. `lines(&self, message: &str) -> Vec<Line>`: the lines with this text, the oldest first; `all(&self) -> Vec<Line>`. `Line {level: tracing::Level, fields: BTreeMap<String, String>}`: each field as text, and the text of the line with the name `message`. A text value has no quotes, `%value` gives the `Display` text, `?value` the `Debug` text, a number its digits. It uses its own `tracing::Subscriber`, the global one of the process; `tracing-subscriber` is not used. A test that starts a service calls it before the start (G-P2) | K34 |
| `Frame` | `{camera: CameraId, frame_time: Instant, width: u32, height: u32, format: PixelFormat, regions: Vec<NormBox>, full_frame: bool, pixels: Bytes}`. `Clone`, `Debug`, `PartialEq`. Public fields, no constructor with all fields (G-I7). The writer adds `seq` and `handle` for the header. `pixels` is `bytes::Bytes`: a new frame owns its bytes; a received frame is made with `Bytes::from_owner`, and the owner frees the slot when the last copy is dropped. A clone does not copy the pixels (G-J1). No other crate needs `bytes` to make or read a frame (G-J2). No log prints a `Frame` | K26 |
| `FrameHeader`, `PixelFormat`, `SlotId` | `FrameHeader`: the fields of "Frame bus", with `seq: u64` and `handle: SlotId`. `Clone`, `Debug`, `PartialEq`, `Serialize`, `Deserialize`. `PixelFormat`: enum `Rgb24`, `Nv12`, `Device`; `Copy`; JSON `rgb24`, `nv12`, `device`. `SlotId(pub u8)`: from 0 to 2; `Copy`; a plain number in JSON. The reader of a header does not refuse 3 or more (G-J7) | K26 |
| `Slots` | The slots of one camera, with no memory. `Default`. `target(&self) -> Option<SlotId>`: the slot that the next frame gets by the Rule of "Frame bus"; `None` when a reader holds all three. `put(&mut self) -> Option<SlotId>`: a new frame waits in the slot of `target()`; `dropped()` rises by 1 when it replaces a waiting frame, and when the result is `None`. `take(&mut self) -> Option<SlotId>`: gives the waiting frame to a reader, which then holds the slot; `None` when no frame waits. `free(&mut self, SlotId)`: no effect for a slot that is not held, for 3 or more, and the second time. `dropped(&self) -> u64`: the frames that the ring replaced or refused (G-J6, G-K20) | K27 |
| `SharedMemory` | `new(length: usize) -> io::Result<Self>`: name `/yw-<process ID>-<counter>`, only for the owner, removed before the function returns; for a name that exists, the next number. On Linux `fallocate` reserves the bytes, so a full `/dev/shm` gives an error and does not stop the process. `bytes_mut(&mut self) -> &mut [u8]`: exactly `length` bytes, all 0 at first. `file(&self) -> Arc<OwnedFd>`. `open(file: &OwnedFd, length: usize) -> io::Result<Mmap>`: reads only; a `length` above the size of the area gives the kind `UnexpectedEof`. The system can round the size up to a full page | K31 |
| `Ring` | The frames of all cameras. `Default`. `write(&mut self, &Frame) -> Result<(), FrameError>`: checks the size, the format and the number of bytes, in this order, then copies the pixels to the slot. It gives `Ok` also for a full ring. An error changes nothing: the waiting frame, `seq` and `dropped()` stay. `take(&mut self) -> Option<(FrameHeader, Arc<OwnedFd>)>`: the waiting frame of the camera that waits longest; a camera keeps its place when a newer frame replaces its waiting frame. `free(&mut self, CameraId, SlotId)`: as `Slots::free`; no effect for an unknown camera. `dropped(&self) -> u64`: the sum of all cameras. `PixelFormat::bytes(self, width: u32, height: u32) -> Result<usize, FrameError>` in `frame.rs` gives the number of bytes; `Device` gives `UnsupportedFormat` | K28 |
| `FrameError` | In `frame.rs`, with `code(&self) -> &str`. `OutOfRange`: `out_of_range`. `InvalidPixels`, for a wrong number of bytes: `invalid_pixels`. `UnsupportedFormat`: `unsupported_format`. `Io(io::Error)`: `io_error`. K32 adds `HeaderTooLarge`: `header_too_large`, and `Refused(Problem)`: the code of the `Problem`. Each text but that of `Refused` starts with `<code>: `. The caller reports the code, then connects again or skips the frame (G-J9) | K28, K32 |
| `write_message`, `take_message` | In `frame.rs`. `write_message<T: Serialize>(&T) -> Result<Vec<u8>, FrameError>`: the length of 4 bytes, then the JSON; more than 65,536 bytes of JSON give `HeaderTooLarge`. `take_message<T: DeserializeOwned>(&mut Vec<u8>) -> Result<Option<T>, FrameError>`: removes the first message; the bytes after it stay. `Ok(None)`: not all of the message is there, and the bytes stay. A length of 65,537 or more gives `HeaderTooLarge` when only its 4 bytes are there. A length of 0 gives `Refused` with `invalid_json` | K32 |
| `FrameWriter` | `bind(&Path) -> Result<Self, FrameError>`: not async, but needs a tokio runtime; with no runtime it panics. An old socket file is replaced; another kind of file gives `Io` and stays. `send(&self, &Frame) -> Result<(), FrameError>`: not async, does not wait for a reader; with no reader the frame waits (G-I10). `dropped(&self) -> u64`: as `Ring::dropped`. When the writer is dropped, its connections close; frames that a reader has stay readable | K29, K30 |
| `FrameReader` | `connect(&Path)`, async, `Result<Self, FrameError>`: no socket gives `Io`; it does not try again. `next(&self)`, async, `Result<Frame, FrameError>` (G-I10): waits with no busy loop; `Io` when the writer is gone. After an error the caller drops the reader and connects again; what a second `next` gives is not defined. A `next` that is dropped before its frame came loses nothing: the next call gives that frame, which can then be older than the newest one; this limit is accepted. A frame holds its slot until the last copy of its pixels is dropped. The connection stays open until the reader and all its frames are dropped (G-J12) | K29 |
| `ModelFamily`, `NumberFormat` | Enums in `crates/types/src/model.rs`: `Yolo26`, `Rfdetr`, `Yolox`; `Fp32`, `Fp16`, `Int8`. JSON: the names in lower case. `Copy`, `Ord`, `Hash`, `Serialize`, `Deserialize`, `ToSchema` (G-K1). C06 adds the other families | C29 |
| `ModelArtifact` | `{id: ModelId, file: PathBuf, family: ModelFamily, width: u32, height: u32, outputs: Vec<String>, labels: Vec<Label>, score_low: Score}`. `Clone`, `Debug`, `PartialEq`. Public fields, no constructor with all fields (G-I7) | A20 |
| `StreamSource`, `FrameSpec` | `Url(Secret<String>)` or `File(PathBuf)`; `Debug` does not show the address. `{camera: CameraId, start: Instant, width: u32, height: u32, format: PixelFormat}`; `Copy` | A21 |
| `sys.rs` of the CPU adapter | `default_library() -> PathBuf`: `ORT_DYLIB_PATH`, else the system name of the library. `load(&Path) -> Result<Environment, AdapterError>`: one library for each process; the same path gives the same environment; another path after a good load gives `Unavailable`; a failed load can be tried again (G-K8). When the library loads but its environment cannot be made, only the same path can be tried again; for another path the process starts again (G-L14). `free_memory() -> u64`: 0 when the system does not tell it; on a Mac it runs `vm_stat`. From A34, `start_program(&mut Command) -> io::Result<Child>` is `pub(crate)` and lets one start run at a time in the process; `free_memory` and the start of FFmpeg use it, because on a Mac a program that starts in the same moment gets the pipe of the other one (G-Q13) | A25, A26, A34 |
| `report.rs` of the CPU adapter | `report(measured_dps: Option<f64>) -> AdapterReport`: `id` "cpu", the three families, `fp32` only (G-K12). `speed(images: usize, time: Duration) -> Option<f64>`: `None` for a time of 0. The time comes from `std::time::Instant` (G-K11) | A26, A28 |
| `CpuInference` | `new(library: &Path) -> Result<Self, AdapterError>`, as `sys::load`. A refused model gives a fixed text in `what`; the log has the text of ONNX Runtime (G-K10). A file that is there but cannot be opened gives `Unsupported` (G-L15). The outputs are found by name, in the order of `artifact.outputs`. Each model uses at most the core count minus 1 threads (G-L16). `report()` has the speed of the last good run that was not empty; only the call of ONNX Runtime is timed (G-L17) | A27, A28 |
| `arguments` in `decode.rs` of the CPU adapter | `arguments(&StreamSource, &FrameSpec) -> Result<Vec<OsString>, AdapterError>`: the arguments of FFmpeg; it starts no program. An address that does not start with `rtsp://`, and the format `Device`, give `Unsupported`. The image is stretched to the size. No log shows the result | A33 |
| `CpuDecode` | `new(ffmpeg: PathBuf)`. The program is FFmpeg, or a script that starts it with `exec`; another script is not supported (G-L18). An absent program gives `Unavailable` at `open`. A bad exit status or a part of a frame gives `Failed` at `next_frame`, never with the text of FFmpeg (ST-30). A drop stops FFmpeg and waits for its end | A30 |
| Time of a decoded frame | `start` plus the time in the stream, and at least 1 microsecond after the last frame. No frame is dropped. For an address `start` is the time of `open`, so the times are early by the connect time (G-K13); M11 logs it (G-L10). A first frame with a negative time stays earlier than `start`. With no time from FFmpeg, a frame waits 1 s and then gets the last time plus 1 microsecond, the first frame `start` (G-L19) | A31 |
| `Letterbox` | `new(image: ImageSize, input: ImageSize) -> Result<Self, LetterboxError>`; `scale() -> f64`, the value before rounding; `pads() -> Pads`; `input(rgb24: &[u8]) -> Result<Tensor, LetterboxError>`: (3, H, W), values from 0 to 1, the filled part 114/255 (start value); `to_image([f32; 4]) -> Option<NormBox>`: left, top, right, bottom; `None` when no area is left or a value is not finite. Each side of the scaled image is rounded to the nearest pixel and is at least 1 (G-M7). `Copy`. `ImageSize {width, height}`, `Pads {left, top, right, bottom}`: `u32`. `LetterboxError`: `OutOfRange`, `out_of_range`; `InvalidPixels`, `invalid_pixels` | F01 |
| `yolo26::decode` | `decode(output: &Tensor, images: &[Letterbox], labels: &[Label], score_low: Score) -> Result<Vec<Decoded>, DecodeError>`: one `Decoded {detections: Vec<Detection>, removed: u32}` for each image, from the highest score. Another shape gives `UnsupportedLayout`, `unsupported_layout`. A score below `score_low` is removed and not counted; a bad row is removed and counted | F02 |
| `Motion` | `new(at: Instant, bounds: NormBox)`; `predict(&self, at: Instant) -> Option<NormBox>`, which changes nothing and cuts at the image edges; `update(&mut self, at: Instant, bounds: NormBox)`. Four filters with constant speed: centre x, centre y, width, height. The start values are in Revision 11 | R22 |
| `overlap`, `assign` | `overlap(NormBox, NormBox) -> f64`: the IoU. `assign(overlaps: &[Vec<f64>], lowest: f64) -> Vec<Option<usize>>`: one row for each track, from the oldest; a value below `lowest` is left out, then the largest sum of overlaps counts (S8-R09); `lowest` itself is a match; equal solutions: the older track, then the earlier detection (G-M8) | R23 |
| `Seen` | `{track: Track, start: Instant, full: NormBox}` in `tracker/mod.rs`. Public fields. `Clone`, `Debug`, `PartialEq`. `full` is the box with the estimated bottom; R24 sets it to the box, and R05 computes it. The box of `track` is the detected box of this frame, not the filtered one (G-M10). The first box of a track counts as its full box (G-M5) | R31 |
| `Numbers` | `new(CameraId)`; `give(&mut self, at: Instant) -> TrackId`: the time in microseconds, or the last number plus 1 when that is higher (D-8) | R31 |
| `Tracker` | `new(CameraId)`; `update(&mut self, at: Instant, &[Detection]) -> Option<Vec<Seen>>`: the tracks that this frame shows, from the oldest. `None`: the frame is not later than the last one and is ignored. A detection matches only a track with the same label. A track with no match for more than 2 s is removed. A lost track whose predicted box is fully out of the image gets no match by overlap (G-M10) | R24, R25 |
| `feet`, `zones_at` | `feet(&Seen) -> Option<Feet>` with `Feet {point: NormPoint, estimated: bool}`; `estimated` is true only when `full` differs from the box (G-M5). `zones_at(NormPoint, &[Zone]) -> Vec<&Zone>`: in the order of the IDs; an edge is inside, tolerance 1e-6; never a fence | R03 |
| `door_distance` | `door_distance(feet: NormPoint, height: f64, door: &Zone) -> f64`: 0 in the door area, else the distance to its nearest edge in box heights. It uses parts of the image width and height, so a distance along x is not equal to one along y; this limit is accepted (G-K16) | R26 |
| `Moment`, `Hit` | In `engine.rs`, public fields (G-K17). `Moment<'a> {at: Instant, seen: &'a Seen, feet: Feet, head: Option<&'a Head>, zones: &'a [Zone]}` with `height(&self) -> f64`, the height of `seen.full` (G-M11). `Hit {track: TrackId, kind: EventKind, entry: Instant, at: Instant, zone: ZoneRef, score: Score}`; `entry` is the entry into the zone | R27 |
| `Approach`, `Fence`, `Peek` | `Default`; `update(&mut self, &Moment) -> Option<Hit>`: `Some` in each frame in which the rule is true. One value holds the state of one person. `Approach` follows D-10, G-K14, G-K15 and G-M1: from 0.5 s of a stop, each frame that is not nearer than the frame before starts the movement again. Of two areas with equally near doors, the one with the lowest ID counts (G-M11). `Fence` and `Peek` give `None` until their chains | R27, R28, R29, R32 |
| `RuleEngine` | `new(camera: CameraId, zones: Vec<Zone>)`; zones of another camera are not used. `update(&mut self, &DetectionsMessage) -> Option<Update>`: the tracker stage and the rule stage; `None` as in `Tracker::update`. `apply(&mut self, at: Instant, &[Seen], &[Head]) -> Update`: the rule stage, which the replay (R17) calls with saved tracks; the caller gives times that rise (G-M11). `Update {tracks: Vec<ZonedTrack>, hits: Vec<Hit>}`: `tracks` has each label, the rules get only `person`, and each kind gives one hit for each track (D-7). R30 adds `events: Vec<Event>` and keeps `hits`. R08, R09 and R11 each add the event of their rule (G-M6) | R29, R30 |
| `reason::approach` | `approach(Seconds) -> String`: the sentence of R-039 with the time from `entry` to `at`, rounded down: seconds up to 120 s, whole minutes above (G-M11) | R30 |
| `Db` | `open(address: &Secret<String>) -> Result<Self, StoreError>`, async. `Clone`, and the copies share the connections. It holds a `sqlx::AnyPool`, so one SQL text serves SQLite and PostgreSQL (G-L1). It makes a SQLite file that is absent, but not its folder, and runs the migrations; two starts at one time are safe (G-L3). Its future is not `Send`: call it in `main` or in the test | S22, S23 |
| `StoreError` | `Database`: `database_error`, also for a file that is not a database, which does not change (G-M2), and for a SQLite file whose write lock another program holds for more than 5 s (G-N3). `Migration`: `migration_failed`. `SchemaTooNew`: `schema_too_new`. `InvalidRow(Problem)`: `invalid_row`. `code(&self) -> &'static str`. No `Clone` and no `PartialEq`. No text has the address (G-L2). `InvalidRow` has no source, so the caller of a read function logs the error with `reason = ?error`, which has the `Problem`: H56 for the routes, E03 for `open_events` (G-P7) | S22, S23, S29, S27 |
| `events.rs` of `yw-store` | All async, with `&Db` as the first argument. `save_event(&Event) -> Result<(), StoreError>`: one transaction; S24 saves a new event, S25 adds the update by a higher revision. `find_event(EventId) -> Result<Option<Event>, StoreError>`. `open_events() -> Result<Vec<Event>, StoreError>`: all cameras. `list_events(&EventQuery) -> Result<Vec<Event>, StoreError>`: from the newest start, equal starts by rising ID (G-L4). The triggers of a read event are in time order, equal times by the JSON name of the kind (G-N4). From S30 a higher revision replaces `revision`, `start_us`, `end_us`, `path` and all trigger rows; `saved_us`, `mark` and `images_deleted_us` stay; a revision that is not higher changes nothing (G-P8). An `events` row with no trigger row is not an event: no read function gives it. One row that cannot be read makes the call fail with `invalid_row` (G-P7) | S24, S27, S25, S26, S30 |
| `EventQuery`, `EventPlace` | `EventQuery {camera: Option<CameraId>, from: Option<Instant>, to: Option<Instant>, after: Option<EventPlace>, limit: u32}`: `from` is included, `to` is not; `limit` 0 gives an empty list. `EventPlace {start: Instant, id: EventId}`: the list goes on after this place. Public fields, `Copy` | S26 |
| `start(parts: Parts)` of a service | Puts the parts into an `Arc` and gives a tokio `JoinSet<()>`; the caller stops it. The API service has `start(&Arc<Parts>)`, because its routes use the same parts (G-L6). The function in a module is `start(&Arc<Parts>, &mut JoinSet<()>)` (G-I11). The first step of each service defines all fields of `Parts` | V11, M10, D15, E13, H50 |
| Fields of `Parts` | Public. All services: `bus: Bus`, `clock: Clock`. Motion also: `device: DeviceId`, `registry: Registry`, `frames: FrameWriter`, `cameras: Vec<CameraInput>`. Detection also: `device`, `registry`, `frames: PathBuf`, the socket of the frame bus (G-L5), `model: ModelArtifact`. Engine also: `device`, `db: Db`, `zones: Vec<Zone>`. API also: `db`. `Parts` of motion and detection have no `Debug` | V11, M10, D15, E13, H50 |
| `CameraStreams`, `settings` in `go2rtc.rs` | `CameraStreams {camera: CameraId, high: Secret<String>, low: Secret<String>}`. `settings(&[CameraStreams]) -> Result<Secret<String>, StreamError>`: the go2rtc settings as JSON text, all listeners on 127.0.0.1. Only `rtsp://`, `rtsps://` and `onvif://` are accepted, else `UnsupportedAddress`, `unsupported_address`. `${` in an address becomes `%24{` (G-L8). The start of an address is compared as it is: a scheme that is not in lower case, and an empty address, give `unsupported_address` (G-P10). From V14 the settings have `"srtp": {"listen": ""}`, so go2rtc 1.11.0 has only four sockets, all on 127.0.0.1: TCP for `api`, `rtsp` and `webrtc`, and UDP for `webrtc` (G-P11) | V12, V14 |
| `CameraInput` | `{camera: CameraId, source: StreamSource, width: u32, height: u32}`. A camera address goes only into the go2rtc settings. The source of a camera is the address of go2rtc, which has no password (G-L9) | M10 |
| Camera task of the motion service | One task for each camera sends its frames to the `FrameWriter`. A file follows the clock and ends its task. An address is opened again after 1, 2, 4, 8, then 10 s, and also when the delay of a frame differs by more than 5 s (start value) from that of the first frame; that frame is not sent (G-L11). The line "the stream started" has `delay_s` (G-L10). A row of frames with the same kind of fault gives one line (G-L23); a new code gives a new line, also after the stream is opened again. `shift_s` is the delay of the frame minus the delay of the first frame: above 0 when the frame time fell behind the clock. `sent` counts only the frames that the frame bus accepted. "no adapter decodes video" comes one time for each camera, and its task ends. A file that fails is not tried again. After a shift the task leaves the old decoder, which ends at its next frame or when FFmpeg stops after 5 s with no data (`-timeout` of A33); the service does not stop a decoder itself (G-P12, G-P13). From M13 the lines of a stream that ends and the shift line have `sent` and `unsent` (G-P14) | M11, M13 |
| `RegionInput` | `new(&Frame, region: Option<&NormBox>, input: ImageSize) -> Result<Self, HostError>`: `None` is the full frame. `tensor() -> &Tensor`, `scaling() -> Letterbox`, `to_frame(NormBox) -> Option<NormBox>`. Each pixel that the region touches belongs to it; the edges come from the `f32` value with no tolerance, so 0.1 of 640 pixels as a right edge gives one more pixel. `to_frame` takes a box in parts of the region as it was cut in whole pixels, which is the output of `scaling().to_image`; `None` when the box has no area in the frame after rounding to 6 decimals. A frame with the format `Device` or `Nv12` gives `unsupported_format`. A wrong number of bytes of the frame gives `invalid_pixels`, also when the region has all of its own (G-P6) | D19 |
| `Host`, `Found` | `load(&Registry, &ModelArtifact) -> Result<Self, AdapterError>`: the first adapter for the family and `fp32`; it blocks. `model() -> ModelId`. `find(&mut self, &Frame) -> Result<Found, HostError>`: `full_frame` gives one run on the full frame, else one group with all regions; no region gives no run. `Found {detections: Vec<Detection>, removed: u32}`: in the order of the regions, then from the highest score. The first tensor of a run is used; with none the error is `unsupported_layout` (G-L13). No `Debug`. `load` looks for the adapter first: a family with no adapter gives `Unavailable`, a family with an adapter and no decoder `Unsupported`. A frame with no region gives an empty `Found`, also when its format is not `rgb24`. A box with no area in the full frame counts in `removed` (G-P6) | D16 |
| `HostError` | `UnsupportedFormat`: `unsupported_format`. `Scaling(LetterboxError)`, `Adapter(AdapterError)`, `Decode(DecodeError)`: the code and the text of the inner error | D19, D16 |
| Task of the detection service | Loads the model, connects to the frame bus, and publishes one `DetectionsMessage` for each frame with a result, also with no detection. One model runs at a time on the CPU adapter (G-L16). A model that does not load, and a thread of the model that stops, end the task with one `error` line. D17 connects one time and logs each frame with a fault. D20 connects again after 1, 2, 4, 8, then 10 s (G-L5), also after a lost connection, with the line "the frame bus is not there"; the wait is 1 s again after a connection that gave a frame. From D20 a frame with an error has no message and one log line for a row of the same code, and a row of frames with removed rows has one line; the state is for each camera, and a frame with no fault ends the row (G-L23, G-P4). The states live as long as the task: a lost connection does not end a row (G-Q1) | D17, D20 |
| `live`, `tracks` of the engine | `live::start` keeps one `RuleEngine` for each camera, made at its first message with all zones. `tracks::publish(&Parts, CameraId, TracksMessage)` is `pub(crate)`. A late or bad message gives one `warn` line with `topic` and `code`, and no answer. E16 pushes the events into the `EventQueue` after the tracks message. From E05 a row of such messages of one topic with the same code gives one line, and a row of 2 or more gives the line "messages were ignored" with `count` at its end (G-Q3). From E19 `live::start` gives the `EventQueue` | E14, E16, E05, E19 |
| `EventQueue` | `persist::start(&Arc<Parts>, &mut JoinSet<()>) -> EventQueue`. `Clone`, `Debug`. `push(&self, Event)` does not wait. One task takes the events in their order, tries each save again after 1, 2, 4, 8, then 10 s with no end, and then publishes its `EventMessage` (G-L7). No event is put aside. E18: the queue has at most `QUEUE_LIMIT` = 1,000 events (start value); a push to a full queue is refused with an `error` line; `waiting() -> usize`; the line of a failed save has `waiting`. E19: `close().await -> usize` refuses new events, gives the task `STOP_LIMIT` = 5 s (start value) for the waiting events, logs each lost event and gives their number; `run::start_with_queue(parts) -> (JoinSet<()>, EventQueue)` is for a program, and `run::start` keeps its form. E20: before the first event the task sends the message of each open event of the store again, the oldest start first, and logs "the open events were sent again" with `count` (G-Q4) | E15, E18, E19, E20 |
| `app.rs`, `openapi.rs` of the API | `router(&Arc<Parts>) -> axum::Router`. `ApiError(pub Problem)`: `IntoResponse`. An unknown address gives `not_found`, a wrong method `method_not_allowed`. `groups() -> Vec<(&'static str, utoipa::openapi::OpenApi)>`: one entry for each contract file. H56 adds `From<StoreError>`: 500 with the code of the error, and one `error` line "the store did not do a call" with `code` and `reason = ?error`. From H56 a 4xx answer other than 404 and 405 logs one `warn` line "a request was refused" with `code` and `status`, with no input; the code that makes a 5xx error logs it (G-L21, G-P3). The `detail` texts are in the file that finds the fault (ST-55, G-Q5). A number that `StatusCode::from_u16` refuses gives the status 500 with the body as made and no line; from H03 each number that is not from 400 to 599 gives 500 and one `error` line "a problem has no error status" with `code` and `status`. From H57 each route file has its `<Group>Api`, and `groups()` has one name for each contract file; `workers.rs` is in the name `jobs` (G-Q6) | H50, H56, H03, H57, H58 |
| `EventList` | `{items: Vec<Event>}`: the 50 newest events. H55 adds `next_cursor: Option<String>`, `cursor` and `limit`. An empty parameter counts as absent, and only the printed form of a cursor is accepted (G-L20). A parameter that the route does not know is ignored. An answer has one `Problem`, in the order: a known parameter two times, `limit`, `cursor`. `limit=%2B5` and `limit=005` are 5; `limit=-0` is `out_of_range` (G-Q8) | H53, H55 |
| API client of the pages | `web/src/api/client.ts`: `EventList` and `Event` from the generated types; `ApiError` with `name`, `message` = the code, and `code`, and no other part of a `Problem`; `listEvents(cursor?)`. `no_connection` is also the code of a body that stops after the headers. No call takes an `AbortSignal`: a page that has ended ignores the answer (G-L22, G-Q9). W35: a 2xx answer with no list `items` gives `unknown_answer`. W34: `getSettings()`, and `instantText(micros, timeZone)` in `web/src/logic/time.ts` (G-Q10) | W32, W35, W34 |
| Event list page | `web/src/pages/Events.tsx`: for each event an `h2` with the time, one `p` for each trigger in the order of `triggers[]`, and one `p` "Zones: " with the zone names in that order, each one time, with ", " between them. An open event has the same entry. The time is `Intl.DateTimeFormat("en", {dateStyle: "medium", timeStyle: "full"})`, in the time zone of the browser until W34, then in the hub time zone (G-Q10) | W33, W34 |
| `Pipeline` of `yw-pipeline` | `START`, `CAMERA`; `Pipeline::start(clip, zones) -> Result<Pipeline, PipelineError>` with the public fields `router` and `bus`; `next_tracks() -> Result<Message<TracksMessage>, PipelineError>`, which moves the clock by 100 ms after each message of the clip. `start` sends detections of a probe camera until the engine answers, and then starts motion and detection. FFmpeg comes from `YW_TOOLS`, ONNX Runtime from `ORT_DYLIB_PATH`; an absent one gives `NoTool` (ST-59). From X16 a clip that gives no frame gives `Clip` with the name of its file (G-Q11, G-Q12) | X15, X16 |

### HTTP API

Base `/api/v1`. JSON. Session cookie `yw_session` or `Authorization: Bearer`. Lists use `?cursor=&limit=`. A list answer is `{"items": [...], "next_cursor": "<text>" or null}`. The cursor of events is `<start_us>_<event_id>`; the order is `start` from the newest, then rising ID. The contract files are `docs/api/<group>.json`, one for each route group; `/api/v1/openapi.json` serves the joined document (A7, D-41).

| Route group | Methods | Permission |
| --- | --- | --- |
| `/session` | POST, DELETE, GET | public, any role |
| `/setup/{discover,test-camera,suggest-zones,finish}` | POST | owner; before the first owner exists: public with the setup code |
| `/cameras`, `/cameras/{id}`, `/cameras/{id}/{rate,load,reference}` | GET, POST, PATCH, DELETE | read: viewer, guest (selected cameras); write: owner |
| `/cameras/{id}/zones` | GET, PUT | read: viewer, guest; write: owner |
| `/cameras/{id}/live` | POST (WebRTC exchange), GET (fragmented MP4 stream) | viewer, guest |
| `/cameras/{id}/talk` | POST, DELETE | viewer |
| `/cameras/{id}/move` | POST | owner |
| `/live` | GET (WebSocket: motion, tracks, events, status) | viewer, guest |
| `/events`, `/events/{id}`, `/events/{id}/{save,mark,images}` | GET, PATCH, PUT, DELETE | read and mark: viewer; save and delete: owner |
| `/modes`, `/modes/schedule` | GET, PUT | read: viewer; change: viewer, guest if permitted; schedule: owner |
| `/alerts`, `/alerts/{paths,subscriptions,test}` | GET, PUT, POST | read, subscribe: viewer, guest if permitted; paths: owner |
| `/recording/{settings,estimate,days}` | GET, PUT, POST, DELETE | read: viewer; write: owner |
| `/playback/{timeline,video,preview,clip}` | GET, POST | viewer; guest if permitted; clip download: owner |
| `/models`, `/models/{id}/{select,compare,approve,rollback}` | GET, POST | read: viewer; write: owner |
| `/labels`, `/jobs`, `/workers` | GET, POST, PATCH, DELETE | owner |
| `/worker/{pair,next,data,progress,result}` | POST, GET | worker token; `pair`: pairing code. Worker listener only (D-55) |
| `/people`, `/routines`, `/community` | GET, POST, DELETE | owner |
| `/search` | GET | viewer |
| `/rule-tests` | POST, GET | owner |
| `/cluster`, `/cluster/{switch,test-switch}`, `/health` | GET, PUT, POST | owner; `/health` read: viewer |
| `/devices`, `/devices/codes` | GET, POST, DELETE | owner |
| `/users`, `/guests`, `/activity`, `/backup`, `/evidence` | GET, POST, DELETE | owner |
| `/settings` | GET, PUT | read: viewer, guest; write: owner |
| `/evidence/key` | GET | public |
| `/internal/v1/{segments,motion-levels,settings,devices,saves,people,vectors}` | GET, POST | device token |

Files of the route groups (G-Q6). The base of a group is `/api/v1`, if the table gives no other one. The contract file is `docs/api/<name>.json`, and `groups()` has the same names.

| File of `routes/` | Addresses | Contract | Steps |
| --- | --- | --- | --- |
| `alerts.rs` | `/alerts`, `/alerts/{paths,subscriptions,test}` | `alerts` | H21 |
| `audit.rs` | `/activity` | `audit` | H06 |
| `backup.rs` | `/backup` | `backup` | H25, H26, H42 |
| `cameras.rs` | `/cameras`, `/cameras/{id}`, `/cameras/{id}/{rate,load,reference}` | `cameras` | H08, H10, H11 |
| `cluster.rs` | `/cluster`, `/cluster/{switch,test-switch}` | `cluster` | H33 |
| `community.rs` | `/community` | `community` | H41 |
| `devices.rs` | `/devices`, `/devices/codes`; `POST /join/v1/device` with no base, on the join listener | `devices` | H45, H49 |
| `enrich.rs` | `/people`, `/vectors` with the base `/internal/v1` | `enrich` | H44 |
| `events.rs` | `/events`, `/events/{id}`, `/events/{id}/{save,mark,images}` | `events` | H53, H55, H14, H15 |
| `evidence.rs` | `/evidence`, `/evidence/key` | `evidence` | H38 |
| `guests.rs` | `/guests` | `guests` | H36, H37 |
| `health.rs` | `/health` | `health` | H28 |
| `internal.rs` | `/segments`, `/motion-levels`, `/settings`, `/devices`, `/saves` with the base `/internal/v1` | `internal` | H18, H19, H43 |
| `jobs.rs` | `/jobs` | `jobs` | H31 |
| `labels.rs` | `/labels` | `labels` | H30 |
| `models.rs` | `/models`, `/models/{id}/{select,compare,approve,rollback}` | `models` | H29 |
| `modes.rs` | `/modes`, `/modes/schedule` | `modes` | H20 |
| `people.rs` | `/people` | `people` | H32 |
| `playback.rs` | `/playback/{timeline,video,preview,clip}` | `playback` | H22 |
| `recording.rs` | `/recording/{settings,estimate,days}` | `recording` | H12 |
| `routines.rs` | `/routines` | `routines` | H40 |
| `ruletest.rs` | `/rule-tests` | `ruletest` | H27 |
| `search.rs` | `/search` | `search` | H34 |
| `session.rs` | `/session` | `session` | H02 |
| `settings.rs` | `/settings` | `settings` | H13 |
| `setup.rs` | `/setup/{discover,test-camera,suggest-zones,finish}` | `setup` | H23, H24 |
| `talk.rs` | `/cameras/{id}/talk`, `/cameras/{id}/move` | `talk` | H35 |
| `users.rs` | `/users` | `users` | H07 |
| `video.rs` | `/cameras/{id}/live`; `/live`, with its handler in `src/live.rs` | `video` | H16, H17 |
| `workers.rs` | `/workers`; `/worker/{pair,next,data,progress,result}`, on the worker listener only; `GET /worker/v1/ca` with no base, on the worker listener | `jobs` | H31, H48 |
| `zones.rs` | `/cameras/{id}/zones` | `zones` | H09 |

- `routes::router()` of H52 merges all 31 files below `/api/v1`. H18 takes `internal.rs` and `enrich.rs` out and nests them at `/internal/v1` for the internal and the device listener. The routers of the join listener and of the worker listener are decided before `api-devices` and `api-models` start.
- H57 and H58 give each file its description and each name its contract file. After them, a step of a group changes its route file and its contract file only (D-41).
- A field of an answer that is `null` when it is not set is always in the answer and in `required` of its schema. No description has a Rust link (G-Q7).

`/events`, `/events/{id}` (G-H15): an answer has the fields of `Event` and also `saved_at`, `mark` and `images_deleted_at`, each `null` when not set. The two times are `Instant`. `mark` is `correct` or `false_alert`; the last mark wins. A second save or a second delete does not change its time.

`/alerts/subscriptions` (D-58): `GET` gives the public key of the platform (R-428). `POST {endpoint, keys {p256dh, auth}, replaces?}` saves the subscription of the browser for the signed-in user; answer 204. `endpoint` is an `https` address. `replaces` is the last address that this browser sent, when it differs from `endpoint`.

Detection service, device token: `POST /infer/v1/regions` with JPEG parts and a JSON header; answer: `Detection` list for each part (S1-I13).

Recorder and motion service, device token: `GET /stills/v1/{camera}?at=<us>`. The answer is a raw JPEG of the frame nearest to `at`, or 404 when `at` is out of the last 10 s (D-40).

Routes of other services, called with a device token over `kit::http`. No service crate imports another one (ST-52).

| Service | Routes |
| --- | --- |
| Stream | `POST /v1/exchange/{camera}`, `GET /v1/live/{camera}`, `POST /v1/discover`, `POST /v1/test`, `POST /v1/talk/{camera}`, `POST /v1/move/{camera}` |
| Recorder | `GET /stills/v1/{camera}`, `POST /v1/clips/{event}`, `GET /v1/files/{name}`, `DELETE /v1/days/{day}` |
| Motion | `GET /stills/v1/{camera}` |
| Detection | `POST /infer/v1/regions`, `POST /v1/check-model` |
| Enrichment | `POST /v1/text-vector` |
| Coordinator | `POST /v1/switch`, `GET /v1/survive` |
| Alert | `POST /v1/test-alert` |
| Playback | `GET /v1/timeline`, `GET /v1/video`, `GET /v1/preview`, `POST /v1/clip`, `POST /v1/burn-in` |
| Model | `/v1/catalog`, `/v1/upload`, `/v1/labels`, `/v1/jobs`, `/v1/approve` |

Listeners of each service (D-46). A route with a device token answers 404 on the public listener.

| Listener | Setting | Routes | Protection | Published |
| --- | --- | --- | --- | --- |
| Public | port 8080 | Pages, `/api/v1` without `/worker`, `/health/output` | Session | API service only, on `YW_BIND` |
| Internal | `YW_INTERNAL_BIND`, port 8081 | Routes with a device token | Device token | no |
| Device | `YW_DEVICE_BIND`, port 8443 | Routes with a device token | TLS with both certificates, device token | in `deploy/devices.yml`, on `YW_BIND` |
| Join | `YW_JOIN_BIND`, port 8444 | `POST /join/v1/device` | TLS with the hub certificate; the one-time secret of a join code. Open only while a code is valid (D-49) | in `deploy/devices.yml`, on `YW_BIND`; API service only |
| Worker | `YW_WORKER_BIND`, port 8445 | `GET /worker/v1/ca`, `/api/v1/worker` | TLS with the hub certificate; worker token or pairing code (D-55) | in `deploy/devices.yml`, on `YW_BIND`; API service only |
| Broker, internal | port 1883 | MQTT | none | no; on a Mac on the loopback address |
| Broker, device | port 8883 | MQTT | TLS with both certificates | in `deploy/devices.yml`, on `YW_BIND` |

Kit functions of `crypto` that other crates call: `random_bytes` (the only source of random numbers, with the exceptions of ST-41), `create_ca`, `create_device_key`, `sign_device` (D-36). `tls` has `JoinCode` (D-49). `log::capture` gives the log lines of a test (ST-30). K34 writes it, and K05 keeps it (G-P2).

Join code and pairing code: 42 characters of base32 (RFC 4648, no padding). The 26 bytes are the one-time secret (10 bytes) and the first 16 bytes of the SHA-256 of the hub CA certificate in DER form.

| Role in a join code | Content of the join answer |
| --- | --- |
| `device` | Hub CA certificate, device certificate, device token |
| `hub` | The same; the cluster CA certificate and a cluster certificate; the keys that hub devices share (`ca.key`, `cluster/ca.key`, the key file of D-26); `YW_DB_URL` with the database password; `YW_ETCD_URLS` |
| `witness` | Cluster CA certificate and a cluster certificate |

Status codes: 200, 201, 202, 204, 400 (shape), 401, 403, 404, 409 (state), 413, 422 (value), 429, 500, 503.

### Database

One schema for SQLite and PostgreSQL. Instants are `BIGINT` microseconds. IDs are `TEXT`. Structured values are JSON text.

| Migration file | Tables |
| --- | --- |
| `0001_base.sql` | `settings`, `devices`, `cameras`, `zones`, `events`, `event_triggers` |
| `0002_media.sql` | `segments`, `motion_minutes`, `clips`, `volumes` |
| `0003_tracks.sql` | `tracks`, `track_chunks` |
| `0004_users.sql` | `users`, `sessions`, `guests`, `tokens`, `activity` |
| `0005_alerts.sql` | `alerts`, `deliveries`, `subscriptions`, `schedules`, `warnings`. `subscriptions.user_id` references `users(id)` with `ON DELETE CASCADE` (G-E12) |
| `0006_models.sql` | `models`, `model_files`, `labels`, `label_images`, `jobs`, `comparisons` |
| `0007_enrich.sql` | `people`, `faces`, `plates`, `sounds`, `vectors`, `routines` |

Columns of `0001_base.sql`. A landed migration never changes (ST-15), so S23 writes the columns that S03, S04, S05, S08, H14 and H15 use also.

| Table | Columns |
| --- | --- |
| `settings` | `name` key, `value` JSON, `revision` |
| `devices` | `id` key, `name`, `name_key` unique, `joined_us`, `report` JSON or null, `report_us` or null |
| `cameras` | `id` key, `name`, `name_key` unique, `settings` JSON with no secret, `password` encrypted text or null, `created_us` |
| `zones` | `id` key, `camera_id` references `cameras`, `ON DELETE CASCADE`, `name_key`, `position`, `zone` JSON; unique (`camera_id`, `name_key`) |
| `events` | `id` key, `camera_id`, `track`, `revision`, `start_us`, `end_us` or null, `path` JSON, `saved_us` or null, `mark` or null, `images_deleted_us` or null. Indexes (`start_us`, `id`) and (`camera_id`, `start_us`) |
| `event_triggers` | `event_id` references `events`, `ON DELETE CASCADE`, `kind`, `at_us`, `zone` JSON, `score`, `reason`; key (`event_id`, `kind`) |

- Types: `TEXT`, `BIGINT`, `DOUBLE PRECISION`. `name_key` is the name in lower case. A zone name is unique for its camera.
- `events.camera_id` has no foreign key: an event stays after its camera is deleted, and `skeleton` saves no camera.
- `save_event` writes only a higher revision, and never changes `saved_us`, `mark` or `images_deleted_us` (G-H14).
- `saves.rs` writes these three columns. `mark_images_deleted(event, at)` sets the time of the image deletion. `user_state(event)` gives `{saved_at, mark, images_deleted_at}` (G-H16).

### Files

| Item | Path or format |
| --- | --- |
| Recording file | `<volume>/<camera_id>/<YYYY-MM-DD>/<HH>/<start_us>_<device_id>_<high or low>.mp4`, fragmented MP4, 10 s (A8), UTC folders |
| Event clip, snapshot | `<volume>/events/<event_id>/<device_id>_clip.mp4`, `snapshot.jpg`, `best.jpg` |
| Volume marker | `<volume>/.yardwarden-volume` with the volume ID (S1-X16) |
| Model file | `<data>/models/<model_id>/<version>/model.onnx`, `manifest.json`, converted files in `<adapter_id>/` |
| Evidence package | ZIP: `original/`, `copy.mp4`, `info.txt`, `manifest.json` (SHA-256 of each file), `manifest.sig` (Ed25519) |
| Backup | `age` file with a password; content: tar of `backup.json`, database rows, labels, models |
| Label data | COCO JSON plus image files (S1-I67) |
| Device records | `docs/devices.json`, in the format below (G-C8, G-D2) |

`docs/devices.json`:

```
{"experimental": ["hailo"],
 "records": [{"adapter": "nvidia", "device": "<name>", "version": "1.0.0", "date": "YYYY-MM-DD",
              "result": "pass", "map_difference": 0.7, "tester": "<name>"}]}
```

The file has the two lists `experimental` and `records`, and no other key. A record has exactly the seven keys of the example. `ci/release-check.sh` refuses each other form (R-636).

| Field | Value |
| --- | --- |
| `experimental` | Folder names in `crates/adapters/` |
| `adapter` | A folder name in `crates/adapters/` |
| `device`, `tester` | Text with at least one character that is not a space |
| `version` | The release version at the test, three numbers `<major>.<minor>.<patch>` |
| `date` | A calendar day, `YYYY-MM-DD` |
| `result` | `pass` or `fail` |
| `map_difference` | mAP points between the device and the CPU adapter: a finite number, 0 or more, also for a `fail`; at most 2.0 for a `pass` (R-114) |

An adapter is experimental if it is in `experimental` or has no `pass` record (R-113).

### Model catalog entry (`manifest.json`)

`{id, family, task, version, size, licence, licence_url, sha256, url?, supply, input {width, height, layout, scale, mean, std}, output {layout, names[]}, labels[], score_low, score_high, match_limit?, training}`. `supply` = `platform` or `user_file`.

A decoder takes the name of a class from `labels[]` by its number. It removes and counts a row with another class number, and a box with no area after the cut at the image edge (G-E2, G-E3).

| Task | Model | Licence basis | `supply` | On by default |
| --- | --- | --- | --- | --- |
| Detection | YOLO26 nano, small, medium | AGPL-3.0, S1-I52 | platform | nano (A5) |
| Detection | RF-DETR nano, small, medium, large | Apache-2.0, S1-I53 | platform | no |
| Detection | YOLOX nano, tiny, small | Apache-2.0, S1-I54 | platform | no |
| Pose | YOLO26 nano pose | AGPL-3.0, S1-I52, S13-I02 | platform | with peeking |
| Face detection | YuNet | MIT, publisher licence file | platform | no |
| Face vector | SFace | Apache-2.0, publisher licence file | platform | no |
| Text search | CLIP ViT-B/32 (LAION-2B) | MIT, publisher model card. The card calls surveillance use out of scope; this is advice of the publisher, not a licence term | platform | no |
| Sound | CNN14 (S5-I01) | not confirmed at the publisher | user_file | no |
| Plate detection, plate text | none selected | not confirmed | user_file | no |
| Appearance | OSNet (S4-I01) | not confirmed for the weights | user_file | no |
| Second check, summaries | endpoint of the user | the user checks | none | no |

A person changes `user_file` to `platform` only with a licence file in `docs/licences/models/` (D7).

### Service settings from the environment

| Name | Default | Meaning |
| --- | --- | --- |
| `YW_DATA` | `/data` | Database, keys, models, spool |
| `YW_RECORDINGS` | `/recordings` | First recording volume |
| `YW_BIND` | `127.0.0.1` in the native install, the LAN address in Compose | Address of published ports |
| `YW_BUS_URL` | `mqtt://broker:1883` | Broker. A device that is not the broker device uses `mqtts://<hub address>:8883` |
| `YW_INTERNAL_BIND` | `127.0.0.1:8081` in the native install, `0.0.0.0:8081` in Compose | Internal listener |
| `YW_DEVICE_BIND` | empty | Device listener. Empty: there is none |
| `YW_JOIN_BIND` | empty | Join listener. Empty: there is none |
| `YW_WORKER_BIND` | empty | Worker listener. Empty: there is none |
| `YW_ETCD_URLS` | empty | etcd members, `https://<address>:2379`, with commas between them. Empty: cluster mode off |
| `YW_TLS_DIR` | `/data/tls` | `ca.pem`, `device.pem`, `device.key`; on hub devices also `ca.key`. `cluster/` has the same files of the cluster CA, on hub devices and the witness only (D-50) |
| `YW_DB_URL` | `sqlite:///data/yardwarden.db` | Database (A4). With PostgreSQL the cluster files set `sslmode=verify-full` and the files of `YW_TLS_DIR/cluster/` (R-598); the store also accepts an address with no TLS. The tests of `yw-store` read this name too (D-59) |
| `YW_HUB_URL` | `http://api:8081` | Routes of the hub. A device that is not the hub uses `https://<hub address>:8443` |
| `YW_DEVICE_ID` | created at the first start, kept in `YW_DATA` | Device |
| `YW_LOG` | `info` | Log level |

All other settings are in the database and change with no restart.

### Command line

| Program | Commands |
| --- | --- |
| `yw-ruletest` | `run --tracks <file> --zones <file> --rules <file>`; prints one JSON line for each event; exit 0 |
| `yw-livetest` | `record`, `mark`, `report`; `report` exits 1 if a limit of S1-C77 to S1-C81 fails |
| `yw-agent` | `run`, `install`, `join <address> <code>`, `update`, `status`, `restore <file>` |
| `yw-worker` | `pair <address> <code>`, `run` |

## Decisions

| D-n | Decision | Alternative rejected | Reason |
| --- | --- | --- | --- |
| D-1 | The guardrails chain creates all crates, all dependencies, all lock files and an empty file for each module. | Each chain adds its own crates | Chains that run together must not share `Cargo.toml`, `Cargo.lock` or `lib.rs` |
| D-2 | The `skeleton` chain is the thin slice of S1 build steps 1 and 2, before the full rules. | Finish build step 1 first | One running path finds interface faults early; the rows of the chain table keep the S1 order as priority |
| D-3 | Services are libraries with a thin `main.rs`. The pipeline test joins them in one process with a local bus and a set clock. | Test only with containers | A deterministic check with no wall clock |
| D-4 | An adapter loads its vendor library at run time (`dlopen`). A missing library gives `Unavailable`. | Link at build time | One build with no vendor SDK; S1-R183 needs a fall back to the CPU |
| D-5 | Only the hub devices open the database: E, H, O, L, Q, and the playback copy of the hub. V, P, M, D, N, and playback copies on other devices use `/internal/v1`. The playback copy of the hub reads the index and asks the device that has the file. | A database connection from each device | S1-X14 keeps the database on the hub disks |
| D-6 | The recorder and the motion service keep unsent index rows and motion levels in a spool file and send them again. The hub ignores a row that it has. | Send once | S1-R56 |
| D-7 | An event is one visit of one person at one camera. Each rule that becomes true adds one trigger with its own kind, time, zone, score and reason. Each kind occurs one time. A new trigger and the close each raise the revision by 1 (G-G17). | One event for each rule | S1-R13 needs separate kinds; S1-R205 and S1-C66 need one alert that is updated |
| D-8 | The event ID is computed from the camera and the number of the track. The number is the time of the first frame of the track in microseconds, or the last number of this camera plus 1 when that is higher. New tracks of one frame get their numbers in the order of `detections[]` (G-G12, G-G13, G-M9). | Random ID; the start time in place of the number | Two active engines read the same message and give the same ID, so the second alert is rejected (S1-X48). Two persons who come in one frame have one start time |
| D-9 | The tracker follows ByteTrack Algorithm 1 with time in seconds, scores 0.1 and 0.6, and IoU limit 0.2 for both associations. A track with no match for more than 2 s (start value) matches again only by place: feet within 1 box height (start value) of the last feet, for 30 s. | Kalman prediction for 30 s | S1-C66; a free prediction of 30 s has no accuracy |
| D-10 | The approach rule needs a fall of at least 0.1 box heights (start value) over the 1.5 s, counted from the start of the movement to now (G-K14). | Any fall | Box noise gives small falls |
| D-11 | Head direction is an angle around the vertical axis: 0 to the camera, 90 to the right side of the image, 180 away. It comes from the nose, eyes and ears. A window has a `facing` arrow, default 180. | Head pose network | A28 |
| D-12 | The head is visible when 2 or more of the 5 face points have a confidence of 0.5 or more (start value). | One point | One point gives no direction |
| D-13 | Motion is measured on a grey image of 160 pixels width. A pixel changed when it differs by more than 25 of 255 from a background with a time constant of 5 s. A level below 0.2% is 0. A change of more than 60% of the pixels in one frame resets the background and gives 0. | Full-size difference | Low CPU load on the first hub; all numbers are start values (A21) |
| D-14 | The camera check compares entropy (dark), gradient sum (focus) and matching edges (moved) with the reference image. The limit is the mean minus 4 standard deviations of at least 20 normal images. A problem is reported after 3 failed checks in a row. | Fixed limits | A34; S11-R01 excludes short events; all numbers are start values |
| D-15 | A group closes at the maximum group size or after 10 ms. The maximum grows by 1 while the run time is below 100 ms (start value) and falls by 10% above it. | Fixed size | S1-C54; S2-F01, S2-C15 |
| D-16 | The device agent polls the output check of each local service every 2 s and restarts a service that reports a failure. | Only the coordinator restarts | S1-C12 and S1-C09 must hold with no hub |
| D-17 | One-copy services take a lease in etcd. The live device with the lowest place in the user's list gets the lease. A service with no lease stays in standby and has no outside effect. | Own votes | S1-X13, S1-X19, S1-R139 |
| D-18 | With cluster mode off, the lease is always held and etcd is not started. | etcd for one device | S1-R138, S1-R112 |
| D-19 | The holder of the hub lease adds the shared address to its network card. | External load balancer | S1-R141 |
| D-20 | Each catalog entry names its output layout. The family code reads only the layouts `yolo26_e2e` (N, 300, 6), `yolo26_dense` (N, n_c + 4, a), `rfdetr`, `yolox` and `pose_e2e`. A test image confirms the order of values at import. | Detect the layout from the shape | S13-I09 does not give the order (CF-195, CF-196) |
| D-21 | The web pages use React and Vite. The API types are generated from the OpenAPI file. | Hand-written client | ST-33 |
| D-22 | Live video uses go2rtc WebRTC through a POST. When WebRTC fails, the page reads the go2rtc route `/api/stream.mp4` with Media Source Extensions. Both go through the API address and `kit::http`. | go2rtc port open to the browser; the go2rtc WebSocket | Sign-in applies to each stream (S1-R284); no WebSocket client is necessary (G-B13) |
| D-23 | Playback sends fragmented MP4 to Media Source Extensions. A browser with no H.265 gets H.264 from the decode adapter. | HLS | S1-C08, S1-R237 |
| D-24 | Alerts use Web Push first and email second. Local devices use MQTT or a local HTTP call. | A cloud push service of the project | S1-X02, S1-R169, S1-R171 |
| D-25 | Until the user sets a secure address, email is the first path. | Refuse alerts | D6, S1-X31 |
| D-26 | Camera passwords use XChaCha20-Poly1305 with a device key file. User passwords use Argon2id. Backups use `age` with a password. | Own format | S1-X39, S1-R281 |
| D-27 | Evidence uses SHA-256 for each file and one Ed25519 signature for the list. The check page computes both in the browser. | Upload to a server | S1-R278 lets anyone check; the video stays local (S1-X38) |
| D-28 | A guest signs in as a user with the role `guest`, a start time, an end time and a camera list. | A link with no sign-in | S1-R284 |
| D-29 | A saved event has a time in the column `saved_us` of `events`. The hub counts the bytes of saved events on each volume and refuses a new save at the limit of A43. | Delete the oldest saved event | D10, A43 |
| D-30 | The recorder makes a clip by a copy of whole files from 10 s before the start to 10 s after the end, cut at key frames. | A new encode | S1-R115, S1-C42 |
| D-31 | The second check and the summaries call one HTTP endpoint with the chat-completions shape and an image. The user sets the address. The catalog contains no vision-language model. | A built-in model | D7, S1-X42 |
| D-32 | A package is an object with the label `package`. The built-in models do not have it. The page says that a model with this label is necessary. | Guess from bags | COCO label names (A16) have no package |
| D-33 | Home Assistant uses MQTT discovery messages. | A plug-in in Python | S1-I05; no fourth code base |
| D-34 | Rule tests read saved tracks. Tracks are saved at the detection rate in chunks of 60 s. | Save events only | S1-R263, S1-C15 |
| D-35 | The device agent runs as a host program with systemd or launchd. It has the only rights to restart, update, set the address and read disk health. | Rights for a container | Least privilege; S1-X23 needs a native part on a Mac |
| D-36 | TLS protects traffic between devices. Both sides show a certificate. The hub CA signs one for each device when it joins; the device makes its key and sends only the public key. On the join and worker listeners only the hub shows a certificate. The traffic inside one Compose network, and on the loopback address, has none. | TLS inside one device | ASVS V12; no gain inside one device |
| D-37 | The release version is one number for all parts, with the previous minor version supported on the bus and `/internal/v1`. | Version for each service | S1-R295, S1-R179 |
| D-38 | On a Mac the motion service runs in the container and decodes with FFmpeg. The Apple decode adapter runs only when the user starts the motion service natively. | Motion always native | A3, S1-X23 |
| D-39 | The community list is a checked JSON file in the repository and in each release. | A server | S1-X02 |
| D-40 | Snapshots and best frames come from the recorder's 10 s memory in high quality. After 500 ms with no answer the motion service gives the low-resolution still. The recorder keeps this memory in each recording mode. | Send images with each detection message | Bus load; faces and plates need the high-resolution stream; D12 needs raw images |
| D-41 | Each route group has its own description file. | One file for all routes | Chains that run together must not share a file (D-1) |
| D-42 | The first step of a service writes `run.rs` and an empty `start` function in each module that is not pure. A pure module of `standards.md` gets no `start` function; in motion and detection these are `level`, `regions`, `rate`, `tamper`, `group` and `share` (G-I12). `host` of detection gets none, because `run` calls it, and `persist` of the engine gets its own form with E15. Later chains fill the functions. In the skeleton, `main.rs` stays empty for the stream, motion, detection, engine and API services; a later step writes it when `kit::config` exists (G-E10). | Each chain edits `run.rs` | Chains that run together must not share a file (D-1). The pipeline test uses the libraries (D-3) |
| D-43 | The bus client is `rumqttc-v5-next` at exactly 0.35.0, under the name `rumqttc`, with `use-rustls-no-provider`. Only `crates/kit/src/bus.rs` uses it. | `rumqttc` 0.25.1 | Its TLS needs a `rustls-webpki` with five advisories (G-A1) |
| D-44 | Named time zones and local time use `jiff` with the features `alloc` and `tzdb-bundle-always` and no `std`. | `chrono` with `chrono-tz` | Both are unmaintained (G-A3); with no `std` the pure crates cannot read the clock (ST-21) |
| D-45 | The store uses fixed SQL text. An optional filter is a bound parameter. | A query builder | A builder accepts any built string (G-A4, ST-17) |
| D-46 | Each service has a public, an internal and a device listener. | One listener for all routes | The public port is on the home network, so a route with a device token must not answer there (R-591) |
| D-47 | `Bus::subscribe` returns after the SUBACK and subscribes again after each new connection. | Return at once | The client sends a queued PUBLISH before an earlier SUBSCRIBE (G-A1) |
| D-48 | The ONVIF sign-in is one function, `username_token`, in `services/stream/src/discover.rs`. It sends the SHA-1 digest of WS-UsernameToken and never the password. `Created` is the time of the camera, from `GetSystemDateAndTime`. | `PasswordText` | The protocol permits the digest or the plain password (G-A11); a camera refuses a time that differs too much from its own |
| D-49 | The join code names the hub CA. The agent accepts only a server whose chain has that CA. The hub sends the CA in its chain, stores only a hash of the secret, and opens the join listener only while a code is valid (10 minutes). | A first call with no check of the server | An attacker on the home network can intercept the first call (G-B1) |
| D-50 | A second CA, the cluster CA, signs only the hub devices and the witness. etcd (clients and members), PostgreSQL, the REST address of Patroni and the replication accept only its certificates. Each certificate of `sign_device` has `serverAuth` and `clientAuth`. | The hub CA for all | A camera or detection device could open the database or take a lease (G-B2) |
| D-51 | `utoipa` is a workspace dependency. `yw-types` derives the API schemas. | Copies of the types in `yw-api` | One definition for each type (G-B5) |
| D-52 | Web Push uses `aws-lc-rs` for ECDH, AES-128-GCM and ES256. The snapshot is a link in the message. The key pair is made one time and kept in `settings`, the private key encrypted as in D-26. | `p256` with `aes-gcm` | It is in `Cargo.lock` already (G-B4). The message has at most 3,993 bytes. A standby alert service needs the same key pair |
| D-53 | The service worker has its own Vite build, `web/vite.sw.config.ts`: one entry, format `iife`, output `/sw.js`. `npm run build` runs both builds. Only the built pages have `/sw.js`, so the browser test uses the build. | A second entry of the page build; registration with `type: "module"` | One file with no import registers as a classic script, also when it shares modules with the pages (G-C2). The type check needs another library set for a service worker (G-B8) |
| D-54 | The normal checks use a fake trainer and a small ONNX file. A T3 test exports both model families with random values and a fixed seed. | A trained model as a fixture | No weights in the repository (ST-47, G-B11) |
| D-55 | The worker connects only to the worker listener. The pairing code has the form of D-49. The worker reads the CA certificate, compares it with the code, and then sends the secret on a new connection that trusts only this CA. | A worker certificate; plain HTTP until a secure address exists | D16; the worker has no key library (G-B20) |
| D-56 | A private build makes the images on the CI runner and discards them after the tests. The job `stack` of `.github/workflows/t2.yml` does this. No job of `t2.yml` or `release.yml` sends an image to a registry or keeps an artifact. | Images in a registry | Files of a public repository can be public too (D14, S1-R306) |
| D-57 | The T2 jobs are in `.github/workflows/t2.yml` with `workflow_call`. `ci.yml` and `release.yml` call it. `release.yml` keeps the release gate, the workflow check and T1. | A callable `ci.yml` | One definition of T2; `ci.yml` would bring its schedule, branch conditions and T3 artifacts into a release (G-C7) |
| D-58 | A push address is unique in `subscriptions`, and the row belongs to the last user who sent it. The alert service deletes a row when the push service answers 404 or 410. The page sends the last address as `replaces`, and the hub saves the new row and deletes the old row of the same user in one transaction. The rows of a deleted user go with the user, by the foreign key (G-E12). The push path fails for an alert when one user who had a subscription at the start of the send gets no 2xx answer, or when there is no subscription. | Delete by the status code only | A push service can answer 201 for a replaced subscription, and the hub then counts a lost alert as delivered (G-D1) |
| D-59 | A test of `yw-store` uses the PostgreSQL server of `YW_DB_URL`, each test in its own schema `yw_test_<process ID>_<counter>`, which `options[search_path]` in the address selects. With no `YW_DB_URL` it uses a new SQLite file. Tests of other crates always use SQLite. `crates/store/tests/common/mod.rs` makes the address, drops an old schema of this name first, and drops only a schema of this name. The file has one public function, and each test file with `mod common;` calls it; all else in it is private and used by it (G-I13). | One database for each test | CI has one server for all tests (G-D3); a fixed `DO` block can make a schema with no built SQL text (ST-17) |

## Testing

| Component | Level | Method |
| --- | --- | --- |
| C, R, F | Unit and property tests | Tables of inputs, `proptest` with fixed seeds, made-up tracks (D8) |
| A | Conformance suite | The same suite for each adapter; it is skipped with a report when the device is absent; the CPU adapter always runs |
| K | Unit and local integration | Local bus, broker on the loopback address, set clock. For TLS, a `tokio-rustls` relay in front of the broker, because the pinned Mosquitto has no TLS |
| S | Integration | SQLite in a temporary folder at T0 and T1; at T2 the same tests on the PostgreSQL server of `YW_DB_URL`, each in its own schema (D-59) |
| V, P, M, D, E, N, O, L, B, Q | Service tests in process | Library calls with the local bus, set clock, fixture clips below 256 KiB, fixture ONNX models |
| H | Route tests | In-process router, SQLite, role table |
| W | Component and logic tests | Vitest, Testing Library, axe; Playwright with a fake API at T2. `webServer` in `web/playwright.config.ts` runs `npm run build` and `vite preview` on `127.0.0.1:4173` with `--strictPort` and `reuseExistingServer: false`; the output is in `dist/e2e` (G-D4) |
| T | Unit tests | pytest with a fake trainer. A TLS test makes its CA with the `openssl` command; no key is in the repository. Test data is in `worker/tests/data/` (ST-63). Export of real model shapes and a real short training run at T3 |
| U | Script and unit tests | Compose file check, agent with a fake runtime; etcd and PostgreSQL with TLS at T2; cluster tests at T3 |
| X | Pipeline test | Fixture clip -> motion -> detection -> engine -> database -> API at T1 |

The full check (T1) runs: format, lint, type check, archtest, all unit and in-process tests of the three languages, the pipeline test, and builds of the workspace and the pages. T1 uses no network except the loopback address. Tests find the programs of `ci/tools.lock` in `$YW_TOOLS/bin` and `$YW_TOOLS/lib`; an absent program is a failure (ST-59). Containers, PostgreSQL, a real broker with go2rtc, and the browser test run at T2. Speed, scale, cluster and long tests run at T3 or by hand on the device list.
