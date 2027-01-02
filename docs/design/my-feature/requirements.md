# Requirements: my-feature

`D0` to `D18`, `A1` to `A46`, `G-A1` to `G-A11`, `G-B1` to `G-B20`, `G-C1` to `G-C13`, `G-D1` to `G-D12`, `G-E1` to `G-E20`, `G-F1` to `G-F11`, `G-G1` to `G-G20`, `G-H1` to `G-H18`, `G-I1` to `G-I15`, `G-J1` to `G-J14`, `G-K1` to `G-K22`, `G-L1` to `G-L24`, `G-M1` to `G-M12`, `G-N1` to `G-N6` and `G-P1` to `G-P14` are entries of `decisions.md`. `D-n` is a decision of `architecture.md`.
"Set clock" is a test clock that the test moves. "Fixture" is a small file in `tests/fixtures/`.
A table column with a number and "start value" is a default that the user can change.

## C Types

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-001 | A detection must have the shape label, score and box, with box values from 0 to 1 of the full low-resolution frame. | S1-I32, A16, G-E3, G-F10 | JSON `{"label":"person","score":0.9,"box":{"left":0.1,"top":0.2,"right":0.3,"bottom":0.6}}` parses and prints the same; `left` 0.4 with `right` 0.3, or `top` -0.1, gives `Problem` code `invalid_box`. `left` 0.1 with `right` 0.1000001 gives `invalid_box`, because both print as 0.1; each accepted box reads its own JSON and prints it the same |
| R-002 | A label must have 1 to 64 characters: lower-case ASCII letters, digits, `-`, `_`, and single spaces between words. | A16, G-E1, G-E2 | All 80 COCO names, `package`, `license_plate` and `zzz` parse and print the same. `Person`, ` person`, `person `, `traffic  light` with two spaces, a tab, `é` and an empty text give `invalid_label`. No name is changed |
| R-003 | Each message must parse when it has unknown fields. | S1-R179, D-37, G-H2, G-H4 | Each sample message with an added field `x_new` parses to the same value. `schema` 0 and 2 give `unknown_value` with status 422; 4294967296 gives `out_of_range`; `"1"` gives `invalid_type`; absent and `null` give `missing_field`. Each message prints each field name one time and reads back equal |
| R-004 | An event ID must be the same for the same camera and track number on each device. | S1-X48, D-8, G-G13 | Two calls with camera `018f0000-0000-7000-8000-000000000001` and the number 1,000,000, given as an instant, give equal IDs; the number 1,000,001 gives a different ID |
| R-005 | A secret must never print its value. | S1-X39 | `Debug`, `Display` and JSON log output of `Secret("abc")` are `[redacted]` |
| R-006 | A zone must have one of the kinds door, approach, yard, window, fence or mask. | S1-R12, A23, G-F3, G-F5, G-G10 | Each kind parses; a fence needs 2 or more points, each other kind 3 or more; an `approach` zone with no `door_id` gives `invalid_zone`. A fence that crosses itself is accepted. A yard with the points (0.1, 0.1), (0.5, 0.5), (0.9, 0.9) gives `invalid_zone`. `inward` on a door, `facing_deg` on a fence and `door_id` on a yard give `invalid_zone` with the name of the field in the text; `null` in these fields is accepted. A zone with two faults gives the first code in this order: a fault of one value, a field of another kind, an absent `inward` or `door_id`, the points |
| R-007 | A fence line must have an inward side, and a window area a facing direction. | A26, D-11, G-F1, G-F5, G-G10 | A fence with `inward` of `left` and one with `right` parse and print the same; `inward` absent or `null` gives `invalid_zone`; `up`, `Left` and an empty text give `unknown_value`. A window with no `facing_deg` gets 180; 0 and 359.99 are accepted; -0.1 and 360 give `out_of_range`. A fence with no `inward` and one point gives the error for `inward` |
| R-008 | A detection rate must be from 1 to 30 frames per second, with the default 15. | S1-C50, S1-C07 | 0 and 31 give `out_of_range`; 1 and 30 parse; the settings default is 15 |
| R-009 | The camera settings must have the recording mode, rolling window, full quality, NAS storage and double recording with the S1 defaults. | S1-I09, S1-C16, S1-I10, S1-I30, S1-I31 | A new camera has `continuous`, 15 days, `all_days`, `off`, `off`; windows of 0 and 366 days give `out_of_range`; 1 and 365 parse |
| R-010 | The motion focus settings must have the S1 options and defaults. | S1-I44, S1-I45, S1-I46, S1-C57 | Defaults are on, `any_motion`, all cameras, 10 s; 4 s and 61 s give `out_of_range`; 5 s and 60 s parse |
| R-011 | The cluster settings must have the S1 options and defaults. | S1-I23, S1-I24, S1-I25, S1-I26, S1-I27, S1-I28, S1-C35, S1-I29 | Defaults are off, first device, no backup, `warm`, all services, `automatic`, 5 s, `stay`; 2 s and 61 s give `out_of_range` |
| R-012 | An ID must be read from each UUID text form and print in one form. | G-E5 | `018F0000-0000-7000-8000-000000000001` in upper case, in lower case, with braces, with `urn:uuid:` and with no hyphens gives equal IDs, and each prints as `018f0000-0000-7000-8000-000000000001`. A version 4 ID and the nil ID are read. `x` and an empty text in JSON give `invalid_id` |
| R-013 | A duration must be finite and not negative. | G-E6 | `Seconds` of -0.1, NaN and infinity give `out_of_range`, also at the start of the error text. `since` from -500,000 to 1,000,000 microseconds gives 1.5 s; equal instants give 0 s; a later instant as `earlier` gives `None`; the smallest to the largest instant gives 1.8446744e13 s, relative tolerance 1e-6 |
| R-014 | An adapter must get a group as one tensor and give one tensor for each model output. | G-E8, G-L13 | With a fake adapter: two images (3, 4, 4) give the input (2, 3, 4, 4) with the first image first; images (3, 4, 4) and (3, 4, 8) give `Unsupported`; no image gives an empty list and no model run; a model with two outputs gives two tensors in the order of `output.names[]`, each with 2 as its first dimension; an adapter that cannot give one tensor for each named output gives `Failed` |
| R-015 | Bad JSON must give the code of its fault. | G-E4, G-G1 to G-G5, G-G8, G-H6 | Each row of "Codes of JSON errors" below, with a detection, an ID and a mode as input, gives its code and status. `detail` has the line and the column and never the input value. `fields[]` has the name of an absent field and of a field that is present two times, and is empty when serde does not give the name. With `read_json`, for a mode in a field `mode`: `null` gives `missing_field`; `true`, `[]`, `{}` and 7 give `invalid_type`; an empty text gives `unknown_value`; `{"mode":}` and `1e999` give `invalid_json`; `mode` two times gives `invalid_type` with `mode` in `fields[]`. The codes are the same in an optional field, a list, a flattened message and as the full text, but `null` in an optional field counts as absent. The label `"P"` as the full text gives a `detail` that starts with "In the full value," and has no line and no column. A `Problem` that is printed and read is equal; a `Problem` whose `type` is not an address of the platform or has no code gives `invalid_type`. A `Problem` with another `title` than that of its code is read with no change; `status` 65536 gives `out_of_range` |
| R-016 | A name of a camera, zone or person must have 1 to 64 characters after the spaces at both ends are removed, and no control character. | G-F4, G-G9 | `"  Front  "` prints `"Front"`; 64 times `é` is accepted; a name with U+2028 is accepted; 65 times `é`, an empty text, spaces only, and a tab between letters give `invalid_name` with status 422 |
| R-017 | A track, its ID and its head points must have one JSON form. | G-G11, G-G14, G-H8 | `018f0000-0000-7000-8000-000000000001_1766000000000000` prints and reads the same; -5 as the number is read; no `_`, no number, `_+5`, `_05`, `_-0`, and 9223372036854775808 as the number give `invalid_id`. A track prints exactly `track`, `box`, `label`, `score`. A head with only a nose prints the four other points as `null` |
| R-018 | An event must have its ID and camera from its track, one trigger at least, and each kind one time. | G-G13, G-G17, G-H9 to G-H12 | No trigger, two triggers `approach`, triggers in the wrong time order, an `end` before a trigger, and 101 path points each give `invalid_event` with status 422. An open event prints `"end":null`. Two tracks with the numbers n and n+1 give different event IDs. Another `id`, `camera_id` or `start` gives `invalid_event`; each of these absent, or `triggers` or `path` absent, gives `missing_field` with status 400. Two triggers with one time, and two path points with one time, are accepted. `revision` 0 gives `invalid_event`; -1 and 4294967296 give `out_of_range`. A score of 2 in a trigger gives `out_of_range` |

## R Rules library

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-020 | The tracker must match detections with a score above 0.6 to tracks first, then detections from 0.1 to 0.6 to the tracks that are left. | S8-F01, S8-R09, S8-R11, S8-C05, A19, G-G16 | A track with a next box of score 0.3 at the same place keeps its ID; the same box with no track before it starts no track; a box with score 0.61 starts a track; a box with score 0.6 does not. A box with the label `car` at the place of a person gets a new track |
| R-021 | The tracker must refuse a match when the overlap (IoU) of the predicted box and the detection is below 0.2. | S8-C06, S8-X02 | Boxes with IoU 0.19 get different IDs; with IoU 0.21 the same ID |
| R-022 | The tracker must predict a box with the time between frames, not with a frame count. | S1-R210, A20 | A person who moves 0.1 image widths per second keeps one ID at 5 and at 15 frames per second on the same made-up path |
| R-023 | A lost person who is found in the same area in 30 seconds must keep the event. | S1-C66, D-9 | Feet 0.8 box heights away after 29.9 s: same track; after 30.1 s: new track; feet 1.2 box heights away after 5 s: new track |
| R-024 | The library must give the number, the path, the speed and the direction of each track. | S1-R195, D-8, G-G12, G-G15, G-M9 | A made-up track from (0.2, 0.5) to (0.4, 0.5) in 2 s has speed 0.1 image widths per second and direction 90 degrees (0 is up, clockwise), tolerance 0.001 and 0.1. Two persons in one frame at time t get the numbers t and t+1, in the order of `detections[]` |
| R-025 | The feet must be the bottom centre of the box. | S1-R196, S1-R238, A24 | Box (0.2, 0.1, 0.4, 0.7) gives feet (0.3, 0.7), `estimated` false |
| R-026 | When the feet are hidden, the library must estimate them from the last full box height and mark them. | A24, G-M5 | A track with height 0.6 whose box bottom goes from 0.7 to 0.4 in one frame with an unchanged top gives feet y 0.7 and `estimated` true |
| R-027 | The library must find the zones that contain the feet. | S1-R196, S1-R238 | Feet inside a polygon give its ID; feet on an edge count as inside; a box centre inside with feet outside gives no zone |
| R-028 | Approach must be true when the person is in the approach area and gets nearer to the door for 1.5 seconds. | S1-C62, A25, D-10, G-G16, G-K14 | A path toward the door for 1.5 s gives one trigger at 1.5 s, tolerance one frame; the same path for 1.4 s gives none; a path parallel to the door for 10 s gives none; a track with the label `car` on the first path gives none; a slower path gives its trigger when the fall reaches 0.1 box heights |
| R-029 | A stop or a step back below 0.5 seconds must not end an approach. | A25, G-K15, G-M1 | A path of 1.5 s with a stop of 0.4 s gives a trigger; with a stop of 0.6 s the 1.5 s start again; exactly 0.5 s starts again; a person who goes back for 0.5 s or more and then walks to the door gets a trigger 1.5 s after the turn, tolerance 0.3 s, also when the person is never as near as before |
| R-030 | Fence crossing must be true when the feet cross the fence line to the inward side. | S1-C63, A26, G-F1, G-F2 | Line (0.1, 0.5) to (0.9, 0.5) with `inward` = `right`: a step from y 0.4 to y 0.6 at x 0.5 gives a trigger at that frame, and the opposite step gives none; with `left` the reverse. A step past the end of the line gives none. A step that crosses more than one segment counts by its last crossing: inward gives a trigger, outward gives none |
| R-031 | Fence crossing must be true when the feet stay in the yard for 1 second. | S1-C63 | Feet in the yard for 1.0 s give one trigger; for 0.9 s none; estimated feet do not start this timer |
| R-032 | Peeking must be true when the person is in the window area for 3 seconds with the head turned to the window. | S1-C64, A27 | Head angle within 45 degrees of `facing_deg` for 3.0 s gives a trigger; 46 degrees gives none; 2.9 s gives none |
| R-033 | Peeking must be true when the person is in the window area for 8 seconds and the head is not visible. | S1-C65, S1-R291, A27 | No head data for 8.0 s from the entry gives a trigger; for 7.9 s none; a visible head turned away stops this timer |
| R-034 | The library must compute the head direction from the nose, eyes and ears. | A28, D-11, D-12 | Nose midway between both ears gives 0 degrees; nose at the right ear gives 90; ears with no nose and no eyes give 180; one face point only gives `not_visible`; tolerance 1 degree |
| R-035 | Each rule must give the same result at each frame rate. | S1-R210 | The approach, fence and peeking samples at 5, 15 and 30 frames per second give triggers whose times differ by one frame interval at most |
| R-036 | Each rule time must be a setting with the S1 value as default. | S1-R239 | With approach time 3.0 s, the path of 1.5 s gives no trigger; times below 0.1 s and above 600 s give `out_of_range` |
| R-037 | One visit of one person must be one event with one trigger row for each kind that became true. | S1-R13, S1-C43, D-7, G-N4 | A path that approaches the door and then crosses the fence gives one event with kinds `approach`, `fence_crossing`; the same rule true two times gives one row |
| R-038 | An event must close when the person left and did not return in 30 seconds. | S1-C44 | The last frame at 100 s gives a close at 130 s with `end` 100 s; a return at 129 s keeps it open |
| R-039 | Each trigger must have a reason in one sentence, and the reason of an event must be the sentences of its triggers. | S1-R42, S1-R267, G-G17, G-M6 | Each sentence of "Sentences of the triggers" below, with the time from the entry into the zone to the trigger; 1.5 s gives "1 second". Two triggers give two sentences in the order of their time, with one space between them. Each hit gives one event with its sentence |
| R-040 | The level must follow the S1 table for the kind and the mode. | S1-I49, S1-I50, S1-I51 | The nine pairs give: approach `record_only`, `notify`, `notify`; fence crossing and peeking `notify`, `urgent`, `urgent` for home, away, night |
| R-041 | A known face must lower the level of an approach-only event by one step and no other event. | S1-X29 | Approach in away with a known face gives `record_only`; fence crossing and an event with approach and peeking stay the same |
| R-042 | The event level must be the highest level of its triggers. | S1-R205, D-7 | Approach then fence crossing in away gives `notify`, then `urgent` |
| R-043 | A schedule must set the mode by day of the week and local time. | S1-R15 | "Night 22:00 to 06:00 each day" gives `night` at 23:00 and 05:59 and `home` at 06:00; a change of summer time keeps the local times |
| R-044 | A manual mode change must hold until the next scheduled change. | A30 | Manual `away` at 21:00 with a schedule change at 22:00 gives `away` at 21:59 and `night` at 22:00; with no schedule it holds with no end |
| R-045 | The library must suggest a routine after 5 approach events with a similar time, path and duration in 14 days. | S1-C67, S1-D08, A32 | 5 events within 30 minutes of the median time, with durations up to 1.5 times the median and paths within 1 box height, give one suggestion; 4 events, or one path out of the limit, give none |
| R-046 | An event must match a routine only when its time, path and duration are within the limits. | S1-R280, S1-X49, A32 | An event 31 minutes from the usual time, one with 1.6 times the duration, and one with a different path give `no_match` |
| R-047 | A routine must apply to approach-only events in home mode, and in away and night only when the user turned that on. | S1-X36, A31 | Fence crossing never matches; an approach in night with the option off gives `no_match`, with it on `match` |
| R-048 | A routine must end 30 days after its last match. | S1-C68 | A match at day 0: active at day 30, ended after day 30 |
| R-049 | The rule test must apply rules to saved tracks with the same code as the live engine. | S1-R50, S1-R263, A42 | The live sample and the replay of its saved tracks give the same event IDs, kinds and times |
| R-050 | The rule test must list the alerts that stay, go away and are new. | S1-R264 | An approach area cut in half gives the expected three lists on the made-up track set |
| R-051 | A command-line tool must run the rule test on a file of tracks. | S1-R307 | `yw-ruletest run` on the sample prints one JSON line for each event and exits 0; a missing file exits 2 with the file name |
| R-052 | A person seen on two cameras must join one group only when the appearance match has a measured limit and the time is within the limit. | S1-R85, S1-C43, A29 | With no `match_limit` in the manifest: no join; similarity at the limit within 30 s: join; below the limit or after 30 s: none |
| R-053 | A joined group must not hide an alert of any of its events. | A29 | Two joined events give two levels; the group has the highest one |

Sentences of the triggers (R-039):

| Trigger | Sentence |
| --- | --- |
| Approach, 2 s | "Person in the approach area for 2 seconds, moving nearer to the door." |
| Fence line | "Person crossed the fence line to the inner side." |
| Yard, 1 s | "Person in the yard for 1 second, inside the fence." |
| Peeking, head turned, 9 s | "Person in the window area for 9 seconds, with the head turned to the window." |
| Peeking, head not visible, 8 s | "Person in the window area for 8 seconds, with the head not visible." |

## F Model families

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-080 | A frame or region must be scaled to the model input with its shape kept and the rest filled. | A17, A18, G-M7 | 640 x 360 into 640 x 640 gives scale 1.0 and pads of 140 above and below; a box maps back within 0.001; the scaled size is rounded to the nearest pixel and is at least 1 |
| R-081 | The YOLO26 family must decode the end-to-end output of at most 300 rows. | S13-I09, S13-C09, S13-R02, D-20 | A tensor (1, 300, 6) with one row above the limit gives one detection with the correct label and box. With 80 labels, a row of class 80 and a box that is out of the image are removed, and the count is 2. Other shapes give `unsupported_layout` |
| R-082 | The YOLO26 family must decode the dense output with NMS. | S13-I10, S13-R04, S13-X05, A17 | Two boxes of one class with IoU 0.8 give one detection; of two classes give two |
| R-083 | The RF-DETR family must decode its output with no NMS. | S1-R65, S1-I53, D-20 | A fixture tensor with two queries above the limit gives two detections; boxes given as centre and size become corners |
| R-084 | The YOLOX family and a user's ONNX file must decode through their manifest layout. | S1-I54, S1-I55, D-20 | Fixture tensors give the expected boxes; a manifest with an unknown layout gives `unsupported_layout` |
| R-085 | Results below the low score limit of the model must be removed. | S1-R194, S1-R246, A19 | With `score_low` 0.1: 0.09 is removed and 0.1 stays; two models with different limits differ |
| R-086 | Results with an impossible size for their part of the image must be removed. | S1-R194, A19 | With 200 or more seen heights in a grid cell, a box above 2 times the highest or below half of the lowest (start values) is removed; with fewer than 200 none is removed |
| R-087 | The pose family must give the 5 face points with their confidence. | S1-R198, S13-I26, A27 | A fixture tensor gives nose, eyes and ears in image values, tolerance 0.001 |
| R-088 | A manifest must have a licence, a SHA-256 value, a task, a layout and labels. | S1-R241, D7 | A manifest with no `licence` or no `sha256` gives `invalid_manifest` with the field name. A `labels` entry that is not a label of R-002, or that occurs two times, gives `invalid_manifest` with the entry, for example `labels[3]` |
| R-089 | Vectors must be scaled to length 1 before they are compared by cosine. | S3-D03, S3-R03, S8-D06 | (3, 4) and (6, 8) give 1.0; a zero vector gives `invalid_vector`; tolerance 1e-6 |

## A Adapters

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-100 | Each adapter must report its device, free memory, model families, number formats, measured speed and training ability at its start. | S1-I33, G-K2, G-K3, G-L17 | The report of each adapter has all fields; `measured_dps` is above 0 after the first measurement. The codes of `AdapterError` are `unavailable`, `unsupported`, `out_of_memory` and `failed` (G-G6). A failed run keeps the last speed |
| R-101 | The core must select an adapter by its abilities. | S1-X22, S1-X01 | A registry with two fake adapters returns the one that supports the family and format; no vendor name is in the call |
| R-102 | When an adapter fails, the platform must use the CPU adapter and warn the user. | S1-R183 | A fake adapter that returns `Failed` leads to the next group on the CPU adapter and one `adapter_fallback` warning |
| R-103 | The CPU adapter must run ONNX models with ONNX Runtime. | S1-I34, S1-R182, G-K8, G-K10, G-L14, G-L15 | The fixture model gives the expected tensor, tolerance 1e-4; an absent library gives `Unavailable`, and a second call with the good path works |
| R-104 | The CPU decode adapter must turn a stream into frames with FFmpeg. | S1-I34, S1-R116, G-L9, G-L18 | A fixture clip of 30 frames gives 30 frames of the stated size with rising times; an absent program gives `Unavailable`; an absent clip gives `Failed`, and then `Ok(None)`; the address that a service gives to FFmpeg has no user information |
| R-105 | Each decode adapter must give frames in time order. | S1-R187, G-K13, G-L19 | The conformance suite finds rising `frame_time` for each frame; a frame with no time, or an equal time, gets the last time plus 1 microsecond |
| R-106 | The NVIDIA adapter must decode with NVDEC and run ONNX models with CUDA or TensorRT. | S1-I35 | On the device: the conformance suite passes. With no device: `Unavailable` |
| R-107 | The Intel adapter must decode with VA-API or Quick Sync and run models with OpenVINO. | S1-I36 | As R-106 |
| R-108 | The Apple adapter must decode with VideoToolbox and run models with Core ML as a native program. | S1-I37, S1-X23 | As R-106 |
| R-109 | The Jetson adapter must decode with NVDEC and run models with TensorRT. | S1-I38 | As R-106 |
| R-110 | The AMD adapter must decode with VA-API and run models with ONNX Runtime and ROCm. | S1-I39 | As R-106 |
| R-111 | The Coral, Hailo and Rockchip adapters must run converted models with the vendor runtime and decode on the host. | S1-I40 | As R-106, one suite run for each |
| R-112 | An adapter must convert the ONNX master file to the device format when necessary and keep the result. | S1-R182, S1-I21 | The first load writes the converted file; the second load reads it; a changed SHA-256 converts again |
| R-113 | An adapter must be marked experimental until a person records a test on the real device. | S1-R292, G-C8 | `docs/devices.json` has the format of `architecture.md`. The report has `experimental` true for an adapter in the list `experimental`, also with a `pass` record; for one with no record; and for one with only `fail` records. It is false for an adapter that is not in the list and has a `pass` record. The hub shows the mark. The first file has all nine adapters in `experimental` |
| R-114 | Each device must be within 2 mAP points of the reference device on the same test video. | S1-C03, S1-R185, S1-R298 | The device test compares the mAP of the adapter with the CPU adapter; a difference above 2.0 points refuses the converted model |
| R-115 | An adapter with no support for RF-DETR must still offer a YOLO-type model. | S1-X24 | Each adapter report has `yolo26` or `yolox` in its families |

## K Service kit

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-130 | Services must send messages through the MQTT broker and connect again after a loss. | S1-I05, S1-R113, D-43 | With the pinned Mosquitto on the loopback address: after a broker restart, the next QoS 1 message arrives; waits between attempts are 1, 2, 4, 8, then 10 s; an address that is not `mqtt://` or `mqtts://` gives `invalid_bus_url` |
| R-131 | A local bus must deliver the same messages in one process. | D-3 | The same test set passes on both bus kinds |
| R-132 | Each service must publish its output check each 5 seconds and answer it on `/health/output`. | S1-R155, A33 | With the set clock: one message each 5 s; a failed check answers 503 with the check name |
| R-133 | Rows for the hub must wait in a spool file when the hub is away and arrive one time when it returns. | S1-R56, D-6 | 100 rows with the hub away, a service restart, then the hub: the hub has 100 rows; a repeat gives 100 rows |
| R-134 | Camera passwords must be encrypted in the database. | S1-X39, D-26 | The stored bytes do not contain the password; a changed byte gives `cannot_decrypt` |
| R-135 | No log line may contain a camera password or a token. | S1-X39 | For each of the eleven services and the device agent: with the marker `yw-canary-7f3a` as each password and token that it uses, and after one refused connection, the log text is not empty and does not have the marker |
| R-136 | The frame bus must give the newest frame and drop old ones. | S1-R209, S1-R187, S1-R217, G-J3, G-J6, G-J8 to G-J10, G-K19 | With a slow reader, 10 frames written give frame 10 at the next read and a drop count of 9 minus those that were read. A frame whose number of bytes does not agree with its size and format gives `invalid_pixels`. The format `device` on the Unix socket gives `unsupported_format`. A message of more than 65,536 bytes of JSON gives `header_too_large`. A fault of the socket or of the shared memory gives `io_error`. A bad message of a reader gives one log line with the code and without its content |
| R-137 | The frame bus must work over TCP on the loopback address. | S1-X23, D-38 | The same test set passes with both transports; a peer address that is not loopback is refused |
| R-138 | A one-copy service must act only when it holds its lease. | S1-X13, S1-X48, D-17 | With a fake lease store and two copies, one copy publishes; after its lease ends the other one does; never both at one time |
| R-139 | With cluster mode off, the lease must always be held. | S1-R138, D-18 | A service with cluster mode off starts with no etcd address |
| R-140 | A subscription must be active when `Bus::subscribe` returns, and again after each new connection. | D-47, D-43 | A PUBLISH queued directly after `subscribe` returns arrives, 100 times of 100; with the broker stopped, `subscribe` returns only after the broker starts; after a broker restart, a message to the topic arrives with no new call |
| R-141 | A service must read the hub CA, its certificate and its key from `YW_TLS_DIR`. | D-36 | The three files of a test CA give a client setting and a server setting; an absent file gives `tls_file_missing` with its name; a damaged file or a key that does not fit the certificate gives `tls_file_invalid` with its name; no error text has key data |
| R-142 | The bus must use TLS with both certificates when `YW_BUS_URL` starts with `mqtts://`. | D-36, D-43 | Through a `tokio-rustls` relay that needs a client certificate: with a certificate of the hub CA the message arrives; with no certificate, with a certificate of another CA, and with a server certificate of another CA, no message arrives and the bus reports `tls_refused`; after a broker restart the next message arrives |
| R-143 | The kit must make a hub CA and sign a certificate for a public key of a device. | D-36 | `create_device_key` gives a key pair; `sign_device` with its public key, a device ID and two addresses gives a certificate that `rustls` accepts for these addresses and refuses for another, as a server and as a client; two folders give two independent CAs; a second `create_ca` in the same folder keeps the first CA; `ca.key` has the mode 0600; the certificate is valid for 10 years (start value) |
| R-144 | Routes with a device token must answer on the internal listener and the device listener only. | D-46 | `GET /internal/v1/settings` with a good token gives 404 on the public listener and 200 on the internal listener; `/api/v1/session` gives 404 on the internal listener |
| R-145 | The device listener and the HTTP client for other devices must use TLS with both certificates. | D-36, D-46 | With a certificate of the hub CA the answer is 200; with no client certificate, with one of another CA, and with a server certificate of another CA, the call fails and no route runs; with `YW_DEVICE_BIND` empty there is no device listener |
| R-146 | The first connection to a hub must accept only the hub whose CA the code names. | D-49, D-55 | TLS test servers, one call each: the hub gives 200; a server of another CA, a certificate for another address, and another key with the real CA certificate in its chain each give `hub_not_trusted`; a refused server gets no secret |
| R-147 | The kit must have a TLS listener that asks for no client certificate and can have an end time. | D-49, D-55 | A client that trusts the hub CA and has no certificate gets 200 for a given route and 404 for another; with an end time 10 minutes away, a call at 9:59 works and one at 10:00 is refused; with no end time it stays open; an empty bind setting gives no listener; the device listener still refuses this client |
| R-148 | A join code must have a secret and the fingerprint of the hub CA. | D-49 | Secret bytes 0 to 9 and the CA bytes `test` (ASCII) give `AAAQEAYEAUDAOCAJT6DNBAMIJR6WLGRP5KQMKWWQCU`; this text gives the same parts back, also in lower case and with spaces or `-` between characters; 41 characters, the character `1`, and unused bits that are not 0 give `invalid_join_code`; `Debug` output has no secret |
| R-149 | Each service program and the program of the device agent must read its settings at the start and stop on a signal. | G-E10, D-42 | For each of the twelve programs: with `YW_BUS_URL` of `http://x` it stops with exit 2 and one log line with `invalid_bus_url`. With the pinned broker on the loopback address it writes one log line `started`; then SIGTERM gives exit 0 |

## S Store

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-150 | The store must create and update its schema at the start. | S1-R131, A4, G-L3, G-M2, G-N3 | An empty database gets all migrations; a second start changes nothing; a newer schema than the program gives `schema_too_new`; two starts at the same time give one schema |
| R-151 | The store must run on SQLite and on PostgreSQL. | S1-R131, S1-I66, A4 | The same test set passes on both |
| R-152 | An event save must be complete before the call returns. | S1-R34, S1-R167, G-N4, G-P7 | After the call, a new connection reads the event with its reason; a failed write returns an error and leaves no part; triggers of one time are read in the order of the names of their kinds; an `events` row with no trigger row is not read |
| R-153 | The store must keep event revisions and trigger rows with no copy. | S1-X48, ST-36, G-P8 | The same event revision two times gives one event; an older revision after a newer one changes nothing; a higher revision replaces the start and all triggers, also when its first trigger is earlier, when a trigger of a saved kind has changed, and when a kind is gone |
| R-154 | The store must keep an index of recording files that ignores a repeat. | S1-R117, S1-R56 | The same file name two times gives one row; a query for a camera and period gives the files in time order |
| R-155 | The store must keep motion levels for as long as the video. | S1-R233, S1-C61 | When the last file of a period is deleted, its levels go; levels with video stay |
| R-156 | Events and tracks must go after 90 days, except saved events. | S1-C71, A45 | At day 91 an event and its tracks are gone; a saved event of the same age has its entry and its tracks |
| R-157 | The activity log must have the person, the time, the device and the action, and no call may change or delete a row younger than one year. | S1-I65, S1-X37, S1-C70 | The module has no update function; the cleanup at day 366 removes rows older than 365 days only |
| R-158 | The store must keep users, sessions, guests and tokens with hashes only. | S1-R284, S1-R285, D-26 | The table rows contain no password or token text; a cancelled token is refused at the next call |
| R-159 | The store must keep an alert until its delivery is recorded. | S1-R168 | An alert row stays `waiting` after a restart; it becomes `delivered` with path and time |
| R-160 | The store must keep models, labels, jobs and comparisons. | S1-I66, S1-I67, S1-C74 | Saved rows read back equal; the list of versions of a model is ordered from the newest |
| R-161 | The store must give the tracks of one camera for a period in time order. | S1-R263, D-34 | A query over 7 days returns chunks in order with no gap at chunk borders |
| R-162 | The store must keep saved states of events. | S1-X15, S1-X09, D-29 | `save` sets `saved_us`; the automatic cleanup query never returns a saved event |
| R-163 | The store must keep one row for each push address. | D-58, S1-X31 | The same address two times gives one row, with the keys and the user of the last save; a save with an old address of the same user leaves the new row and not the old one; when the save fails, the old row stays and there is no new one; an old address of another user stays |
| R-164 | The push subscriptions of a deleted user must go with the user. | G-E12, D-58 | Two users with two subscriptions each: after `delete_user` of one, only the two rows of the other stay. A delete that is rolled back changes nothing. A subscription with an unknown user is refused |

## V Stream service

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-180 | The service must connect to RTSP and ONVIF cameras with H.264 and H.265 through go2rtc. | S1-R09, S1-R114, G-L8, G-P10, G-P11 | For a camera with two addresses, the go2rtc settings have `{camera}_high` and `{camera}_low`; both codecs give `online`; an address with another scheme than `rtsp`, `rtsps` or `onvif` gives `unsupported_address`; a scheme that is not in lower case, and an empty address, give `unsupported_address`; the settings have `srtp` with an empty `listen` |
| R-181 | The service must connect again in less than 30 seconds after a camera returns. | S1-C04 | With the set clock, waits between attempts never exceed 10 s; `online` follows the first good frame |
| R-182 | The service must publish the state, size, codec and rate of each camera. | S1-R99, S1-X26 | A fixture stream of 15 frames per second publishes `fps` 15, tolerance 1 |
| R-183 | The service must give each frame a time. | S1-R186, S1-I43 | Frame times rise and differ from the capture time of the stream by less than 0.5 s |
| R-184 | The output check must fail when the newest frame is 5 or more seconds old. | S1-C36 | Age 4.9 s: ok; 5.0 s: failed with `stale_frame` |
| R-185 | A stopped stream service must affect only its own cameras. | S1-R99, S1-R110 | With two services, a stop of one leaves the cameras of the other `online` |
| R-186 | The service must find ONVIF cameras on the local network. | S1-R256 | A fake ONVIF device on the loopback address is in the result in 5 s with its address and name |
| R-187 | The service must test both streams of a camera with its password. | S1-R257 | Correct data gives size and rate of both streams; a wrong password gives `wrong_password` and no retry |
| R-188 | The service must send the user's voice to a camera that has a speaker, for one person at a time. | S1-R46, S1-R270, S1-X32, S1-R273 | The second request gets `talk_busy`; a camera with no back channel gives `talk_not_supported` |
| R-189 | The service must move a camera that can turn. | S1-R94 | Move, stop and home commands give the correct ONVIF messages to a fake device |
| R-190 | The service must sign in to an ONVIF camera with a WS-UsernameToken password digest. | S1-R09, S1-R257, D-48 | Password `userpassword`, nonce `LKqI6G/AikKCQrN0zqZFlg==` (base64) and time `2010-09-16T07:50:45Z` give the digest `tuOSpGlFlIXsozq4HFNeeGeFLEI=`; the messages to a fake camera have a new 16-byte nonce each time, `Created` in the time of the camera, and no password text; a refusal gives `wrong_password` and no retry |

## P Recorder

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-200 | The recorder must copy the high-resolution stream to files with no new encode. | S1-R115, S1-I42, D4 | The video packets of the files equal the packets of the source, compared by hash |
| R-201 | Files must be 10 seconds long, cut at a key frame. | A8 | A stream with a key frame each 2 s gives files of 10 s, tolerance 2 s; each file plays alone |
| R-202 | Each file name must have the camera, the time and the device. | S1-I19 | The name matches the pattern of `architecture.md`; two devices with the same start time give two names |
| R-203 | Recording must continue when detection, the hub or alerts stop. | S1-R118, S1-R56, S1-R100 | With no other service, files appear and index rows wait in the spool |
| R-204 | The recorder must keep the last 10 seconds in memory for clips. | S1-C42 | In mode `only_events`, a clip of an event at 100 s starts at 90 s or at the key frame before |
| R-205 | The recording mode must decide which files stay. | S1-I09, S1-R59 | `continuous` keeps all; `only_motion` keeps files with a motion level above 0 and one file on each side; `only_events` keeps event clips; `off` keeps none |
| R-206 | With recording `off`, an event must have one snapshot and no clip. | S1-R240, A11 | The event has `snapshot.jpg`; the clip request returns `recording_off` |
| R-207 | The recorder must save the low-resolution stream also when full quality is kept for only the newest days. | S1-R121, S1-R120, A9 | With 3 full days of 15, both streams have files; after day 3 only `low` files stay; with `all_days` no `low` file exists |
| R-208 | The recorder must delete video older than the rolling window. | S1-R119, S1-C72, S1-R39 | With 15 days, at day 16 the files of day 1 are gone and those of day 2 stay |
| R-209 | Event clips and snapshots must go after 30 days, except those of saved events. | S1-C73, S1-X09, A45, D11 | At day 31 the clip is gone and the event entry stays; a saved event keeps its clip |
| R-210 | The recorder must keep 10% of each recording disk free, with a user limit not below 5%. | S1-C39, S1-C40, S1-R38 | At 9.9% free the sweep starts and stops at 10%; a setting of 4 gives `out_of_range` |
| R-211 | The sweep must delete the oldest continuous recordings first, then the oldest event clips, and never a saved event. | S1-R161, S1-X15, D5, D10 | The plan for a mixed list has this order; with only saved events left the plan is empty |
| R-212 | A full disk must never stop recording, the database or alerts. | S1-R57, S1-R303 | With a write error `no space`, the recorder deletes by plan and writes the next file; the database stays on its own reserved space |
| R-213 | The recorder must keep space for 1 day of video of each camera that saved events cannot use. | A43 | At 4 Mbps the reserve is 43.2 GB for each camera; a save that breaks the reserve is refused with `saved_space_full`; the event stays unsaved |
| R-214 | The platform must warn before saved events reach their limit. | A43, S1-R162 | At 80% of the limit (start value) one `saved_space_low` warning; at the limit one `saved_space_full` |
| R-215 | When saved events fill a disk, new recordings must go to another disk or device if there is one. | S1-R162 | With a second volume the next file is on it; with none recording goes on in the reserve |
| R-216 | The recorder must not write to a volume that is not connected. | S1-X16 | With no marker file or a wrong volume ID, no file is written and one `volume_missing` urgent warning is sent |
| R-217 | On write errors or a read-only disk, the recorder must change to another disk, the NAS or another device and send an urgent alert. | S1-R166 | Error `read-only` moves the next file to the next volume in 10 s; the warning names both |
| R-218 | The recorder must warn when the disk fills faster than usual, while space is free. | S1-R164 | A fill rate above 1.5 times the 7-day mean (start value) that ends in less than 24 h gives one `disk_fills_fast` |
| R-219 | The recorder must warn when the window does not fit and old video goes early. | S1-R123 | A sweep of a file younger than the window gives one `window_not_reached` warning each day with the days that fit |
| R-220 | Each file must go to the local disk first and then to the NAS. | S1-R147, S1-R29, S1-R149 | The NAS copy starts after the local file closed; the index lists both places |
| R-221 | When the NAS stops, files must stay local and be copied later. | S1-R148 | 10 files with the NAS away, then back: 10 copies in time order, none lost |
| R-222 | With double recording, two devices must record the camera at the same time. | S1-R145, S1-D05, A10 | Two recorders with one camera give two file sets; playback shows one line with no gap when one stops |
| R-223 | The recorder must make a SHA-256 value of each file when it writes it. | S1-R277 | The index value equals the SHA-256 of the file |
| R-224 | The recorder must make a clip from 10 seconds before the event to 10 seconds after its end. | S1-R14, S1-C44, D-30 | An event from 100 to 120 s gives a clip that contains 90 to 130 s, cut at key frames, with source packets |
| R-225 | Event clips must be on 2 devices when 2 or more devices exist. | S1-C34 | With two devices, the index has two places for each clip in 60 s; with one device, one place |
| R-226 | The output check must fail when the current file does not grow. | S1-R156, A33 | Two checks in a row, 5 s apart, with the same size give `file_not_growing`; one does not |
| R-227 | Audio must not be in recordings unless the user turned it on. | S1-R287 | By default files have no audio track; with the setting on they have one |
| R-228 | A user who deletes a day must also delete its unsaved events. | D5, A44 | Delete of a day removes its files and the events that started on it; a saved event of that day keeps its entry and its clip |
| R-229 | The recorder must delete temporary files that a stop left behind. | S1-R110 | After a kill during a write, the next start indexes the readable part or removes the file; no file has zero size |

## M Motion service

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-240 | The service must decode the low-resolution stream and use the newest frame. | S1-R187, S1-R208, S1-R209, G-L10, G-L11, G-P14 | With a slow consumer, the next frame is the newest; the drop count rises; a stream whose time moves more than 5 s from the clock is opened again; the line of a stream that ends, and the shift line, have the numbers of sent and of refused frames |
| R-241 | The service must hide privacy masks before any analysis. | S1-R188, S1-X28, D4 | Motion only inside a mask gives level 0; the frames on the frame bus are black inside the mask |
| R-242 | The service must measure the motion level from 0 to 100 one time each second. | S1-C61, A21, D-13 | A change of 10% of the unmasked pixels gives 10, tolerance 1; one message for each second |
| R-243 | Small changes and light changes over the full image must give level 0. | S1-R189, D-13 | A change of 0.1% gives 0; a brightness step on all pixels gives 0 |
| R-244 | Motion levels must reach the hub also after the hub was away. | S1-R233, D-6 | The levels of 60 s with the hub away are in the store one time after it returns |
| R-245 | Motion measurement must work with no detection service. | S1-R235, S1-R101 | With no detection service the levels continue |
| R-246 | The service must send only the regions with motion and the regions around tracked people. | S1-R190, S1-R215, S1-R32, S1-C52, A14, D-9 | A moving block gives one region that contains it with 10% margin; a still person with an active track gives a region. The region of a track is there 1.9 s after the last message with the track, and not after 2.1 s |
| R-247 | The service must send a full frame each 5 seconds. | S1-C52 | With no motion, one full frame each 5 s |
| R-248 | The automatic rate must be the full rate near a door, fence or window and the lower of 5 and the user's rate elsewhere. | S1-C53, S1-R191, A15 | User rate 15: 15 with a track within 1 box height of such a zone (start value), else 5; user rate 3: 3 in both; automatic rate off: 15 in both |
| R-249 | A rate change must start with no restart. | S1-R24, S1-R213 | A new settings revision changes the frame count of the next second; the decoder stays open |
| R-250 | The rate must not be above the rate of the camera stream. | S1-X26 | User rate 30 with a stream of 15 gives 15 |
| R-251 | The service must compare the camera with a day or a night reference image one time each minute. | S1-R158, S1-R159, A34 | The reference with the nearest mean brightness is used; one check each 60 s of the set clock |
| R-252 | The service must report a dark or covered, an unfocused and a moved camera. | S1-R35, S1-R158, S11-F06, S11-F15, S11-F16, D-14 | A black image gives `dark`; a blurred copy gives `focus`; a copy moved by 20% gives `moved`; each after 3 checks; a normal image gives `none` |
| R-253 | A passing large object must not be reported. | S11-R01, D-14 | 2 failed checks and then a good one give no report |
| R-254 | The limits must come from at least 20 normal images of that camera. | A34, D-14 | With 19 images the check reports `not_ready`; an image that is reported as a problem is not added |

## D Detection service

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-260 | The service must find people and other objects in each region and give boxes of the full frame. | S1-R11, S1-R193, S1-R60 | The fixture model on a region at (0.5, 0.5) gives the box in full-frame values, tolerance 0.01 |
| R-261 | Each detection message must have the time of its frame. | S1-I43 | `frame_time` equals the header value |
| R-262 | The service must put frames of many cameras in one group and wait 10 milliseconds at most. | S1-C54, S1-R192, D-15 | With the set clock: 3 frames in 4 ms and a maximum of 8 give one group of 3 at 10 ms; 8 frames give a group at once |
| R-263 | The maximum group size must adapt to the run time. | S2-F01, S2-C15, D-15 | Run times below 100 ms raise the maximum by 1; one above it lowers it by 10%, rounded down, not below 1 |
| R-264 | The service must drop a frame when a newer one of the same camera waits. | S1-R209 | Two waiting frames of one camera give one result, for the newer frame |
| R-265 | The service must share groups between the accelerators of the device by free capacity. | S1-I12, S1-R31 | Two fake accelerators with speeds 100 and 50 get groups in the ratio 2 to 1, tolerance 5% over 300 groups |
| R-266 | For a short peak, the service must send motion regions as compressed images to another device and use the boxes that return. | S1-I13, S1-R135, S1-X11, A13 | Above 100% load, regions go to a fake peer as JPEG; a full frame is never sent; no answer in 200 ms (start value) drops the region |
| R-267 | The service must measure how many detections it can do each second and report its load. | S1-R133, S1-R125 | A fake model of 10 ms for each group of 1 reports 100, tolerance 5% |
| R-268 | The service must load a new model while the old one runs, then change over. | S1-R244 | No frame stays without a result during the change; results name the new model after it |
| R-269 | When a new model fails, the old one must stay. | S1-R245 | A model that fails to load or fails the test image leaves the old model active and sends `model_failed` |
| R-270 | The output check must run a stored test image each 10 seconds. | S1-C37 | The correct label and a box with IoU 0.9 or more give ok; a wrong result fails at that check |
| R-271 | Each camera must use its own model when the user selected one. | S1-R16, S1-R243 | Two cameras with two models give messages with two model IDs |
| R-272 | The service must run the pose model on each person in a window area. | S1-R83, S1-R198, A27 | A person with zone `window` gets `heads[]`; a person outside gets none |
| R-273 | The service must use one CPU core group so that live view and recording keep their rate. | S1-C07, S1-R207, G-L16 | One run on the CPU adapter uses at most the core count minus 1 threads, and the detection service runs one CPU model at a time |

## E Event engine

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-280 | The engine must save the event with its reason before it sends any message. | S1-R167, S1-R199, S1-R34 | With a store that fails, no event message is sent and the save is tried again; with a good store the row exists when the message arrives |
| R-281 | The engine must give each person a track and publish the active tracks. | S1-R11, S1-R195, S8-X03, A14 | Fixture detections give tracks with stable IDs on `camera/{camera}/tracks`. Each detections message gives one tracks message, also with an empty list; a track that the frame does not show is not in it |
| R-282 | The engine must apply all rules to live detections in real time. | S1-R50, S1-R197, G-E11 | E16: the live events of the fixture detections have the same IDs, kinds and times as a direct run of `RuleEngine` on the same detections. E02: they are the same as those of `replay` on the tracks that the engine saved. R-051 proves the tool |
| R-283 | The engine must save the tracks for the rule test. | S1-R263, D-34 | Saved chunks give the same positions, tolerance 0.0001 |
| R-284 | The engine must continue open events after a restart. | S1-R103, S1-R110 | A restart during an open event and the same person within 30 s give one event |
| R-285 | A rule or zone change must start with no restart. | S1-R265 | A new settings revision applies to the next frame; open events stay |
| R-286 | The output check must turn a test track into a test event. | S1-R157, A33 | The check runs each 5 s; two failures in a row report `no_test_event`; test events are not in the store |
| R-287 | The engine must send commands so that a camera that can turn follows a person. | S1-R94, A20 | A track 0.2 or more from the centre gives a move command; after the track ends the camera goes home in 10 s (start value); rules pause while it moves |
| R-288 | The engine must find repeating approach events each day and store suggestions. | S1-C67, S1-R49, S1-R79 | 5 similar events give one suggestion; no level changes before permission |
| R-289 | A late or repeated detection message must not change the result. | S1-X48, ST-36 | A message with an older `frame_time` than the last one is counted and ignored |
| R-290 | The engine must save the snapshot of each event. | S1-R14, S1-R240, D-40 | Each event has one JPEG of the trigger frame, raw, with no mask (D12); with no recorder answer in 500 ms the image is the low-resolution still |

## N Enrichment service

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-300 | The service must select the best frame of each track by sharpness times area. | S1-R33, S1-D07, A22 | Three frames give the one with the highest product; a later frame of 1.4 times gives no new run, of 1.6 times one new run and no third |
| R-301 | The service must compare the face on the best frame with the known people. | S1-R200, S1-R88, S3-D03 | A vector at or above the limit gives the name; below it no name and no saved face |
| R-302 | Face recognition must be off by default and must not run with no measured limit. | S1-R287, S1-X04, D7 | A new system makes no face vector; a model with no `match_limit` cannot be turned on: `limit_not_measured` |
| R-303 | The service must read the license plate on the best frame of a vehicle. | S1-R92, S1-R33 | A fixture plate model gives the text; with no plate model the feature shows `model_missing` |
| R-304 | The service must make an appearance vector for each person track when the feature is on. | S1-R85, A29 | One vector of length 1 for each track; none when the feature is off |
| R-305 | Sound detection must be a separate setting, off by default, and must not save sound. | S1-R93, S1-R287, A40 | With audio recording off and sound detection on, a fixture sound gives a `sound` message and no audio file |
| R-306 | The sound input must be a log mel spectrogram as the model manifest states. | S5-R01 | The fixture signal gives the reference matrix, tolerance 1e-3 |
| R-307 | The service must make an image vector for each event so that text can find it. | S1-R91, S7-F12 | One vector for each event with the feature on; the text vector of "a photo of a dog" ranks the fixture dog image first |
| R-308 | The service must write a summary of an event through the endpoint of the user. | S1-R95, S1-X42, D-31 | With a fake endpoint the summary is saved; with the camera option off no request is sent |
| R-309 | A stopped enrichment service must not stop alerts. | S1-R104 | With no service, alerts leave after 1 s with no details |
| R-310 | Objects such as vehicles, animals and packages must be saved with the event when the model has the labels. | S1-R88, D-32 | A detection `car` or `dog` near the person is in `objects[]`; `package` occurs only with a model that lists it |

## H Web and API

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-320 | Each user must sign in, and each route must check the role. | S1-R284, A39, ST-32 | The route table test: no session gives 401; a wrong role gives 403; owner, viewer and guest get the results of the table in `architecture.md` |
| R-321 | A viewer must not change settings, export or delete. | S1-R284, A39 | Each write route of settings, `/evidence` and event deletion gives 403 for a viewer |
| R-322 | Sign-in must resist repeated guesses. | S1-R284, ST-42 | After 5 wrong passwords for one name in 15 minutes, the next try gives 429 with `Retry-After`; the message is the same for an unknown name |
| R-323 | The API must match its OpenAPI file. | S1-R22, A7 | The generated document of each route group equals `docs/api/<group>.json`; `/api/v1/openapi.json` has all groups |
| R-324 | The API must add, change, list and delete cameras. | S1-R05, S1-R61, S1-R59 | A new camera is in the list with no password field; a delete keeps its recordings until their window ends |
| R-325 | The API must have no fixed limit for the number of cameras. | S1-C06, S1-R05 | 200 cameras can be added and listed in pages |
| R-326 | The API must save zones, fence lines, doors, windows and masks. | S1-R12, S1-R61, G-F11 | A saved set reads back equal; a new settings revision is published. An approach zone whose `door_id` names a yard of the set, or no zone of the set, gives `invalid_zone`; nothing is saved and no revision is published |
| R-327 | Before a camera is added, the API must give the load and a warning if the hardware cannot keep up. | S1-R127 | With capacity 100, load 90 and a rate of 15, the answer has load 105 and `too_high` true |
| R-328 | The API must list, show, save and mark events. | S1-R18, S1-R66, S1-X15, G-H15 | Save sets `saved_at`; a second save does not change it. `mark` is `correct` or `false_alert`, and the last one wins. An event with no action has `null` in `saved_at`, `mark` and `images_deleted_at` |
| R-329 | A user must be able to delete all images of an event with its training copies. | S1-R288, G-H15, G-H16 | After the call no image, clip, vector or label image of the event exists; the event entry stays, with the time in `images_deleted_at`. When a file cannot be deleted, `images_deleted_at` stays `null` |
| R-330 | An event entry must give the path, the zone, the rule and the score. | S1-R268, G-G17, G-L20 | The event answer has `path[]` and `triggers[]`; each trigger has `kind`, `at`, `zone`, `score` and `reason`. `limit` absent or empty gives 50 rows. `limit` that is not a whole number gives 400 `invalid_type`; below 1 or above 200 it gives 422 `out_of_range`; both name `limit` in `fields[]`. `cursor` in another form than `next_cursor` gives 422 `invalid_cursor` and names `cursor`. A parameter two times gives 400 `invalid_type` with empty `fields[]` |
| R-331 | The API must change the mode and keep the schedule. | S1-R15, S1-R64, A30 | A manual change is published in retained form with `until`; `mode/set` on MQTT gives the same result |
| R-332 | The owner must give a guest access with a start time, an end time and a camera list. | S1-R47, S1-R274, S1-R275, D-28 | Before the start and after the end each call gives 401; the owner's stop acts at the next call; indoor cameras are not in the default list |
| R-333 | A guest must have only the rights of the S1 table. | S1-I57, S1-I58, S1-I59 | A camera out of the list gives 404; export and delete give 403; mode change, alerts and old recordings give 403 until the owner permits each one |
| R-334 | The activity log must cover sign-in, live view, playback, export, deletion, guest access and settings changes. | S1-R45, S1-R283, S1-R276, S1-I65 | Each of the seven actions adds one row with person, time, device and action; guest rows have the guest name |
| R-335 | Users must read the activity log and have no way to change it. | S1-X37 | GET gives rows; PUT, PATCH and DELETE give 405 |
| R-336 | The recording page data must have the necessary space and the days that fit, before the save. | S1-R122, S1-R163, S1-C17, S1-C18 | 1 camera at 4 Mbps for 15 days gives 0.65 TB; 3 days full and 15 days low at 0.5 Mbps gives 0.21 TB; tolerance 0.01 TB; a disk of 0.3 TB for the first case gives 6 days |
| R-337 | The detection rate data must have the expected load, a warning, the set rate and the reached rate. | S1-R212, S1-R214, S1-R330, S1-R211, S1-F01 | 16 cameras at 15 give 240 detections per second; above capacity `too_high` is true; both rates are in the answer |
| R-338 | The API must send motion, tracks, events and camera states to the pages. | S1-R25, S1-I43 | A signed-in WebSocket gets each message for its cameras in less than 100 ms of the set clock; a guest gets only the selected cameras |
| R-339 | The API must pass live video to a signed-in user only. | S1-R09, S1-R284, D-22 | The WebRTC exchange and the MP4 stream each give 401 with no session and an answer with one; the MP4 stream ends at the source when the client leaves; the go2rtc port is not published |
| R-340 | The hub must make a backup each day on a different disk, the NAS or another device. | S1-R44, S1-C69 | One file each day; a target on the database disk gives `backup_target_same_disk` |
| R-341 | The backup must have settings, users, zones, labels and models and no recordings, encrypted with a password that is not stored. | S1-I64, S1-R281, S1-R54, A12 | The file opens with the password only; its list has the five parts and no video; the password is in no table or file |
| R-342 | A test must check that a backup can be restored, and a restore must bring all parts back. | S1-R282, S1-R54 | The test of a good file gives `ok`; one changed byte gives `backup_damaged`; a restore on an empty system gives equal settings, zones, labels and models |
| R-343 | An evidence package must have the original video, a copy with time and camera name, a text file and a signature. | S1-R48, S1-I79, S1-I60, S1-I61, S1-I62, S1-I63, D12 | The ZIP has the files of `architecture.md`; `info.txt` has camera, start, end, clock status and person; the original equals the recording by hash |
| R-344 | A changed byte in an evidence package must be found. | S1-R278, S1-R304 | One changed byte in any file gives `changed` with the file name; an unchanged package gives `not_changed` |
| R-345 | The setup calls must find cameras, test streams, suggest zones, check the disk, recommend a model and send a test alert. | S1-R40, S1-R256, S1-R257, S1-R258, S1-R259, S1-R260 | Each step answers with its result; the suggestion has door, yard and window zones as drafts that are not active until the user accepts them |
| R-346 | Before the first owner exists, only the setup code of the installer must open the setup calls. | S1-R284, S1-X41 | A wrong code gives 403; after the first owner exists each code gives 403 |
| R-347 | The rule test call must start a test for a camera and a period and give the three lists with clips. | S1-R41, S1-R262, S1-R264, S1-R265 | A changed zone gives `stay`, `go_away`, `new`, each with event times and clip links; accept makes the zone active, reject changes nothing |
| R-348 | The routine calls must show a suggestion with its clips and ask for permission. | S1-X35, A31 | A suggestion has 5 or more clip links and the options home, away and night; with no answer nothing changes |
| R-349 | The API must search events by text. | S1-R91 | "dog" gives the events in order of similarity with their scores; with the feature off 409 `feature_off` |
| R-350 | The API must keep known people with their face images. | S1-R88, S1-R289 | Before the first person is added, the user must confirm the text on local laws; a delete removes the images and vectors |
| R-351 | The health page data must have the state of all services, cameras, clocks and disks. | S1-R295, S1-R72 | One answer has each service with its device, check, version and age |
| R-352 | The API must give the community list. | S1-R90, D-39 | The list has adapters and models with licence and a link; an entry with no licence is refused by the check |
| R-353 | A user must choose the device of a camera. | S1-R126, S1-R136 | A fixed camera is never moved by the balancer; it moves back when its device returns |
| R-354 | The API must refuse uploads of `.pt` files and accept ONNX. | S1-X40 | A file with a pickle or ZIP header gives 415 `model_type_refused`; a valid ONNX file gives 201 |
| R-355 | Two-way talk must need a secure address and must not be recorded. | S1-X33, S1-R272 | On an HTTP address the answer is `secure_address_needed`; no file has the voice |
| R-356 | A stopped web and API service must not stop recording or alerts. | S1-R105 | With no API service, files grow, events are saved and alerts leave |
| R-357 | The pages must state the limits that the platform cannot remove. | S1-X20, S1-R153, S1-X52, S1-X34 | The answer of `/health` has the texts for a battery backup of the devices and the switch, a NAS with more than one disk, and the disk and network limits |
| R-358 | The owner must make a join code for one device, and the join route must be open only while a code is valid. | D-49, S1-R23 | The answer has the code and the full `yw-agent join` command; the role is `device`, `hub` or `witness`; the database has only a hash of the secret; with no valid code, port 8444 refuses connections; at 10 minutes or after one use the code gives 403 `join_code_refused`; a viewer gets 403 for a new code |
| R-359 | The worker routes must answer only on the worker listener. | D16, D-55 | `/api/v1/worker/next` gives 404 on the public and the internal listener, and 401 with no token and 200 or 204 with a good token on the worker listener; a plain HTTP call to the worker listener gets no answer of a route; `GET /worker/v1/ca` gives the hub CA certificate |
| R-360 | The hub must replace the old push subscription of a browser. | D-58, S1-X31 | A POST to `/api/v1/alerts/subscriptions` with `replaces` gives 204 and leaves one row, with the new address; an unknown `replaces` still saves the new row; a `replaces` that is an address of another user saves the new row and does not delete the other one; the answer does not say that this address exists |

## O Coordinator

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-370 | A new camera must go to the device with the most free capacity. | S1-R134, S1-R126, S1-R23 | Free capacities of 100, 40 and 10 with 1, 0 and 0 cameras give the first device |
| R-371 | A device above 80% load must give a camera to a device with free capacity in 60 seconds. | S1-C26, S1-C11, S1-R301 | Load 81% for 5 s with a free device gives one move in 60 s; 80% gives none |
| R-372 | Only a camera with no active event must move. | S1-X10, A35 | With active events on all cameras no move occurs; overflow gets the peak |
| R-373 | A moved camera must stay for 5 minutes. | S1-C27 | A second move of one camera occurs after 300 s, not at 299 s |
| R-374 | When a detection device stops, its cameras must go to other devices with free capacity. | S1-R128, S1-R102 | The cameras of a device with no report for 5 s have a new device in the next plan |
| R-375 | With all devices full, the detection rate must fall to 5 frames per second at the lowest, and cameras with door, fence or window zones must keep the highest rate. | S1-C21, S1-R129, S1-R55 | Capacity 100 for 10 cameras at 15 with 3 zone cameras: the 3 keep 15, the others get 7; a camera set to 3 stays at 3; one `overload` warning |
| R-376 | With too little capacity, recording must come first, then detection for cameras with door, fence or window zones. | S1-R150 | With capacity for 2 of 4 cameras, all 4 record and the 2 zone cameras have detection |
| R-377 | With no coordinator, cameras must stay on their devices. | S1-R106, S1-R137 | The retained `assign` messages stay valid; services keep working for 10 minutes of the set clock |
| R-378 | The motion and detection services of one camera must be on one device. | S1-X06, A13 | Each plan has one `detect_device` for both services |
| R-379 | The load data must show if the cluster can survive the loss of each device. | S1-R151 | Two devices of 100 with loads 60 and 30 give `survives` true for each; loads 60 and 50 give false |
| R-380 | The coordinator must find a service that gives no output in less than 15 seconds and warn the user. | S1-C12, S1-R155 | A frozen fake service of each kind leads to a restart request before 15 s of the set clock |
| R-381 | The clocks of all devices must agree to 100 milliseconds and those of cameras to 1 second, or the user gets a warning. | S1-C13, S1-R174 | Offsets of 100 ms and 1.0 s give none; 101 ms and 1.1 s give `clock_wrong` with the name |
| R-382 | One hub device must be the time server for devices and cameras with no internet. | S1-R173 | The chrony settings have the hub as local source; ONVIF cameras get the hub address |
| R-383 | A device must be marked as failed after 5 seconds with no signal, or after the time that the user set. | S1-C30, S1-C31, S1-C35, A37 | The lease has 5 s and is renewed each 1 s; with 10 s set, the mark comes at 10 s |
| R-384 | An automatic switch must need a majority of votes; with 2 devices only the user starts it. | S1-X12, S1-C29, S1-I14, S1-I15, S1-I16, S1-I17 | 1 device: restart only; 2: `manual`; 2 and a witness: `automatic`; 3: `automatic`; a part with no majority keeps no lease |
| R-385 | The first available backup device in the user's list must take over. | S1-R139, S1-R30, S1-R144 | With the order B, C and B away, C gets the lease |
| R-386 | After a switch the user must get an alert that names the failed device. | S1-R142 | One `device_failed` urgent warning with the device name |
| R-387 | A device that returns must be a standby until the user decides, unless the setting is "go back". | S1-R143, S1-I29 | With `stay` the lease stays; with `go_back` it moves after 60 s of good checks (start value) |
| R-388 | The user must be able to test a switch and to start one. | S1-R154, S1-I15 | The call moves each one-copy service to the next backup and reports the time for each |
| R-389 | A switch must take less than 10 seconds for a hot standby and less than 30 seconds for the others at the default time. | S1-C10, S1-C32, S1-C33, A36 | T3 cluster test: 10 switches of each type below the limit; the page warns when the time setting is above 5 s |
| R-390 | The outside watch must be off by default and send one short signal each minute with no video and no camera names. | S1-C41, S1-R172, S1-X18, S1-R36, S1-R326 | Off: no request. On: one request each 60 s whose body has only an ID and a time |
| R-391 | Updates must run one device at a time, with a copy of the database first, and go back after a failed check. | S1-R37, S1-R175, S1-R176, S1-R177, S1-R178, S1-R180 | A fake cluster of 3 gives the order copy, backup device, checks, switch, next; a failed check stops, puts the old version back and warns |

## L Alert service

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-410 | The service must keep each event in its list until the alert is delivered. | S1-R168, S1-R107 | A restart before the delivery sends the alert after the start with `late` true when it is above 10 s old (start value) |
| R-411 | 95% of alerts must leave the hub less than 2 seconds after the rule becomes true. | S1-C02, S1-C49 | T3: 200 fixture events, 190 or more below 2.0 s from rule time to the send call |
| R-412 | An urgent alert must go out on two paths at the same time. | S1-R169, S1-R73 | One urgent event gives a send on push and on email in one step; one path that hangs does not delay the other |
| R-413 | Other alerts must use the second path only when the first one fails. | S1-R170, S1-R205 | The push path fails when a user who had a subscription at the start of the send gets no 2xx answer on any of them in 10 s (start value), or when there is no subscription. One user with a 410 and a 201: no email. One user with only a 410: one email. One user with two subscriptions that both give 500: one email. Two users, one with only errors: one email. No subscription: one email. All users with a 201: no email |
| R-414 | With no internet, a local path must still work. | S1-R171, S1-R52 | With push and email failing, the local MQTT alert and the siren call are sent |
| R-415 | The alert must have the snapshot and the reason, and the clip must follow. | S1-R14, S1-R203, S1-R63 | The first email has the image and the sentence; the first push message has the sentence and the link of the image; a second message with the same alert tag has the clip link |
| R-416 | An alert must not wait more than 1 second for face, plate or second check, and must be updated when they finish later. | S1-C45, S1-R202 | Details after 0.9 s are in the first message; after 1.1 s in an update; an urgent alert does not wait for the second check |
| R-417 | A level that rises must update the same alert. | S1-R205 | `notify` then `urgent` gives one alert tag with two revisions and the second path at the second one |
| R-418 | A second alert with the same event ID must be rejected. | S1-X48 | Two services with the same event give one delivery for each path and revision |
| R-419 | The level must follow the event, the mode, the known face and the routine. | S1-R201, S1-R279, S1-R240 | `record_only` and a matched routine give no message; the event stays in the list with its level |
| R-420 | Lights, a siren or speech must start only when the user permitted them for the level. | S1-R87, S1-R204 | Default: none. With siren at `urgent`: one call for an urgent event and none for `notify`; the siren stops after 30 s (start value) |
| R-421 | The second check must use the endpoint of the user, only for cameras where the user turned it on. | S1-R86, S1-X42, S1-R290, D-31 | Off: no request. On: an answer `not a person` lowers `notify` to `record_only`; it never changes `urgent`; no answer in 20 s changes nothing |
| R-422 | A test alert must reach each path one time each day. | S1-C38 | With the set clock: one test for each path each 24 h; a failure gives `path_failed` on the other path |
| R-423 | Camera, clock, disk, adapter and service warnings must reach the user. | S1-R302, S1-R35, S1-R160 | Each warning code has its text; `moved` asks the user to check the zones; the same warning is sent again after 24 h, not before |
| R-424 | Home Assistant must find cameras, modes and events with no settings by hand. | S1-R96, S1-R22, D-33 | Retained discovery messages for a motion sensor, an event sensor and a mode select for each installation |
| R-425 | Without a secure address, email must be the first path. | D6, S1-X31, D-25 | With no HTTPS address, one email for `notify`; the page says why push is off |
| R-426 | A guest must get alerts only when the owner permits it and only for the selected cameras. | S1-I58 | With the option on and camera A selected, an event of A arrives and one of B does not |
| R-427 | A push message must be encrypted by RFC 8291. | S1-X31, D-52 | RFC 8291 section 5: text `When I grow up, I want to be a watermelon`, authentication secret `BTBZMqHH6r4Tts7J_aSIgg`, receiver public key `BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4`, sender private key `yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw`, salt `DGv6ra1nlYgDCS1FRnbzlw`, record size 4,096 give the body `DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN` (base64url); a text of 3,993 bytes is accepted, one of 3,994 gives `push_too_long`; two messages have different salts and sender keys |
| R-428 | A push request must have a signed VAPID token of RFC 8292. | D-52, D6 | The ES256 signature is valid for the public key of the platform; `aud` is the origin of the push address, `sub` is the secure address of the user, `exp` is 12 hours after the clock (start value); a restart and a second alert service use the same key pair; the stored private key is encrypted; `GET /api/v1/alerts/subscriptions` gives the public key, or `null` before the alert service made it |
| R-429 | The alert service must delete a push subscription that the push service no longer knows. | D-58, S1-X31 | 404 and 410 delete the row, and the next alert sends nothing to it; 400, 403, 429, 500 and no answer in 10 s keep it |

## B Playback service

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-450 | The timeline must give events, motion bars and video gaps for a camera and a period. | S1-I47, S1-R27, S1-R69 | The fixture day gives event marks, bars and one gap `no_video` between two files 60 s apart |
| R-451 | The bars must join motion levels to fit the zoom, from 24 hours to 1 minute. | S1-R234, S1-C60 | 24 h with 600 bars gives bars of 144 s with the highest level of each; 1 minute gives 60 bars |
| R-452 | The timeline must filter for all motion, only people or only intrusion events. | S1-R232 | Each filter gives the expected bars of the fixture day |
| R-453 | Video must start less than 1 second after the user selects a time. | S1-C08 | T3: 50 starts, each below 1.0 s to the first frame on the reference hub |
| R-454 | Playback must start at the exact time that the user selected. | S1-R26 | A request for 12.3 s in a file starts at the key frame before, with an offset field that leads to 12.3 s, tolerance one frame |
| R-455 | Several cameras must play on one timeline. | S1-R26, S1-R228 | Two cameras for one period give parts with the same time base; a camera with a gap gives `no_video` for it |
| R-456 | A user must save a part as a clip or download it. | S1-R229 | 100 to 110 s gives a file that contains this part; a viewer gets 403 for the download |
| R-457 | The service must give small preview images. | S1-R231 | One JPEG of 160 pixels width for each 10 s; the same request two times reads the kept file |
| R-458 | For a browser with no H.265, the service must convert the video during playback. | S1-R237 | `accept=h264` for an H.265 file gives H.264; for an H.264 file the packets are copied |
| R-459 | The burn-in copy must show the time and the camera name. | S1-I61 | The copy has the text of the first frame time in local time with the zone offset, checked on the fixture |
| R-460 | Playback must work when the file is on the NAS or on a second device. | S1-R146, S1-R130, S1-R152 | With the first place away, the second place is used; with no place the period is `not_available` with the device name |
| R-461 | A stopped playback service must not stop live view. | S1-R108 | Live routes answer with no playback service; playback routes give 503 |

## Q Model service

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-480 | The service must show the models that the adapters can run, with size, licence and training support, and recommend one. | S1-R184, S1-R241, S1-R01 | For an adapter with only `yolo26`, RF-DETR is not in the list; one entry has `recommended`; the user can select another |
| R-481 | The service must get a catalog model, check its SHA-256 value and keep it. | D7, ST-47 | A wrong value deletes the file and gives `checksum_wrong`; `user_file` entries give `model_missing` with a help text |
| R-482 | The service must check an uploaded ONNX file before use. | S1-X40, S1-I55 | A file that does not run with its manifest on the test image is refused with the reason; a good file is listed with licence "the user must check" |
| R-483 | The service must compare models on saved video with speed, missed people and false detections. | S1-R17, S1-R242, S1-R266, S1-R65 | A fixture clip with known boxes gives the exact counts; the run starts only below 50% load (start value) and pauses above it |
| R-484 | A change of the model must follow the user's selection for all cameras or one camera. | S1-R16, S1-R243 | A selection for one camera changes only its row |
| R-485 | The service must keep the current model and the last 3 versions. | S1-C74 | A fifth version removes the oldest; the current one is never removed |
| R-486 | Images of marked alerts must go to the training set. | S1-R18, S1-R206 | A mark adds the image with its boxes; `false_alert` adds it with no person box |
| R-487 | Labels must be kept in the COCO format with boxes that the current model suggests. | S1-R80, S1-R254, S1-I67 | A suggestion has `suggested` true until the user accepts it; the export loads with the COCO shape |
| R-488 | A worker must pair with a code and get its own token that the user can cancel. | S1-R247, S1-R285 | The code has the form of R-148 and works one time in 10 minutes (start value); after the cancel the next call gives 401 |
| R-489 | Jobs must go to a worker that calls the hub, now or in the training hours. | S1-R19, S1-R248, S1-R249 | With hours 01:00 to 05:00, a job asked at 00:59 gives none and at 01:00 one |
| R-490 | A new model must be tested against the current one on images that training did not use. | S1-R20, S1-R252, S1-X50 | The test set has no image of a clip in the training set; the result has both models |
| R-491 | A model that does not win the test must not be offered for approval. | S1-X47 | A mAP equal to or below the current one gives `not_better` |
| R-492 | The user must approve a new model, and must be able to go back to the old one. | S1-R20, S1-R82, S1-R253 | With no approval the current model stays; a rollback makes the last version active again |
| R-493 | Training results must stay in their model family. | S1-X30 | A job with a base model of another family gives `family_differs` |
| R-494 | A stopped model service must not stop detection. | S1-R109 | Detection reads its model from the local folder with no model service |

## W Web pages

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-510 | The live page must show all cameras with live video. | S1-R09, S1-I41 | Each camera has one card with its name and state; a WebRTC failure leads to the MP4 stream |
| R-511 | The pages must cover the area of each privacy mask. | D4, D12 | An opaque shape covers the mask on live, playback, preview and snapshot images at each size and in full screen |
| R-512 | The live page must draw boxes at the time of their frame. | S1-I43 | A box with `frame_time` t is drawn on the video frame nearest to t; boxes older than 1 s are not drawn |
| R-513 | Motion focus must follow the S1 layout table. | S1-R218, S1-R219, S1-R220, S1-R221, S1-R327, S1-R68 | 0, 1, 2 and 10 cameras with motion give the grid, the full page, large cards with a small row, and events first then the newest motion |
| R-514 | A camera must stay large for 10 seconds after its motion, and large cards must keep their places. | S1-C55, S1-R222, S1-C57 | At 9.9 s large, at 10.1 s small; a third camera does not move the first two |
| R-515 | A choice of the user must stay for 60 seconds. | S1-C56 | A selected camera stays large until 60 s with motion on others |
| R-516 | Small cards must use the low-resolution stream and large cards the high one, with no empty image between them. | S1-R223 | The small video is visible until the first frame of the large one |
| R-517 | Each screen must keep its own motion focus settings. | S1-R224, S1-R25 | The settings are in the browser storage; two browsers differ |
| R-518 | The full screen must start only after a click of the user. | S1-X27 | No call for full screen occurs without a click; the help text names the kiosk mode |
| R-519 | The zone editor must draw and change zones, fence lines, doors, windows and masks. | S1-R12, S1-R61, A26, D-11, G-F2 | Each kind can be drawn with pointer and keyboard; the fence arrow and the window arrow turn; the saved values equal the drawn points, tolerance 0.005. The fence arrow is at the middle of the line and perpendicular to it in pixels. The first arrow of a new line points to the yard zone; with no yard, `inward` is `right`. A turn changes `left` to `right` and back. A saved fence always has `inward`. After a change of the kind from fence to yard the page sends no `inward` |
| R-520 | The playback page must have the S1 controls. | S1-R225, S1-C58, S1-C59, S1-R226, S1-R227, S1-R230 | Date with event days marked; play, pause, one frame, 10 s back and forward; 0.5 to 16 times; next and previous motion or event; motion only; back to live |
| R-521 | The timeline must have three rows, marks with different shapes and colours, zoom and preview. | S1-I47, S1-I48, S1-R236, S1-C60, S1-R231 | A circle for a person, a diamond for fence crossing, a square for approach, a triangle for peeking; the pointer shows a preview |
| R-522 | The event page must show the reason, the path, the zone, the rule and the score, with buttons for "Correct", "False alert", save and rule test. | S1-R66, S1-R268, S1-R21 | Each button calls its route; the refused save shows the text of `saved_space_full` |
| R-523 | The rule test page must show the three lists with clips and the accept and reject buttons. | S1-R261, S1-R264, S1-R265, S1-R75 | The page shows the counts and one row for each alert; accept calls the route one time |
| R-524 | The setup wizard must lead a new user from no camera to a test alert. | S1-R40, S1-R255, S1-C14 | The six steps in order; back keeps the entries; a failed step shows what to do |
| R-525 | The pages must work as an app on a phone with alerts, live view, playback, modes and talk. | S1-R43, S1-R269, S1-R76 | The manifest and service worker pass the install check; a push message opens its event; pages fit a width of 360 pixels. T2 in Chromium with a fake API: the live, playback, modes and alerts pages load at 360 pixels with no scroll to the side, the service worker is active, and the install check of the browser gives no error |
| R-526 | The alert settings page must say that phone alerts need a secure address and that an iPhone needs the Home Screen step, and must send the present push subscription of the browser to the hub. | S1-X31, D6, G-C3, D-58 | On an HTTP address the push button is off with this text; the wizard has the step for a VPN name or a domain. When the browser has a subscription, each load of the page sends it one time to `/api/v1/alerts/subscriptions`; after the push service replaced it, the next load sends the new one with the last address as `replaces`; with the same address the call has no `replaces`. The page keeps an address as the last one only after a 2xx answer, so a failed call is made again with the same `replaces` at the next load. With no subscription the page sends nothing |
| R-527 | The talk button must send the voice only while the user holds it. | S1-R270, S1-R271, S1-X33 | Press starts, release stops; the microphone is asked for only on a secure address |
| R-528 | The settings pages must show what a setting does before the save. | S1-R122, S1-R212, S1-X26, A11, A36 | Recording: space and days; rate: load and stream rate; mode `off`: the text of A11; switch time above 5 s: a warning |
| R-529 | The model pages must show choice, comparison, labels, jobs, approval and rollback. | S1-R65, S1-R80, S1-R82 | Each action calls its route; a box can be drawn, moved and deleted |
| R-530 | The cluster page must show devices, order, standby types, votes, switch and test switch. | S1-R70, S1-R144, S1-R151, S1-I26, S1-I27 | The order changes by pointer and keyboard; the page shows for each device if its loss is survived |
| R-531 | The admin pages must show users, guests, the activity log, backup, health, routines, people, search and the community list. | S1-R77, S1-R79, S1-R90, S1-R91, S1-R295 | Each page shows its list, its empty state and its error state |
| R-532 | The check page must check an evidence package in the browser with no sign-in and no upload. | S1-R278, S1-X34, D-27 | A good package gives "not changed"; a changed one names the file; no network request has file content; the text says what the check does not prove |
| R-533 | The pages must show the features with a legal side with a text on local laws. | S1-R289 | Audio recording, sound detection and face recognition show the text before the first use |
| R-534 | The app must have icons for the install. | S1-R43, G-B8 | The manifest names PNG icons of 192 and 512 pixels and an SVG; `index.html` names a PNG of 180 pixels; the size in each PNG header equals the stated size; the build gives `/sw.js` and the page registers it |

## T Training worker

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-560 | The worker must call the hub and open no port. | S1-R248, S1-R19 | No socket listens during a job; the report has the GPU name and memory |
| R-561 | The worker must download the images, train and save its progress, and continue after a stop. | S1-R250 | A stop at epoch 3 of 5 continues at epoch 3; images with an equal hash are not loaded again |
| R-562 | The worker must return the model as ONNX with its manifest. | S1-R251, S1-R97 | With the fake trainer: the ONNX file runs in ONNX Runtime and the manifest names its layout, `yolo26_dense` for YOLO26. T3, YOLO26 nano and RF-DETR nano with random values and a fixed seed: the largest output difference between the model and its ONNX file is 1e-3 |
| R-563 | The worker must split data by clip. | S1-X50 | No clip ID is in two sets; the same seed gives the same split |
| R-564 | The worker must train YOLO26 and RF-DETR from an existing model on an NVIDIA GPU, then on a Mac. | S1-R81, S1-R06, S1-X05 | T3: a short run on each device returns a model; a job with no base model is refused |
| R-565 | On a Mac the worker must use a fixed group size for RF-DETR. | S1-X25 | With no CUDA the training call has the number 4 (start value), not `auto` |
| R-566 | A stopped worker must not affect cameras or alerts. | S1-R53, S1-R03 | The job becomes `waiting` after 10 minutes with no progress; no other service changes |
| R-567 | The worker must run on the hub's data formats only. | S1-R254, ST-43 | A damaged COCO file gives `data_invalid` with the image name and no training |
| R-568 | The worker must connect only over TLS and only to the hub that its pairing code names. | D16, D-55 | With a TLS test server: the right CA pairs; a CA that does not fit the code gives `hub_not_trusted` and the server gets no secret; a certificate for another address is refused; an `http://` address gives `secure_address_needed`; after a restart the worker still trusts only the saved CA |

## U Device agent and deployment

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-580 | One Compose file must start all services on one computer. | S1-R112, S1-I06, S1-R07 | The file has the eleven services and the broker, for x86 and ARM; `docker compose config` passes; a T2 start gives good checks |
| R-581 | On a Mac, a native installer must start detection, enrichment and the worker. | S1-X23, A3 | The launchd files exist for the three programs; the Mac Compose file does not have them |
| R-582 | A stopped service must run again in less than 10 seconds with no help. | S1-C09, S1-R110 | With a fake runtime: a stop is found in 2 s and the start call follows; T3 measures below 10 s for each service |
| R-583 | A service that fails its output check must be restarted. | S1-R155, S1-C12, D-16 | One 503 leads to one restart; waits between restarts of one service are 0, 5, 10, 30 s |
| R-584 | The agent must read the health data of each disk each day and warn. | S1-R165 | A SMART sample with failing sectors gives `disk_failing` with the disk name |
| R-585 | The database must have a fixed reserved space that recordings cannot fill. | S1-X17 | When both are on one disk, the installer makes a reserve of 10 GB (start value); a full recording folder leaves database writes working |
| R-586 | The shared address must move to the active hub. | S1-R141, D-19 | The lease holder adds the address and sends the network notice; a holder that loses the lease removes it first |
| R-587 | A cluster must use etcd for votes and Patroni for PostgreSQL. | S1-X19, A4, S1-I20 | The cluster files start 3 etcd members and Patroni on the hub devices; the switch to PostgreSQL copies all rows, with equal counts |
| R-588 | The witness must run etcd only. | S1-D04, A38 | The witness file has one service, the etcd data, the folder of its cluster certificate (read only) and no other volume of the platform |
| R-589 | The broker must have a standby copy. | S1-R181 | After a stop of the active broker, services connect through the shared address to the standby and QoS 1 messages arrive |
| R-590 | A device must join with a code at any time. | S1-R23, S1-R124 | `yw-agent join <address> <code>` with a good code adds the device with the role of the code; a used code is refused; a server that the code does not name gets no secret |
| R-591 | The broker and `/internal/v1` must accept another device only with TLS and a certificate that the hub CA signed. | D-36, D-46, ST-50 | With `deploy/devices.yml`, `docker compose config` shows ports 8883, 8443, 8444 and 8445 on `YW_BIND`, no published port 1883 or 8081, and `require_certificate true` in the broker file. T2, on ports 8883 and 8443: a client with a certificate of the hub CA is accepted; one with no certificate and one with a certificate of another CA are refused |
| R-592 | The platform must open no port to the internet. | S1-X41 | The Compose files publish only on `YW_BIND`; no code asks a router for a port |
| R-593 | The update of one device must check the signature of the release and keep the old version. | S1-R178, S1-R179 | A wrong signature stops the update; the old images stay until the checks pass |
| R-594 | The setups small, medium and large must be described with their files. | S1-I06, S1-I07, S1-I08 | Each setup has a Compose file or an override that passes the check |
| R-595 | A standby must be of the type hot, warm or off. | S1-R144, S1-C32, S1-C33, S1-I18 | Hot: model and streams are open; warm: services run with no stream; off: no service runs |
| R-596 | The database must be on a local disk. | S1-X14, S1-I20 | A database path on NFS, SMB or CIFS gives `database_not_local` and the service does not start |
| R-597 | A device must get its certificate when it joins. | D-36, S1-R23 | After `yw-agent join` with a good code, `YW_TLS_DIR` has `ca.pem`, `device.pem` and `device.key` (mode 0600), and the certificate is valid for the hub CA; the request has the public key and no private key; a used code gives no certificate; the answer for each role has the content of the table in `architecture.md`, and only the role `hub` gets keys, the database password and `YW_ETCD_URLS` |
| R-598 | etcd and PostgreSQL traffic between cluster devices must use TLS with certificates of the cluster CA. | D-50 | The cluster files have `--client-cert-auth` and `--peer-client-cert-auth` for etcd, `hostssl` with `scram-sha-256 clientcert=verify-ca` and no `host` line for other devices in PostgreSQL, and TLS for the REST address of Patroni and the replication. The lease works with a fake etcd that needs a cluster certificate, and gives `tls_refused` with a certificate of the hub CA. T2 with containers, on both programs: a cluster certificate is accepted; no certificate and one of the hub CA are refused; PostgreSQL refuses a connection with no TLS |
| R-599 | On Linux, a script must install the worker on the training computer. | D13, G-B10 | With a fake `uv`: the script calls `uv sync --frozen --extra train`, writes a systemd unit for `yw-worker run`, and prints the `yw-worker pair` command and a text that the NVIDIA libraries come from PyPI with their own licence; a second run changes nothing; on another system it stops with a text |

## X System tests and test tools

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-620 | The pipeline from a clip to an event in the API must work in one process. | S1-R186, S1-R192, S1-R308, D-3 | The fixture clip with a moving block and an approach area gives one event in `GET /events` with its reason |
| R-621 | The same pipeline must work with go2rtc, a broker and containers. | S1-R308, G-L10 | T2: a simulated RTSP camera gives the event in the API; `delay_s` of the line "the stream started" is 1.0 or less |
| R-622 | A tool must record the live stream and take an MQTT message as the alert for the live test. | A2, S1-R321, S1-C80 | `yw-livetest record` copies the stream with FFmpeg and writes the time of each `event/{event}` message |
| R-623 | The live test report must check the five limits. | S1-R320, S1-C77, S1-C78, S1-C79, S1-C80, S1-C81 | 18 of 20 passes and 17 fails; 1 alert in 20 walks passes and 2 fails; below 1 each day; 95% below 2.0 s; delay growth above 0.1 s in 7 days or a restart by hand fails |
| R-624 | Recorded scenes must run against each build. | S1-R296, D8 | The scene runner reads clips from `YW_SCENES`, compares events with the list file, and reports `skipped` with no clips |
| R-625 | Simulated cameras must test 1, 16, 64 and 128 cameras. | S1-C06, S1-R299 | T3: each count runs 10 minutes; recordings have no gap; overload lowers the rate and warns |
| R-626 | Failure tests must stop a camera, the network, the worker and the accelerator. | S1-C75 | T3: the other parts continue; the 7-day run has no gap with no known cause |
| R-627 | Cluster tests must cut power and network and find one active hub. | S1-R300, S1-X48 | T3: for each device the lease log has one holder at each time |
| R-628 | Health tests must freeze a service, cover a camera, set a wrong clock and cut the internet. | S1-R302 | T3: each fault gives the correct warning code |
| R-629 | Disk tests must fill, lock and disconnect a disk during recording. | S1-R303 | T3: recording continues where a place exists; the count of saved events is equal before and after |
| R-630 | Load tests must start motion on many cameras and lose no track during a move. | S1-R301, S1-C11 | T3: no device above 80% for more than 60 s with free capacity on another; track count equal |
| R-631 | Full normal days must count false alerts for each camera each day. | S1-R297, S1-C05, S1-R290 | The report gives a number for each camera; below 1 passes |
| R-632 | The rule test of 7 days for one camera must take less than 1 minute. | S1-C15 | T3: 7 days of made-up tracks at 15 per second with 2 hours of people run below 60 s on the reference hub |
| R-633 | One camera must run at 5 frames per second on a 4-core CPU. | S1-C01, D3 | T3 on the reference hub: YOLO26 nano reaches 5.0 or more full frames per second for 10 minutes with recording on |
| R-634 | The time targets of the pipeline must hold. | S1-C46, S1-C47, S1-C48 | T3: camera to frame 0.5 s or less, frame to track 0.3 s or less, at the 95th percentile |
| R-635 | The user test must have a form and a limit of 10 minutes for the setup. | S1-C14, S1-C76 | `docs/testing/user-test.md` has the steps, the times and the places where a user stopped |
| R-636 | A release must have a passed test record, for its major and minor version, of each adapter that is not in the list `experimental` of `docs/devices.json`. | S1-R319, S1-R08, S1-R324, G-C8, G-D2 | Format test: `docs/devices.json` has the format of `architecture.md`; a name that is not a folder in `crates/adapters/`, or a `pass` with a `map_difference` of 2.1, is refused. These are refused too: another key in the file or in a record; a record with a key that is absent; an empty `device` or `tester`, or one of spaces only; a `map_difference` of -3, `true`, `"0.7"` or an infinite value, also for a `fail`; the version `1.0`; the date `2030-02-30` or `20300131`. The gate of a `v*` tag compares with the version in `Cargo.toml`. For version 1.0.0 it stops with no file; with a file that does not parse; and for an adapter that is not in the list and has no record, only a `fail` record, or only a `pass` record of 0.9.0. It goes on when each adapter is in the list or has a `pass` record of 1.0.0 or 1.0.3 |

## Z Repository and release

| ID | Requirement | Source | Acceptance check |
| --- | --- | --- | --- |
| R-650 | The repository must have the AGPL-3.0 text and a list of all licences. | S1-X43, S1-X45 | `LICENSE` has the AGPL-3.0 text; `THIRD-PARTY-NOTICES.md` lists each dependency and each program of `ci/tools.lock` with its licence; a note says that `cuda-toolkit` states no licence and contains no program |
| R-651 | The core must have no vendor library. | S1-X01, S1-X07, S1-X21, S1-R51 | The architecture test fails when a vendor crate is added to a core crate |
| R-652 | All parts must have one version number. | S1-R295, D-37 | The architecture test fails when one of the three version files differs |
| R-653 | The repository must have no model weights and no Frigate+ models. | S1-X46 | The architecture test fails for a tracked `.onnx` file out of `tests/fixtures/` |
| R-654 | Each build step must end with a private build that passes the tests. | S1-R306, S1-R294, D-56, D-57 | A tag `build-<n>` starts `release.yml`, which runs T1 and calls `t2.yml`. `t2.yml` has all T2 jobs: audit, secret scan, coverage, mutation testing, the PostgreSQL store tests, the images with their stack tests, and the browser test. `ci.yml` calls the same file. `ci/release-check.sh --workflow` passes; it fails when `release.yml` or `t2.yml` has a step that sends an image to a registry or keeps an artifact with a command or action of the list in G-C11, and when `release.yml` calls another workflow. With no changed file against `origin/dev`, the mutation test says so and passes |
| R-655 | The release check must fail until the trademark check has a record. | S1-R322, S1-X44, A6, G-E20 | With no `docs/release/name-check.md` signed by a person, the release job stops. The record has exactly one line that starts with each of `Name:`, `Result:`, `Signed-by:` and `Date:`. A record with `Result: clear` and `Result: conflict`, with two lines `Signed-by:`, or with the signer `TODO` and a blank after it is refused. Two names on one line `Signed-by:` pass |
| R-656 | Known vulnerable or refused dependencies must stop the landing. | S1-X43, G-F8 | A test dependency with a refused licence fails the T2 job; a second advisory for Pillow fails it, and GHSA-rr9w-vmjp-9cg9 does not. With fake programs: a network command of `ci/audit.sh` that fails two times and then passes gives a pass, after waits of 5 s and 15 s; three failures give a failure |
| R-657 | A package with a proprietary licence must be permitted by name only, and only in the extra `train` of the worker. | D13, S1-X43 | The audit reads all of `worker/uv.lock` and installs nothing; the 15 NVIDIA packages and `cuda-toolkit` pass; a new name with the same licence fails; one of the 16 names outside `train` fails; no image file in `deploy/` installs `train` (G-C13); `deploy/worker/install.sh` may install it |

## Defaults

A row above wins over this table.

| Class | Default |
| --- | --- |
| Error text | A `Problem`: `type` = `https://yardwarden.invalid/problems/<code>`, `title`, `status`, `detail`, `fields[]`. The code is snake case. `detail` is one sentence that names the field and the permitted values. Libraries return an enum variant with the same code. `title` is the words of the code with a capital letter at the start: `invalid_box` gives "Invalid box". The requirement row that names a new code defines it (G-G6). One element of `fields[]` is the name of a field, as text (G-G7). The words of serde, for example "expected u8", are sufficient in `detail`; the pages show their own text for each code (G-G5) |
| Status for errors | Shape 400, value 422, state conflict 409, not known or not permitted to know 404, too large 413, wrong type of content 415 |
| Codes of JSON errors | The table below. A row above wins, for example `invalid_zone` for a zone |
| Ordering | Lists go from the newest to the oldest by time. Timelines, tracks and files go from the oldest to the newest |
| Ties | Equal times are ordered by ID, in rising text order. Triggers of one event have no ID: equal times are ordered by the name of the kind |
| Empty and missing input | An empty list gives an empty result and no error. A missing necessary field gives `missing_field`. An empty text counts as missing; a text of spaces only does not, except where a row removes the spaces (R-016) (G-H13). A label, an ID or a name (R-016) that is empty gives its own code, and a field with a fixed list gives `unknown_value` (G-G1). A missing optional field gets its default. `null` counts as missing |
| Absent object | 404 `not_found` with the ID in its printed form. A delete of an absent object gives 404. Bad ID text in a path gives 404 `not_found`, and `detail` does not have the text |
| Non-finite numbers | NaN and infinite values are refused with `out_of_range` at each boundary. Exception: a tensor accepts them, and its reader removes the row (G-E8). JSON has no such value; `1e999` gives `invalid_json` |
| Out of range | Refuse with `out_of_range`, the field and the limits. No value is changed silently |
| Limits are inclusive | A stated limit is a permitted value |
| Names | Camera, zone and person names have the form of R-016 and are saved without the spaces at both ends. Only the space character is removed: a tab or a line break at an end is a control character and is refused. U+2028 and U+2029 are not control characters and are accepted (G-G9). The store and the API check that a name is unique in its kind, compared with no case |
| IDs and paths | IDs as in `architecture.md`, compared as values and printed in lower case with hyphens. File paths come from IDs and times only, never from a name |
| Export file names | ASCII letters, digits, `-` and `_`; other characters become `_` |
| Precision | Coordinates and scores: 32-bit float, compared with tolerance 0.001. JSON prints at most 6 decimals; values that are equal after this rounding are equal for the checks of boxes and zones. Sizes: bytes as integer; pages show powers of 1000 |
| Rounding | Half away from zero in pages; down for days, counts and rates |
| Overflow | A sum that does not fit is refused with `out_of_range` |
| Error behaviour, network | Try again with waits of 1, 2, 4, 8, then 10 s with no end; a permanent answer (4xx) is not tried again |
| Error behaviour, disk | Report `disk_error` with the volume, then the recorder rules apply |
| Error behaviour, bad message | Count it, log it with topic and reason, ignore it |
| Partial failure | A call changes all of its rows or none. Files are written under a temporary name, then renamed |
| Repeat | The same call or message two times has the effect of one |
| Concurrent change | The last write wins for settings, with the revision in the answer. A write with an old `If-Match` revision gives 409 |
| Sizes | JSON body 1 MiB; image upload 10 MiB; model upload 1 GiB; list page 50 rows, 200 at most; text field 1,000 characters, for text that a user or another program sends to the API, not for `reason` of an event (G-H13); zone 64 points; 100 zones for each camera |
| Encoding | UTF-8. Invalid UTF-8 gives 400. Text is shown as text, never as HTML. Names in mail headers are encoded by RFC 2047 |
| Time | `Instant` in UTC, microseconds. Periods include the start and exclude the end. The hub time zone setting applies to schedules, days and pages. A clock step backwards never closes an event early |
| Clock | Code reads the `Clock` argument. Durations use the monotonic clock. The time of `wait` counts from its first poll, not from the call: after `wait(1 s)` is made and then `advance(1 s)`, the first poll is pending, and one more `advance(1 s)` makes it ready. `wait` of zero is ready at its first poll. On the system clock `wait` needs a tokio runtime with a timer; with no runtime it panics. `advance` past the range does not panic: after `advance(Duration::MAX)` two times, from a start of 0, -5, the first or the last `Instant`, `now()` is the last `Instant`, `monotonic()` is `Duration::MAX`, and `wait(Duration::MAX)` is ready at its first poll. A part below 1 microsecond is kept: after each of four `advance` of 700 ns, `now()` has moved by 0, 1, 2 and 2 microseconds in total, and `monotonic()` is 2,800 ns at the end. Exception: the speed of a model run in an adapter uses `std::time::Instant` (G-K11) |
| Time limits | HTTP call between services 5 s; to an outside address 10 s |
| Modes of operation | Each requirement holds with cluster mode off and on, with SQLite and PostgreSQL, and in the modes home, away and night, if its row names no mode |
| Feature is off | The route gives 409 `feature_off`; the page shows how to turn it on |
| Log | One line for each refused input at level `warn` with the code, no input value |

Codes of JSON errors (G-E4, G-G1; the rows with a note are defaults of this file). `read_json` gives them (ST-67):

| Input | Code | Status |
| --- | --- | --- |
| Not JSON, cut or empty text, `1e999`, invalid UTF-8 | `invalid_json` | 400 |
| Wrong type, also a value that is not a text in place of a name of a fixed list; field two times; each other fault of the shape | `invalid_type` | 400 |
| Field absent, or `null` for a necessary field, also for a name of a fixed list | `missing_field` | 400 |
| Bad ID text in a body or a message | `invalid_id` | 422 |
| Value whose error text starts with `<code>: ` | that code | 422 |
| Unknown name in a fixed list, for example the mode `zzz` (note), or an empty text | `unknown_value` | 422 |
| Whole number that its type cannot hold, for example -1 or 300 for 0 to 255 (note) | `out_of_range` | 422 |

When the check runs on the full value and there is no line and no column, `detail` starts with "In the full value," (G-G4). No code reads JSON from a stream, so an I/O error cannot occur (G-G5).

Limit (G-G2): `{"home":null}` in place of the name `home` is accepted. It is not part of the interface, and no test covers it.

Limit (G-F10): the interface has JSON objects only, and JSON prints objects only. The code does not refuse the array form of an object, and no test covers it. A box sent as `[x, y, width, height]` is read as left, top, right, bottom, and is refused only when these values are not a valid box.

Limit (R-018, G-H10): the reader of an event does not compare the path with `end`, with the triggers or with the start of the track. An event with such a fault is accepted. The engine makes these values, and no test covers it.

## Edge cases

Columns: **0** empty and zero; **Inv** invalid and non-finite; **Lim** bounds and overflow; **Dup** duplicates and repeats; **Ord** ordering and ties; **Part** partial failure; **Enc** encoding and escaping; **Time** time zone and precision; **Mode** operating modes.
`D`: the Defaults row of the class applies and is tested. `n/a`: the requirement has no input or state of this class.

| Requirement | 0 | Inv | Lim | Dup | Ord | Part | Enc | Time | Mode |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| R-001 | a box with zero width, also after rounding to 6 decimals: `invalid_box` | NaN: `out_of_range`; text that is not JSON: `invalid_json`; wrong type: `invalid_type` | 0.0 and 1.0 are permitted | n/a | n/a | n/a | n/a | 6 decimals | n/a |
| R-002 | empty: `invalid_label` | capital letter, control character, space at the start or end, two spaces together: `invalid_label` | 64 characters permitted, 65 refused | n/a | n/a | n/a | ASCII only | n/a | n/a |
| R-003 | `{}` gives `missing_field`; `schema` 0: `unknown_value` | text that is not JSON: `invalid_json`; the topic is not in the `Problem`, `Received` gives it beside the fault (G-H5) | `schema` 2: `unknown_value`; `schema` -1 and 4294967296: `out_of_range` | n/a | field order has no effect | n/a | D | n/a | n/a |
| R-004 | time 0 permitted | bad camera ID text: `invalid_id` (R-012) | negative time permitted | same input, same ID | n/a | n/a | the text form of the camera ID has no effect | microseconds | same in cluster mode |
| R-005 | empty secret prints `[redacted]` | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a |
| R-006 | empty list: `invalid_zone`; `points` absent or `null`: `missing_field` | polygon that crosses, touches or overlaps itself: `invalid_zone`; polygon with all points on one line, after rounding to 6 decimals: `invalid_zone`; field of another kind: `invalid_zone` | point at 0 or 1 permitted; 64 points permitted and 65 refused, counted after equal neighbours become one | two neighbour points that are equal after rounding to 6 decimals become one, and the first stays | the point order is kept; two faults: the order in the row | n/a | D | 6 decimals | n/a |
| R-007 | `facing_deg` 0 permitted; empty `inward`: `unknown_value`; `facing_deg` `null`: 180 | another text for `inward`: `unknown_value`; text for `facing_deg`: `invalid_type`; `1e999`: `invalid_json` | less than 360 as a 32-bit float; 360 and negative values: `out_of_range` | field two times: `invalid_type` | the side follows the order of the points; no `inward` comes before a fault of the points | n/a | `Left` is refused | n/a | n/a |
| R-008, R-009, R-010, R-011 | 0 refused | text for a number: `invalid_type` | limits in the row | two equal backup devices: `duplicate_device` | the backup order is kept | n/a | n/a | n/a | n/a |
| R-012, R-015 | empty ID text: `invalid_id`; empty body: `invalid_json`; empty text for a name of a fixed list: `unknown_value` | the rows of "Codes of JSON errors" | nil ID and the largest ID are read; `status` of a `Problem` 0 and 65535 are read, 65536: `out_of_range` | field two times: `invalid_type` with its name in `fields[]` | n/a | n/a | invalid UTF-8: `invalid_json`; upper case and lower case are equal | n/a | n/a |
| R-013 | 0 s permitted | NaN, infinite, negative: `out_of_range` | smallest to largest instant: no overflow | n/a | wrong order: `None` | n/a | n/a | microseconds | n/a |
| R-014 | no image: empty list, no model run | NaN in an image: accepted | n/a | two equal images: two rows | images in the order of the group | unequal shapes: no model run | n/a | n/a | n/a |
| R-016 | empty, or spaces only: `invalid_name` | control character (category Cc) at any position: `invalid_name`; U+2028 and U+2029 are accepted | 64 characters permitted, 65 refused, counted without the spaces at both ends | the type does not check it; a taken name: 409 from the API | n/a | n/a | characters are counted, not bytes | n/a | n/a |
| R-017 | no `_` or no number: `invalid_id`; head with no point: five times `null` | bad camera ID, or a number that is not decimal, has `+` or a zero in front, or is `-0`: `invalid_id` | smallest and largest signed 64-bit number are read; one more: `invalid_id` | n/a | n/a | n/a | camera ID as in R-012 | microseconds | n/a |
| R-018 | no trigger: `invalid_event`; `end` absent: open event; another field absent: `missing_field` | `end` before a trigger, or `id`, `camera_id` or `start` that does not agree: `invalid_event`; a bad part: its own code | 100 path points permitted, 101 refused; `revision` 1 to 4294967295 | two triggers of one kind: `invalid_event` | triggers and path points in time order, else `invalid_event`; equal times are accepted | n/a | n/a | microseconds | open and closed |
| R-020, R-021 | no detections: tracks stay lost | a NaN score is removed and counted | score exactly 0.1 is low, exactly 0.6 is low | two equal boxes: one match, one new track if above 0.6 | equal IoU: the older track gets the match | n/a | n/a | equal frame times: the second frame is ignored | all labels, matched in their own label |
| R-022, R-024 | one frame only: speed 0, no direction | D | time gap above 2 s: match by place only | time not above the last number of the camera: the last number plus 1 | frames out of order are ignored; new tracks of one frame in the order of `detections[]` | n/a | n/a | microseconds | 5, 15 and 30 frames per second |
| R-023 | n/a | n/a | exactly 30.0 s: same track | two persons near: the nearest gets the track | equal distance: the older track | n/a | n/a | time from the last seen frame | n/a |
| R-025, R-026 | box height 0 refused | D | feet below the image: y 1.0 | n/a | n/a | n/a | n/a | n/a | first box already cut: it counts as the full box, `estimated` false, box bottom used |
| R-027 | no zones: empty list | n/a | corner of the image is inside | overlapping zones: all IDs | IDs in text order | n/a | n/a | n/a | n/a |
| R-028, R-029 | no approach area: rule never true | D | exactly 1.5 s is true; stop of exactly 0.5 s ends it | true again in the same visit: no new row | two doors: the nearest linked door | n/a | n/a | seconds from frame times | rule off: never true |
| R-030 | feet on the line are outside | n/a | a step past the end of the line: no trigger | cross in, out, in: one row | more than one segment in a step: the last crossing counts | n/a | n/a | the frame of the step | rule off: never true |
| R-031 | feet on the line are outside | n/a | exactly 1.0 s is true | cross in, out, in: one row | n/a | n/a | n/a | seconds from frame times | rule off: never true |
| R-032, R-033 | no window area: never true | NaN angle counts as not visible | 45 degrees is true; 359 and 1 degree differ by 2 | true again: no new row | both timers end in one frame: the reason of the visible head | n/a | n/a | the 3 s may have gaps below 0.5 s | rule off: never true |
| R-034 | no points: `not_visible` | D | confidence exactly 0.5 counts | n/a | n/a | n/a | n/a | n/a | n/a |
| R-036 | 0 refused | D | 0.1 and 600 permitted | n/a | n/a | n/a | n/a | tenth of a second | n/a |
| R-037, R-038 | n/a | n/a | return at exactly 30 s: open | D | triggers in time order, equal times by the name of the kind | n/a | n/a | D | same in all modes |
| R-039 | duration below 1 s: "less than 1 second" | n/a | 1 gives "1 second"; exactly 120 s: seconds; above 120 s: minutes | n/a | sentences in the order of the triggers | n/a | n/a | whole seconds, rounded down | n/a |
| R-040, R-041, R-042 | no trigger: `record_only` | n/a | lowest level stays | n/a | n/a | n/a | n/a | the mode at the trigger time | nine pairs |
| R-043, R-044 | no schedule: mode stays | start equal to end: `invalid_schedule` | 24 h at most | overlapping rows: `schedule_overlap` | change at the same minute: the schedule | n/a | n/a | local time; a time that does not exist moves to the next one that does | all modes |
| R-045 to R-048 | no events: no suggestion | n/a | exactly 14 days and 30 minutes are in | one suggestion for each group | groups by first event time | n/a | n/a | time of day wraps at midnight | home, away, night |
| R-049, R-050 | no tracks: three empty lists | D | 365 days at most | n/a | events in time order | n/a | n/a | D | the mode of the past time |
| R-051 | empty file: no output, exit 0 | bad line: exit 2 with the line number | n/a | n/a | output in time order | no output after an error | UTF-8 | D | n/a |
| R-052, R-053 | no vector: no join | n/a | exactly 30 s and exactly the limit: join | n/a | two matches: the higher similarity | n/a | n/a | D | feature off: no join |
| R-080 | zero size: `out_of_range` | a wrong number of bytes: `invalid_pixels` | 7680 pixels at most; a small image is made larger | n/a | n/a | n/a | n/a | n/a | odd sizes: pad difference of 1 pixel right and below |
| R-081 to R-084 | zero rows: empty list | NaN row, or class number that is not in `labels[]`: removed and counted | box over the edge is cut there; no area after the cut: removed and counted | equal boxes: as the row says | results from the highest score | n/a | n/a | n/a | each layout |
| R-085, R-086 | empty list: empty list | D | equal to the limit stays | n/a | order kept | n/a | n/a | n/a | n/a |
| R-087, R-089 | no person: empty | NaN refused | n/a | n/a | n/a | n/a | n/a | n/a | n/a |
| R-088 | empty labels: `invalid_manifest` | not JSON, or a label that R-002 refuses: `invalid_manifest` | D | a label two times: `invalid_manifest` | label order gives the class number | n/a | D | n/a | n/a |
| R-100 to R-115 | empty group: empty result | damaged model file: `Unsupported` | too little memory: `OutOfMemory` | a second load gives a second model | results in the input order | a failed conversion leaves no file | n/a | frame times rise | device present and absent |
| R-130, R-131, R-140 | empty payload: ignored and counted | D | payload above 1 MiB refused | QoS 1 repeat: D | order within one topic kept | n/a | UTF-8 topics | n/a | local and MQTT |
| R-132 | no check yet: `starting`, 503 | n/a | n/a | n/a | n/a | n/a | n/a | set clock | standby: ok with `standby` |
| R-133 | empty spool: no call | damaged last line: skipped and counted | spool limit 1 GiB: the oldest rows go, one warning | D | oldest first | a stop in a send repeats the group | D | D | hub away and present |
| R-134 | empty password permitted | wrong key: `cannot_decrypt` | 256 characters | two encryptions differ | n/a | n/a | UTF-8 | n/a | cluster: same key on hub devices |
| R-136, R-137 | no frame: waits with no busy loop; width or height 0: `out_of_range` | wrong header size: connection closed | size above 7680 x 4320 refused with `out_of_range`; all slots held: the new frame is dropped and counted | n/a | frames of one camera rise in `seq` | a dropped frame or a lost reader frees its slots | n/a | n/a | shared memory and TCP |
| R-138, R-139 | no backup list: the main device | n/a | n/a | n/a | equal place: the lower device ID | lease lost in work: stop before the next outside effect | n/a | set clock | cluster off and on |
| R-141, R-142, R-145 | empty file: `tls_file_invalid` | not PEM: `tls_file_invalid` | certificate past its end: refused | n/a | first certificate of a file is the one of the device | a refused connection is tried again with the waits of R-130 | paths with spaces work | hub clock | `mqtt://` and `mqtts://`; device listener on and off |
| R-143 | no address: `missing_field` | damaged public key: `invalid_public_key` | 16 addresses at most | the same device two times: a new certificate, the old one stays valid | n/a | a stop in `create_ca` leaves no partial key file | device ID as text | UTC | cluster: same CA on hub devices |
| R-144 | n/a | no token or wrong token: 401 on the internal listener | n/a | n/a | n/a | n/a | n/a | n/a | internal and device listener |
| R-146, R-148 | empty code: `missing_field` | wrong character: `invalid_join_code` | 41 and 43 characters: `invalid_join_code` | same code, same parts | n/a | server away: tried again with the waits of R-130 until the code ends | upper and lower case, spaces, `-` | n/a | agent and worker |
| R-147 | n/a | D | the end time is exclusive | second open: the later end time | n/a | an open call at the end time finishes | n/a | set clock | join and worker listener |
| R-149 | absent or empty setting: its default | bad address: exit 2 with the code | n/a | second signal: no effect | n/a | broker away: the program tries again (R-130), and a signal stops it with exit 0 | n/a | n/a | twelve programs |
| R-150, R-151 | empty database | file that is not a database: `database_error`, and the file does not change | write lock of the SQLite file held by another program for more than 5 s: `database_error` | second start: no change | migrations in number order | a failed migration rolls back | n/a | n/a | SQLite and PostgreSQL |
| R-152, R-153 | event with no trigger refused | `events` row with no trigger row: not read | reason 1,000 characters | D | revisions rise | D | quotes and `%` in names are kept | microseconds kept | both databases |
| R-154, R-155, R-161 | no rows: empty list | end before start: `out_of_range` | D | D | oldest first | D | n/a | a file that overlaps the period border is in | both databases |
| R-156, R-157, R-162 | nothing to delete: 0 | n/a | exactly 90 and 365 days stay | D | oldest first, groups of 1,000 | a stop continues at the next run | n/a | age from the event end | both databases |
| R-158 | empty password refused | D | password 12 to 256 characters | equal user name: `name_taken` | n/a | D | names in Unicode NFC | D | n/a |
| R-159, R-160 | D | D | D | D | D | D | D | D | both databases |
| R-163 | no row: empty list | D | D | the same save two times: one row | D | both changes or none | the address is compared byte for byte | n/a | both databases |
| R-164 | user with no subscription: only the user goes | unknown user: refused | n/a | second delete: `not_found` | n/a | both deletes or none | n/a | n/a | both databases |
| R-180, R-187 | no low address: `no_low_stream` | bad address: `invalid_address`; in the go2rtc settings, another scheme, a scheme not in lower case or an empty address: `unsupported_address` | port 1 to 65535 | same address two times: `camera_exists` | n/a | one good stream: result for each | password characters are escaped in the URL | n/a | RTSP and ONVIF |
| R-181 to R-185 | stream with no frame: `stale_frame` | n/a | waits as in the row | n/a | n/a | n/a | n/a | a camera clock in the past: hub time used | n/a |
| R-186, R-188, R-189 | none found: empty list | damaged answer ignored | 5 s search | one device with two answers: one row | by address | talk ends when the connection ends | n/a | n/a | guest: talk refused |
| R-190 | empty user name: call with no sign-in | camera gives no time: hub time is used | password of 256 characters | each call has a new nonce | n/a | n/a | password bytes are UTF-8; names are escaped in XML | whole seconds, UTC | camera with and with no password |
| R-200 to R-203 | no frame: no file | damaged packet: file closed, next one opened | key frame gap above 10 s: file cut at the next key frame | D | files in time order | a stop leaves a file that plays | n/a | a clock step starts a new file | each recording mode |
| R-204, R-224 | start in the first 10 s: clip from the first frame | n/a | clip of 1 h at most, then a second part | a second request gives the same clip | n/a | no part of a clip is listed | n/a | D | each recording mode |
| R-205 to R-209 | no files: no work | n/a | 1 and 365 days | D | oldest first | a file that cannot be deleted is tried again and counted | n/a | days in hub time | each mode |
| R-210 to R-215 | empty disk: no sweep | n/a | exactly 10% free: no sweep; 5% permitted | one warning for each state | oldest first, then file name | a stop in the sweep leaves index and disk equal at the next start | n/a | D | one volume and more |
| R-216, R-217, R-219, R-218 | no volume: urgent warning, database and alerts go on | marker with other text: `volume_missing` | n/a | one warning for each volume and day | volumes in the user's order | the file of the error is indexed to its last good part | n/a | n/a | disk, NAS |
| R-220, R-221, R-222, R-225 | nothing to copy | a copy with another SHA-256 is made again | n/a | D | oldest first | temporary name on the NAS | n/a | n/a | NAS on and off |
| R-223, R-226, R-227, R-229 | empty file removed | n/a | n/a | n/a | n/a | D | n/a | set clock | audio on and off |
| R-228 | day with no files: 0 | future day: `out_of_range` | today is permitted; the open file stays | second call: 0 | n/a | D | n/a | day in hub time; an event belongs to its start day | saved events stay |
| R-240 to R-250 | no motion: level 0, idle rate | damaged frame dropped and counted | mask over all pixels: level 0 | n/a | newest frame | n/a | n/a | level second in UTC | automatic rate on and off |
| R-251 to R-254 | no reference: `not_ready` | reference of another size: `not_ready` | n/a | one report for each problem | dark before focus before moved | n/a | n/a | set clock | day and night |
| R-260 to R-267 | no region: no call | frame of an unknown camera ignored | group of 1 and of the maximum | newest frame wins | results by camera and time | a failed group is lost and counted | n/a | set clock | one and more accelerators |
| R-268, R-269, R-271 | no model: `model_missing`, no detection | D | too little memory for two models: old one stays, `out_of_memory` | same model: no change | n/a | the old model stays | n/a | n/a | all cameras and one |
| R-272 | no person: no call | n/a | n/a | n/a | n/a | n/a | n/a | n/a | no pose model: 8 s rule applies |
| R-280, R-284, R-289, R-290 | no image: event with no snapshot, counted | D | D | D | D | save fails: try again, order kept | D | D | recording on and off |
| R-283, R-285, R-287, R-288 | no track: no chunk | zone deleted during an event: event closes by its rule | chunk of 60 s | D | D | D | D | D | home, away, night |
| R-300 to R-304 | no face or plate: no result | image below 32 pixels: no run | exactly 1.5 times: new run | one new run at most | equal score: the earlier frame | n/a | plate text A to Z, 0 to 9, `-` | n/a | feature off: no run |
| R-305 to R-308, R-310 | silence: no message | endpoint answer not JSON: no summary, counted | summary 1,000 characters | D | by similarity, then newest | n/a | summary is text | D | each option on and off |
| R-320 to R-322 | no header: 401 | damaged cookie: 401 | session 30 days, 24 h with no use for a guest | n/a | n/a | n/a | D | D | three roles and public |
| R-324, R-327, R-353 | D | D | D | name taken: 409 | D | D | D | n/a | D |
| R-326 | D | `door_id` that is not the ID of a `door` zone of the set: `invalid_zone` | D | name taken: 409 | `door_id` can name a later zone of the set | a refused set changes nothing | D | n/a | D |
| R-328, R-329 | event with no clip: `clip` is null; no action: `saved_at`, `mark` and `images_deleted_at` are `null` | D | D | a second save or a second delete keeps the first time | the last mark wins | a file that cannot be deleted: 500, `images_deleted_at` stays `null`, the call can be repeated | D | D | recording on and off |
| R-330 | no event: `items` is empty and `next_cursor` is `null`; open event: `end` is `null` | cursor in another form: 422 `invalid_cursor` | D | n/a | newest `start` first; equal `start`: rising ID; pages have no gap and no repeat | n/a | D | D | recording on and off |
| R-331 | D | unknown mode: 422 | n/a | same mode: no message | n/a | D | n/a | `until` in UTC | three modes |
| R-332, R-333 | no camera selected: 422 | end before start: 422 | 365 days at most | D | n/a | D | D | end is exclusive | each permission on and off |
| R-334, R-335 | D | D | D | live view: one row for each camera and session | D | the action fails when its row cannot be written | D | D | three roles |
| R-336, R-337 | 0 cameras: 0 | D | 1,000 cameras | n/a | n/a | n/a | n/a | n/a | NAS on and off |
| R-340 to R-342 | empty system: valid backup | wrong password: `wrong_password` | password 12 characters or more | two backups in one day: two files, last 7 kept | newest first | temporary name, then renamed; a failed restore changes nothing | D | day in hub time | cluster off and on |
| R-343, R-344 | period with no video: 409 `no_video` | file not a package: `not_a_package` | 24 h at most | D | files in time order | no partial package | name text in the image is escaped | local time with offset | H.264 and H.265 |
| R-345, R-346 | no camera found: manual address | D | D | the same step again: same result | steps in order | a stop continues at the last good step | D | n/a | with and without a secure address |
| R-347, R-348, R-349, R-350, R-352, R-354, R-355 | no match: empty list | D | D | D | D | D | D | D | feature on and off |
| R-358 | no role: `device` | unknown role: 422 | 10 codes at one time, then 409 | two uses at one time: one device | n/a | a failed join leaves the code valid and no device row | D | set clock | cluster mode off: roles `hub` and `witness` give 409 `feature_off` |
| R-359 | n/a | wrong token: 401 | sizes: D | D | n/a | n/a | n/a | n/a | worker listener on and off |
| R-360 | no `endpoint`: `missing_field`; empty `replaces` counts as missing | an address that is not `https`, or a damaged key: 422 `invalid_subscription` | D | `replaces` equal to `endpoint`: the row stays | the last save wins | both changes or none | D | n/a | viewer, owner, guest with and without the permission |
| R-370 to R-379 | no device: camera waits, warning | report with load below 0 ignored | exactly 80%: no move | D | equal capacity: the lower device ID | a move that fails leaves the old device | n/a | set clock | cluster off and on |
| R-380 to R-383 | no report yet: `starting` for 30 s | D | limits in the row are good values | one warning for each fault and 24 h | n/a | n/a | n/a | monotonic clock | cluster off and on |
| R-384 to R-388, R-391 | no backup device: 409 `no_backup` | D | n/a | a second switch during a switch: 409 | user order | a failed switch leaves the old holder | n/a | D | 1, 2, 2 and witness, 3 |
| R-390 | empty address: 422 | address not HTTPS: 422 | n/a | one signal each minute | n/a | a failure is counted, not repeated | n/a | set clock | on and off |
| R-410 to R-419 | no path set: warning on the page, event waits | D | D | D | oldest first | one path fails: only that path is tried again | names as text | set clock | three modes |
| R-420, R-421, R-422 | no device: no call | D | siren 1 to 300 s | one start for each event | n/a | a failed call gives a warning | n/a | set clock | each option on and off |
| R-423 to R-426 | D | D | D | D | D | D | D | D | secure address present and absent |
| R-427, R-428 | empty text: permitted | receiver key that is not a point of the curve: `invalid_subscription` | limits in the row | n/a | n/a | n/a | UTF-8 text | whole seconds, UTC | with no secure address no push message is sent (R-425) |
| R-429 | no subscription: no push call | an answer that is not HTTP counts as no answer | exactly 10 s: the answer is in time | the row is gone already: no error | n/a | a delete that fails is logged, and the alert goes on | n/a | set clock | n/a |
| R-450 to R-452, R-455 | empty period: three empty rows | end before start: 422 | 24 h and 1 minute | D | oldest first | one camera fails: others play | n/a | a day of 23 or 25 hours is complete | one and more cameras |
| R-454, R-456 to R-460 | time in a gap: `no_video` with the next time | D | clip 1 s to 1 h | D | n/a | a client that leaves stops the conversion | D | D | H.264 and H.265 |
| R-480 to R-485 | no adapter report: only CPU models | D | D | same file two times: one version | newest first | a stopped download starts again; no partial file is listed | D | D | online and offline |
| R-486 to R-493 | no labels: 409 `no_labels` | box out of the image: 422 | 1 image at least in each split | D | D | a result with a wrong SHA-256 is refused | D | training hours in hub time, across midnight | worker present and absent |
| R-510 to R-518 | no camera: link to the wizard | message with an unknown camera ignored | 1 to 128 cards | D | newest motion first; equal: camera name | one stream fails: its card shows the state | names as text | browser time zone is not used; hub zone is | wall, desktop, phone |
| R-519 | no zone: help text; no yard: `inward` is `right` | D | points stay in the image | two turns give the first side again | n/a | a failed save keeps the drawing | D | n/a | mouse, touch, keyboard |
| R-520 to R-523 | day with no video: text and next day with video | n/a | first and last frame stop | n/a | D | D | D | hub zone; the hour that occurs two times has its offset | one and more cameras |
| R-524 to R-534 | empty state text | field error at its field | D | a double click sends one call | D | a failed save keeps the entries | D | D | secure and not secure address |
| R-560 to R-567 | no images: `no_labels` | damaged image: listed, job goes on below 1% | epochs 1 to 1,000 | D | seed fixed | last save is complete or absent | file names with non-ASCII characters | UTC | CUDA, Mac, CPU refused |
| R-568 | no saved CA: pair first | CA file damaged: `tls_file_invalid` | D | second pairing replaces CA and token | n/a | a stop in the pairing leaves the old CA and token, or none | paths with spaces work | n/a | Linux and Mac |
| R-580 to R-585, R-596, R-599 | no recording path: the installer asks | D | port in use: the installer names it | second install: update | n/a | a stopped install can run again | paths with spaces work | n/a | x86, ARM, Mac |
| R-586 to R-595, R-597, R-598 | n/a | wrong code: refused | code valid 10 minutes | D | user order | a failed join leaves no device row | n/a | D | cluster off and on; hot, warm, off |
| R-620, R-621, R-622, R-624 | clip with no motion: no event | damaged clip: error with its name | n/a | D | D | D | D | D | T1 and T2 |
| R-636 | no file: the gate stops; no records and all adapters in `experimental`: it goes on; empty `device` or `tester`: refused | file does not parse, unknown adapter, other `result`, other or absent key: refused | `map_difference` of 0 and of exactly 2.0: pass; below 0: refused | two records of one adapter: one good `pass` is sufficient | the order of the records has no effect | n/a | names as text | `version` compared by major and minor number; `date` is a calendar day | `build-*` tag: no gate; `v*` tag: gate |
| R-655 | no file or an empty file: the gate stops | other name, other result, other date format: refused | n/a | two lines for one field: refused | the order of the lines has no effect | n/a | a blank after `TODO`: refused; CR at the end of a line is ignored | `YYYY-MM-DD` | `build-*` tag: no gate; `v*` tag: gate |
| R-623, R-631 | no data: exit 2 | D | exact limits pass or fail as the row says | n/a | n/a | n/a | n/a | days of 24 h from the start | n/a |

Requirements with `n/a` in all classes, because they take no input and change no state, or are measured at T3: R-035, R-135, R-270, R-273, R-281, R-282, R-286, R-309, R-323, R-325, R-338, R-339, R-351, R-356, R-357, R-389, R-411, R-453, R-461, R-494, R-625 to R-630, R-632 to R-635, R-650 to R-654, R-656, R-657.

## S1 items met by other rows

| Item | Met by |
| --- | --- |
| S1-D01, S1-R58, S1-R319 | All requirements |
| S1-D02, S1-R255 | R-524 |
| S1-D03, S1-I01, S1-I02, S1-I03, S1-I04, S1-R98 | R-580; component table and bus messages of `architecture.md` |
| S1-D06 | R-114, R-651 |
| S1-R02 | R-020 to R-039, R-051 |
| S1-R04, S1-X08, S1-I69 | R-104, R-180, R-200 |
| S1-R10 | R-008, R-200, R-240 |
| S1-R28, S1-R111, S1-R140 | R-138, R-374, R-383 to R-386, R-595 |
| S1-R62, S1-R67, S1-R71, S1-R74, S1-R78, S1-R84, S1-R89 | R-028 to R-031; R-103 to R-106; R-370 to R-375; R-391; R-343; R-107, R-108; R-109 to R-111 |
| S1-R132, S1-I11 | R-265, R-266, R-370 |
| S1-R216 | R-300 |
| S1-R286 | R-241, R-511. The words "and recording" are replaced by D4 |
| S1-R325 | R-246, R-248 |
| S1-R328 | R-450, R-520, R-521 |
| S1-C19, S1-C20, S1-C22, S1-C23, S1-C24, S1-C25 | R-336 (same formula for 4, 16, 64 and 128 cameras) |
| S1-C28 | R-266 |
| S1-C51 | R-250, R-345 |
| S1-I22 | R-220, R-222 |
| S1-I52 | R-081, R-082, R-480 |
| S1-X38 | R-390, R-421, R-592; ST-50 |
| S1-X20, S1-X52 | R-357 |
| S1-R305, S1-R309, S1-R310, S1-R311, S1-R312, S1-R313, S1-R314, S1-R315, S1-R316, S1-R317, S1-R318, S1-R329 | Chain table of `plan.md`, R-654 |
| S1-R293 | D-1, D-2, R-450 |

## Out of scope

### S1

| Items | Reason |
| --- | --- |
| S1-X02, S1-X03 | S1 puts these outside version 1.0 |
| S1-X51 | Replaced by D9 |
| S1-X53 | A statement on legal advice; no product behaviour |
| S1-I56, S1-I75 | YOLO27: licence not confirmed (A5) |
| S1-R323 | First hub chosen by D3; first training device by A1 |
| S1-I68, S1-I70, S1-I71, S1-I72, S1-I73, S1-I74, S1-I76, S1-I77, S1-I78 | Links to sources; no product behaviour |

### Helper documents

D0: S2 to S17 add no requirements. An item that `architecture.md` uses as a method and that no row cites is marked *method*.

**S2** - Clipper: a general prediction service for the cloud. Only the group size control is used.

*method*: S2-R24 S2-R49 S2-X02

S2-F02 S2-F03 S2-F04 S2-F05 S2-F06 S2-C01 S2-C02 S2-C03 S2-C04 S2-C05 S2-C06 S2-C07 S2-C08 S2-C09 S2-C10 S2-C11 S2-C12 S2-C13 S2-C14 S2-C16 S2-C17 S2-C18 S2-C19 S2-C20 S2-C21 S2-C22 S2-C23 S2-C24 S2-C25 S2-C26 S2-C27 S2-C28 S2-C29 S2-C30 S2-C31 S2-C32 S2-C33 S2-C34 S2-R01 S2-R02 S2-R03 S2-R04 S2-R05 S2-R06 S2-R07 S2-R08 S2-R09 S2-R10 S2-R11 S2-R12 S2-R13 S2-R14 S2-R15 S2-R16 S2-R17 S2-R18 S2-R19 S2-R20 S2-R21 S2-R22 S2-R23 S2-R25 S2-R26 S2-R27 S2-R28 S2-R29 S2-R30 S2-R31 S2-R32 S2-R33 S2-R34 S2-R35 S2-R36 S2-R37 S2-R38 S2-R39 S2-R40 S2-R41 S2-R42 S2-R43 S2-R44 S2-R45 S2-R46 S2-R47 S2-R48 S2-R50 S2-R51 S2-R52 S2-R53 S2-R54 S2-R55 S2-R56 S2-R57 S2-R58 S2-R59 S2-R60 S2-R61 S2-I01 S2-I02 S2-I03 S2-I04 S2-I05 S2-I06 S2-I07 S2-I08 S2-I09 S2-I10 S2-I11 S2-I12 S2-I13 S2-I14 S2-I15 S2-I16 S2-I17 S2-I18 S2-I19 S2-I20 S2-I21 S2-I22 S2-I23 S2-D01 S2-D02 S2-D03 S2-D04 S2-D05 S2-D06 S2-D07 S2-D08 S2-D09 S2-D10 S2-D11 S2-D12 S2-D13 S2-D14 S2-D15 S2-D16 S2-D17 S2-X01 S2-X03 S2-X04 S2-X05 S2-X06 S2-X07 S2-X08 S2-X09 S2-X10 S2-X11 S2-X12 S2-X13

**S3** - ArcFace: training of a face model and its results. The platform trains no face model (S1-X05) and uses only the vector comparison.

*method*: S3-R11

S3-F01 S3-F02 S3-F03 S3-F04 S3-F05 S3-F06 S3-F07 S3-F08 S3-F09 S3-F10 S3-F11 S3-F12 S3-C01 S3-C02 S3-C03 S3-C04 S3-C05 S3-C06 S3-C07 S3-C08 S3-C09 S3-C10 S3-C11 S3-C12 S3-C13 S3-C14 S3-C15 S3-C16 S3-C17 S3-C18 S3-C19 S3-C20 S3-C21 S3-C22 S3-C23 S3-C24 S3-C25 S3-C26 S3-C27 S3-C28 S3-C29 S3-C30 S3-C31 S3-C32 S3-C33 S3-C34 S3-C35 S3-C36 S3-C37 S3-C38 S3-C39 S3-C40 S3-C41 S3-C42 S3-C43 S3-C44 S3-C45 S3-C46 S3-C47 S3-C48 S3-C49 S3-C50 S3-C51 S3-C52 S3-C53 S3-C54 S3-C55 S3-C56 S3-C57 S3-C58 S3-C59 S3-C60 S3-C61 S3-C62 S3-C63 S3-C64 S3-C65 S3-C66 S3-C67 S3-C68 S3-C69 S3-C70 S3-C71 S3-C72 S3-C73 S3-C74 S3-C75 S3-C76 S3-C77 S3-C78 S3-C79 S3-C80 S3-C81 S3-C82 S3-R01 S3-R02 S3-R04 S3-R05 S3-R06 S3-R07 S3-R08 S3-R09 S3-R10 S3-R12 S3-R13 S3-R14 S3-R15 S3-R16 S3-R17 S3-R18 S3-R19 S3-R20 S3-R21 S3-R22 S3-R23 S3-R24 S3-R25 S3-R26 S3-R27 S3-R28 S3-R29 S3-I01 S3-I02 S3-I03 S3-D01 S3-D02 S3-D04 S3-D05 S3-D06 S3-D07 S3-D08 S3-D09 S3-D10 S3-D11 S3-D12 S3-D13 S3-D14 S3-D15 S3-D16 S3-D17 S3-D18 S3-D19 S3-D20 S3-X01 S3-X02 S3-X03 S3-X04 S3-X05 S3-X06 S3-X07 S3-X08 S3-X09 S3-X10 S3-X11 S3-X12 S3-X13 S3-X14 S3-X15 S3-X16 S3-X17 S3-X18 S3-X19 S3-X20

**S4** - OSNet: architecture, training and results. The user supplies the appearance model (D7).

*method*: S4-F13 S4-I01

S4-F01 S4-F02 S4-F03 S4-F04 S4-F05 S4-F06 S4-F07 S4-F08 S4-F09 S4-F10 S4-F11 S4-F12 S4-F14 S4-F15 S4-C01 S4-C02 S4-C03 S4-C04 S4-C05 S4-C06 S4-C07 S4-C08 S4-C09 S4-C10 S4-C11 S4-C12 S4-C13 S4-C14 S4-C15 S4-C16 S4-C17 S4-C18 S4-C19 S4-C20 S4-C21 S4-C22 S4-C23 S4-C24 S4-C25 S4-C26 S4-C27 S4-C28 S4-C29 S4-C30 S4-C31 S4-C32 S4-C33 S4-C34 S4-C35 S4-C36 S4-C37 S4-C38 S4-C39 S4-C40 S4-C41 S4-C42 S4-C43 S4-C44 S4-C45 S4-C46 S4-C47 S4-C48 S4-C49 S4-C50 S4-C51 S4-C52 S4-C53 S4-C54 S4-C55 S4-C56 S4-C57 S4-C58 S4-C59 S4-C60 S4-C61 S4-C62 S4-C63 S4-C64 S4-C65 S4-C66 S4-C67 S4-C68 S4-C69 S4-C70 S4-C71 S4-C72 S4-C73 S4-C74 S4-C75 S4-C76 S4-C77 S4-R01 S4-R02 S4-R03 S4-R04 S4-R05 S4-R06 S4-R07 S4-R08 S4-R09 S4-R10 S4-R11 S4-R12 S4-R13 S4-R14 S4-R15 S4-R16 S4-R17 S4-R18 S4-R19 S4-R20 S4-R21 S4-R22 S4-R23 S4-R24 S4-R25 S4-R26 S4-R27 S4-R28 S4-R29 S4-R30 S4-R31 S4-R32 S4-R33 S4-R34 S4-R35 S4-R36 S4-R37 S4-R38 S4-R39 S4-R40 S4-R41 S4-R42 S4-R43 S4-R44 S4-I02 S4-I03 S4-I04 S4-I05 S4-I06 S4-I07 S4-I08 S4-I09 S4-I10 S4-I11 S4-I12 S4-I13 S4-I14 S4-I15 S4-I16 S4-I17 S4-I18 S4-I19 S4-D01 S4-D02 S4-D03 S4-D04 S4-D05 S4-D06 S4-D07 S4-D08 S4-D09 S4-D10 S4-D11 S4-D12 S4-D13 S4-X01 S4-X02 S4-X03 S4-X04

**S5** - PANNs: training, other architectures and results. Only the input steps are used.

*method*: S5-C02 S5-R07 S5-I01

S5-F01 S5-F02 S5-F03 S5-F04 S5-F05 S5-C01 S5-C03 S5-C04 S5-C05 S5-C06 S5-C07 S5-C08 S5-C09 S5-C10 S5-C11 S5-C12 S5-C13 S5-C14 S5-C15 S5-C16 S5-C17 S5-C18 S5-C19 S5-C20 S5-C21 S5-C22 S5-C23 S5-C24 S5-C25 S5-C26 S5-C27 S5-C28 S5-C29 S5-C30 S5-C31 S5-C32 S5-C33 S5-C34 S5-C35 S5-C36 S5-C37 S5-C38 S5-C39 S5-C40 S5-C41 S5-C42 S5-C43 S5-C44 S5-C45 S5-C46 S5-C47 S5-C48 S5-C49 S5-C50 S5-C51 S5-C52 S5-C53 S5-C54 S5-C55 S5-C56 S5-C57 S5-C58 S5-C59 S5-C60 S5-C61 S5-C62 S5-C63 S5-C64 S5-C65 S5-C66 S5-C67 S5-C68 S5-C69 S5-C70 S5-C71 S5-C72 S5-C73 S5-C74 S5-C75 S5-C76 S5-C77 S5-C78 S5-C79 S5-C80 S5-C81 S5-C82 S5-C83 S5-C84 S5-C85 S5-C86 S5-C87 S5-C88 S5-C89 S5-C90 S5-C91 S5-C92 S5-C93 S5-C94 S5-C95 S5-C96 S5-C97 S5-C98 S5-C99 S5-C100 S5-C101 S5-C102 S5-C103 S5-C104 S5-C105 S5-C106 S5-R02 S5-R03 S5-R04 S5-R05 S5-R06 S5-R08 S5-R09 S5-R10 S5-R11 S5-R12 S5-R13 S5-R14 S5-R15 S5-R16 S5-R17 S5-R18 S5-R19 S5-R20 S5-R21 S5-R22 S5-R23 S5-R24 S5-R25 S5-R26 S5-R27 S5-R28 S5-R29 S5-R30 S5-R31 S5-R32 S5-R33 S5-R34 S5-R35 S5-R36 S5-R37 S5-R38 S5-R39 S5-R40 S5-R41 S5-R42 S5-I02 S5-I03 S5-I04 S5-I05 S5-I06 S5-I07 S5-I08 S5-I09 S5-I10 S5-I11 S5-I12 S5-I13 S5-I14 S5-I15 S5-I16 S5-D01 S5-D02 S5-D03 S5-D04 S5-D05 S5-D06 S5-D07 S5-D08 S5-D09 S5-D10 S5-D11 S5-D12 S5-D13 S5-D14 S5-D15 S5-D16 S5-D17 S5-D18 S5-D19 S5-D20 S5-D21 S5-X01 S5-X02 S5-X03 S5-X04

**S6** - MEVA data set and its measures. The project uses its own scenes (D8) and counts alerts for each camera each day (CF-057).

S6-F01 S6-F02 S6-F03 S6-C01 S6-C02 S6-C03 S6-C04 S6-C05 S6-C06 S6-C07 S6-C08 S6-C09 S6-C10 S6-C11 S6-C12 S6-C13 S6-C14 S6-C15 S6-C16 S6-C17 S6-C18 S6-C19 S6-C20 S6-C21 S6-C22 S6-C23 S6-C24 S6-C25 S6-C26 S6-C27 S6-C28 S6-C29 S6-C30 S6-C31 S6-C32 S6-C33 S6-C34 S6-C35 S6-C36 S6-C37 S6-C38 S6-C39 S6-R01 S6-R02 S6-R03 S6-R04 S6-R05 S6-R06 S6-R07 S6-R08 S6-R09 S6-R10 S6-R11 S6-R12 S6-R13 S6-R14 S6-R15 S6-R16 S6-R17 S6-R18 S6-R19 S6-R20 S6-R21 S6-R22 S6-R23 S6-R24 S6-R25 S6-R26 S6-R27 S6-R28 S6-R29 S6-I01 S6-I02 S6-I03 S6-I04 S6-I05 S6-I06 S6-I07 S6-I08 S6-I09 S6-I10 S6-I11 S6-D01 S6-D02 S6-D03 S6-D04 S6-D05 S6-D06 S6-D07 S6-D08 S6-D09 S6-D10 S6-X01 S6-X02 S6-X03 S6-X04 S6-X05

**S7** - CLIP: training, other tasks, results, bias tests. Only the text search steps are used.

*method*: S7-R27 S7-R31 S7-I09

S7-F01 S7-F02 S7-F03 S7-F04 S7-F05 S7-F06 S7-F07 S7-F08 S7-F09 S7-F10 S7-F11 S7-F13 S7-F14 S7-F15 S7-F16 S7-F17 S7-F18 S7-F19 S7-C01 S7-C02 S7-C03 S7-C04 S7-C05 S7-C06 S7-C07 S7-C08 S7-C09 S7-C10 S7-C11 S7-C12 S7-C13 S7-C14 S7-C15 S7-C16 S7-C17 S7-C18 S7-C19 S7-C20 S7-C21 S7-C22 S7-C23 S7-C24 S7-C25 S7-C26 S7-C27 S7-C28 S7-C29 S7-C30 S7-C31 S7-C32 S7-C33 S7-C34 S7-C35 S7-C36 S7-C37 S7-C38 S7-C39 S7-C40 S7-C41 S7-C42 S7-C43 S7-C44 S7-C45 S7-C46 S7-C47 S7-C48 S7-C49 S7-C50 S7-C51 S7-C52 S7-C53 S7-C54 S7-C55 S7-C56 S7-C57 S7-C58 S7-C59 S7-C60 S7-C61 S7-C62 S7-C63 S7-C64 S7-C65 S7-C66 S7-C67 S7-C68 S7-C69 S7-C70 S7-C71 S7-C72 S7-C73 S7-C74 S7-C75 S7-C76 S7-C77 S7-C78 S7-C79 S7-C80 S7-C81 S7-C82 S7-C83 S7-C84 S7-C85 S7-C86 S7-C87 S7-C88 S7-C89 S7-C90 S7-C91 S7-C92 S7-C93 S7-C94 S7-C95 S7-C96 S7-C97 S7-C98 S7-C99 S7-C100 S7-C101 S7-C102 S7-C103 S7-C104 S7-C105 S7-C106 S7-C107 S7-C108 S7-C109 S7-C110 S7-C111 S7-C112 S7-C113 S7-C114 S7-C115 S7-C116 S7-C117 S7-C118 S7-C119 S7-C120 S7-C121 S7-C122 S7-C123 S7-C124 S7-C125 S7-C126 S7-C127 S7-C128 S7-C129 S7-C130 S7-C131 S7-C132 S7-C133 S7-C134 S7-C135 S7-C136 S7-C137 S7-C138 S7-C139 S7-C140 S7-C141 S7-C142 S7-C143 S7-C144 S7-C145 S7-C146 S7-C147 S7-C148 S7-C149 S7-C150 S7-C151 S7-C152 S7-C153 S7-C154 S7-C155 S7-C156 S7-C157 S7-C158 S7-C159 S7-C160 S7-C161 S7-C162 S7-C163 S7-C164 S7-C165 S7-C166 S7-C167 S7-C168 S7-C169 S7-C170 S7-C171 S7-C172 S7-C173 S7-C174 S7-C175 S7-C176 S7-C177 S7-C178 S7-C179 S7-C180 S7-C181 S7-C182 S7-C183 S7-C184 S7-C185 S7-C186 S7-C187 S7-C188 S7-C189 S7-C190 S7-C191 S7-C192 S7-C193 S7-C194 S7-C195 S7-C196 S7-C197 S7-C198 S7-R01 S7-R02 S7-R03 S7-R04 S7-R05 S7-R06 S7-R07 S7-R08 S7-R09 S7-R10 S7-R11 S7-R12 S7-R13 S7-R14 S7-R15 S7-R16 S7-R17 S7-R18 S7-R19 S7-R20 S7-R21 S7-R22 S7-R23 S7-R24 S7-R25 S7-R26 S7-R28 S7-R29 S7-R30 S7-R32 S7-R33 S7-R34 S7-R35 S7-R36 S7-R37 S7-R38 S7-R39 S7-R40 S7-R41 S7-R42 S7-R43 S7-R44 S7-R45 S7-R46 S7-R47 S7-R48 S7-R49 S7-R50 S7-R51 S7-R52 S7-R53 S7-R54 S7-R55 S7-R56 S7-R57 S7-R58 S7-R59 S7-R60 S7-R61 S7-I01 S7-I02 S7-I03 S7-I04 S7-I05 S7-I06 S7-I07 S7-I08 S7-I10 S7-I11 S7-I12 S7-I13 S7-I14 S7-I15 S7-I16 S7-I17 S7-I18 S7-I19 S7-I20 S7-I21 S7-I22 S7-I23 S7-I24 S7-I25 S7-I26 S7-I27 S7-I28 S7-I29 S7-I30 S7-I31 S7-I32 S7-I33 S7-I34 S7-I35 S7-I36 S7-I37 S7-D01 S7-D02 S7-D03 S7-D04 S7-D05 S7-D06 S7-D07 S7-D08 S7-D09 S7-D10 S7-D11 S7-D12 S7-D13 S7-D14 S7-D15 S7-D16 S7-D17 S7-D18 S7-D19 S7-D20 S7-D21 S7-D22 S7-D23 S7-D24 S7-D25 S7-D26 S7-X01 S7-X02 S7-X03 S7-X04 S7-X05 S7-X06 S7-X07 S7-X08 S7-X09 S7-X10 S7-X11 S7-X12 S7-X13 S7-X14 S7-X15 S7-X16 S7-X17 S7-X18 S7-X19 S7-X20 S7-X21 S7-X22 S7-X23 S7-X24 S7-X25 S7-X26 S7-X27 S7-X28 S7-X29 S7-X30 S7-X31 S7-X32 S7-X33 S7-X34 S7-X35 S7-X36 S7-X37 S7-X38 S7-X39 S7-X40 S7-X41 S7-X42 S7-X43 S7-X44 S7-X45 S7-X46 S7-X47 S7-X48 S7-X49 S7-X50 S7-X51

**S8** - ByteTrack: results, training, camera-motion data sets, interpolation. Only the association steps are used; lost tracks follow S1-C66 (CF-040).

*method*: S8-R03 S8-R04

S8-F02 S8-F03 S8-F04 S8-C01 S8-C02 S8-C03 S8-C04 S8-C07 S8-C08 S8-C09 S8-C10 S8-C11 S8-C12 S8-C13 S8-C14 S8-C15 S8-C16 S8-C17 S8-C18 S8-C19 S8-C20 S8-C21 S8-C22 S8-C23 S8-C24 S8-C25 S8-C26 S8-C27 S8-C28 S8-C29 S8-C30 S8-C31 S8-C32 S8-C33 S8-C34 S8-C35 S8-C36 S8-C37 S8-C38 S8-C39 S8-C40 S8-C41 S8-C42 S8-C43 S8-C44 S8-C45 S8-C46 S8-C47 S8-C48 S8-C49 S8-C50 S8-C51 S8-C52 S8-C53 S8-C54 S8-C55 S8-C56 S8-C57 S8-C58 S8-C59 S8-C60 S8-C61 S8-C62 S8-C63 S8-C64 S8-C65 S8-C66 S8-C67 S8-C68 S8-C69 S8-C70 S8-C71 S8-C72 S8-C73 S8-C74 S8-C75 S8-C76 S8-C77 S8-C78 S8-C79 S8-R01 S8-R02 S8-R05 S8-R06 S8-R07 S8-R08 S8-R10 S8-R12 S8-R13 S8-R14 S8-R15 S8-R16 S8-R17 S8-R18 S8-R19 S8-R20 S8-R21 S8-R22 S8-R23 S8-R24 S8-R25 S8-R26 S8-R27 S8-R28 S8-R29 S8-R30 S8-R31 S8-R32 S8-R33 S8-R34 S8-I01 S8-I02 S8-I03 S8-I04 S8-I05 S8-I06 S8-I07 S8-D01 S8-D02 S8-D03 S8-D04 S8-D05 S8-D07 S8-D08 S8-D09 S8-D10 S8-D11 S8-D12 S8-D13 S8-D14 S8-D15 S8-D16 S8-D17 S8-D18 S8-X01 S8-X04 S8-X05 S8-X06 S8-X07

**S9** - RTMPose: not selected; the pose model is YOLO26 pose (architecture, model catalog).

S9-F01 S9-F02 S9-F03 S9-F04 S9-F05 S9-F06 S9-C01 S9-C02 S9-C03 S9-C04 S9-C05 S9-C06 S9-C07 S9-C08 S9-C09 S9-C10 S9-C11 S9-C12 S9-C13 S9-C14 S9-C15 S9-C16 S9-C17 S9-C18 S9-C19 S9-C20 S9-C21 S9-C22 S9-C23 S9-C24 S9-C25 S9-C26 S9-C27 S9-C28 S9-C29 S9-C30 S9-C31 S9-C32 S9-C33 S9-C34 S9-C35 S9-C36 S9-C37 S9-C38 S9-C39 S9-C40 S9-C41 S9-C42 S9-C43 S9-C44 S9-C45 S9-C46 S9-C47 S9-C48 S9-C49 S9-C50 S9-C51 S9-C52 S9-C53 S9-C54 S9-C55 S9-C56 S9-C57 S9-C58 S9-C59 S9-C60 S9-C61 S9-C62 S9-C63 S9-C64 S9-C65 S9-C66 S9-C67 S9-C68 S9-C69 S9-C70 S9-C71 S9-C72 S9-C73 S9-C74 S9-C75 S9-C76 S9-C77 S9-C78 S9-C79 S9-C80 S9-C81 S9-C82 S9-C83 S9-C84 S9-C85 S9-C86 S9-C87 S9-C88 S9-C89 S9-C90 S9-C91 S9-C92 S9-C93 S9-C94 S9-C95 S9-C96 S9-C97 S9-C98 S9-C99 S9-C100 S9-C101 S9-C102 S9-C103 S9-C104 S9-C105 S9-C106 S9-C107 S9-C108 S9-C109 S9-C110 S9-C111 S9-C112 S9-C113 S9-C114 S9-C115 S9-C116 S9-C117 S9-C118 S9-C119 S9-C120 S9-C121 S9-C122 S9-C123 S9-C124 S9-C125 S9-C126 S9-C127 S9-C128 S9-C129 S9-C130 S9-C131 S9-C132 S9-C133 S9-C134 S9-C135 S9-C136 S9-C137 S9-C138 S9-C139 S9-C140 S9-C141 S9-C142 S9-C143 S9-C144 S9-C145 S9-C146 S9-C147 S9-C148 S9-C149 S9-C150 S9-C151 S9-C152 S9-C153 S9-C154 S9-C155 S9-C156 S9-C157 S9-C158 S9-C159 S9-C160 S9-C161 S9-C162 S9-C163 S9-C164 S9-C165 S9-C166 S9-C167 S9-C168 S9-R01 S9-R02 S9-R03 S9-R04 S9-R05 S9-R06 S9-R07 S9-R08 S9-R09 S9-R10 S9-R11 S9-R12 S9-R13 S9-R14 S9-R15 S9-R16 S9-R17 S9-R18 S9-R19 S9-R20 S9-R21 S9-R22 S9-R23 S9-R24 S9-I01 S9-I02 S9-I03 S9-I04 S9-I05 S9-I06 S9-I07 S9-I08 S9-I09 S9-I10 S9-I11 S9-I12 S9-I13 S9-I14 S9-I15 S9-D01 S9-D02 S9-D03 S9-D04 S9-D05 S9-D06 S9-D07 S9-D08 S9-D09 S9-X01 S9-X02 S9-X03 S9-X04 S9-X05 S9-X06 S9-X07 S9-X08 S9-X09 S9-X10 S9-X11

**S10** - 6DRepNet: a separate head pose network is not used (A28).

S10-F01 S10-F02 S10-F03 S10-F04 S10-F05 S10-F06 S10-F07 S10-F08 S10-F09 S10-F10 S10-F11 S10-F12 S10-C01 S10-C02 S10-C03 S10-C04 S10-C05 S10-C06 S10-C07 S10-C08 S10-C09 S10-C10 S10-C11 S10-C12 S10-C13 S10-C14 S10-C15 S10-C16 S10-C17 S10-C18 S10-C19 S10-C20 S10-C21 S10-C22 S10-C23 S10-C24 S10-C25 S10-C26 S10-C27 S10-C28 S10-C29 S10-C30 S10-C31 S10-C32 S10-C33 S10-C34 S10-C35 S10-C36 S10-C37 S10-R01 S10-R02 S10-R03 S10-R04 S10-R05 S10-R06 S10-R07 S10-R08 S10-R09 S10-R10 S10-R11 S10-R12 S10-I01 S10-I02 S10-I03 S10-I04 S10-I05 S10-I06 S10-I07 S10-I08 S10-I09 S10-I10 S10-I11 S10-I12 S10-I13 S10-D01 S10-D02 S10-D03 S10-D04 S10-D05 S10-D06 S10-D07 S10-D08 S10-D09 S10-D10 S10-X01 S10-X02 S10-X03 S10-X04 S10-X05 S10-X06 S10-X07 S10-X08 S10-X09 S10-X10 S10-X11 S10-X12 S10-X13 S10-X14

**S11** - Camera tampering: other features, time series model and results. S1 uses saved references (CF-042).

*method*: S11-R22

S11-F01 S11-F02 S11-F03 S11-F04 S11-F05 S11-F07 S11-F08 S11-F09 S11-F10 S11-F11 S11-F12 S11-F13 S11-F14 S11-F17 S11-F18 S11-F19 S11-F20 S11-F21 S11-F22 S11-F23 S11-F24 S11-F25 S11-F26 S11-F27 S11-F28 S11-F29 S11-F30 S11-C01 S11-C02 S11-C03 S11-C04 S11-C05 S11-C06 S11-C07 S11-C08 S11-C09 S11-C10 S11-C11 S11-C12 S11-C13 S11-C14 S11-C15 S11-C16 S11-C17 S11-C18 S11-C19 S11-C20 S11-C21 S11-C22 S11-C23 S11-C24 S11-C25 S11-C26 S11-C27 S11-C28 S11-C29 S11-C30 S11-C31 S11-C32 S11-C33 S11-C34 S11-C35 S11-C36 S11-C37 S11-C38 S11-C39 S11-C40 S11-C41 S11-C42 S11-C43 S11-C44 S11-C45 S11-C46 S11-C47 S11-C48 S11-C49 S11-C50 S11-C51 S11-C52 S11-C53 S11-C54 S11-C55 S11-C56 S11-C57 S11-C58 S11-C59 S11-C60 S11-C61 S11-C62 S11-C63 S11-C64 S11-C65 S11-C66 S11-C67 S11-C68 S11-C69 S11-C70 S11-C71 S11-C72 S11-C73 S11-C74 S11-C75 S11-C76 S11-C77 S11-C78 S11-C79 S11-C80 S11-C81 S11-C82 S11-C83 S11-C84 S11-C85 S11-C86 S11-C87 S11-C88 S11-C89 S11-C90 S11-C91 S11-C92 S11-C93 S11-C94 S11-C95 S11-C96 S11-C97 S11-C98 S11-C99 S11-C100 S11-C101 S11-C102 S11-R02 S11-R03 S11-R04 S11-R05 S11-R06 S11-R07 S11-R08 S11-R09 S11-R10 S11-R11 S11-R12 S11-R13 S11-R14 S11-R15 S11-R16 S11-R17 S11-R18 S11-R19 S11-R20 S11-R21 S11-R23 S11-R24 S11-R25 S11-R26 S11-R27 S11-R28 S11-R29 S11-R30 S11-R31 S11-R32 S11-R33 S11-R34 S11-R35 S11-R36 S11-R37 S11-R38 S11-R39 S11-R40 S11-R41 S11-R42 S11-R43 S11-R44 S11-R45 S11-R46 S11-R47 S11-R48 S11-R49 S11-R50 S11-R51 S11-R52 S11-R53 S11-R54 S11-R55 S11-R56 S11-R57 S11-R58 S11-R59 S11-R60 S11-R61 S11-R62 S11-R63 S11-R64 S11-R65 S11-R66 S11-R67 S11-I01 S11-I02 S11-D01 S11-D02 S11-D03 S11-D04 S11-D05 S11-D06 S11-D07 S11-D08 S11-D09 S11-D10 S11-D11 S11-D12 S11-D13 S11-D14 S11-D15 S11-D16 S11-D17 S11-D18 S11-D19 S11-D20 S11-D21 S11-D22 S11-X01 S11-X02 S11-X03 S11-X04 S11-X05 S11-X06 S11-X07 S11-X08 S11-X09 S11-X10 S11-X11 S11-X12 S11-X13 S11-X14 S11-X15 S11-X16 S11-X17 S11-X18 S11-X19 S11-X20 S11-X21 S11-X22 S11-X23 S11-X24 S11-X25 S11-X26 S11-X27 S11-X28 S11-X29

**S12** - RF-DETR: architecture, search, training and results. The model is used as published.

*method*: S12-R30 S12-R44 S12-X06

S12-F01 S12-F02 S12-F03 S12-F04 S12-F05 S12-C01 S12-C02 S12-C03 S12-C04 S12-C05 S12-C06 S12-C07 S12-C08 S12-C09 S12-C10 S12-C11 S12-C12 S12-C13 S12-C14 S12-C15 S12-C16 S12-C17 S12-C18 S12-C19 S12-C20 S12-C21 S12-C22 S12-C23 S12-C24 S12-C25 S12-C26 S12-C27 S12-C28 S12-C29 S12-C30 S12-C31 S12-C32 S12-C33 S12-C34 S12-C35 S12-C36 S12-C37 S12-C38 S12-C39 S12-C40 S12-C41 S12-C42 S12-C43 S12-C44 S12-C45 S12-C46 S12-C47 S12-C48 S12-C49 S12-C50 S12-C51 S12-C52 S12-C53 S12-C54 S12-C55 S12-C56 S12-C57 S12-C58 S12-C59 S12-C60 S12-C61 S12-C62 S12-C63 S12-C64 S12-C65 S12-C66 S12-C67 S12-C68 S12-C69 S12-C70 S12-C71 S12-C72 S12-C73 S12-C74 S12-C75 S12-C76 S12-C77 S12-C78 S12-C79 S12-C80 S12-C81 S12-C82 S12-C83 S12-C84 S12-C85 S12-C86 S12-C87 S12-C88 S12-C89 S12-C90 S12-C91 S12-C92 S12-C93 S12-C94 S12-C95 S12-C96 S12-C97 S12-C98 S12-C99 S12-C100 S12-C101 S12-C102 S12-C103 S12-C104 S12-C105 S12-C106 S12-C107 S12-C108 S12-C109 S12-C110 S12-C111 S12-C112 S12-C113 S12-C114 S12-C115 S12-C116 S12-C117 S12-C118 S12-C119 S12-C120 S12-C121 S12-C122 S12-C123 S12-C124 S12-C125 S12-C126 S12-C127 S12-C128 S12-C129 S12-C130 S12-C131 S12-C132 S12-C133 S12-C134 S12-C135 S12-C136 S12-C137 S12-C138 S12-C139 S12-C140 S12-C141 S12-C142 S12-C143 S12-C144 S12-C145 S12-C146 S12-C147 S12-C148 S12-C149 S12-C150 S12-C151 S12-C152 S12-C153 S12-C154 S12-C155 S12-C156 S12-C157 S12-C158 S12-C159 S12-C160 S12-C161 S12-C162 S12-C163 S12-C164 S12-C165 S12-C166 S12-C167 S12-C168 S12-C169 S12-C170 S12-C171 S12-C172 S12-C173 S12-C174 S12-C175 S12-C176 S12-C177 S12-C178 S12-C179 S12-C180 S12-C181 S12-C182 S12-C183 S12-C184 S12-C185 S12-C186 S12-C187 S12-C188 S12-C189 S12-C190 S12-C191 S12-C192 S12-C193 S12-C194 S12-C195 S12-C196 S12-C197 S12-C198 S12-C199 S12-C200 S12-C201 S12-C202 S12-C203 S12-C204 S12-C205 S12-R01 S12-R02 S12-R03 S12-R04 S12-R05 S12-R06 S12-R07 S12-R08 S12-R09 S12-R10 S12-R11 S12-R12 S12-R13 S12-R14 S12-R15 S12-R16 S12-R17 S12-R18 S12-R19 S12-R20 S12-R21 S12-R22 S12-R23 S12-R24 S12-R25 S12-R26 S12-R27 S12-R28 S12-R29 S12-R31 S12-R32 S12-R33 S12-R34 S12-R35 S12-R36 S12-R37 S12-R38 S12-R39 S12-R40 S12-R41 S12-R42 S12-R43 S12-R45 S12-R46 S12-R47 S12-R48 S12-R49 S12-R50 S12-R51 S12-R52 S12-R53 S12-R54 S12-R55 S12-R56 S12-R57 S12-R58 S12-R59 S12-R60 S12-R61 S12-R62 S12-R63 S12-R64 S12-R65 S12-R66 S12-R67 S12-R68 S12-R69 S12-R70 S12-R71 S12-R72 S12-R73 S12-R74 S12-I01 S12-I02 S12-I03 S12-I04 S12-I05 S12-I06 S12-I07 S12-I08 S12-I09 S12-I10 S12-I11 S12-I12 S12-D01 S12-D02 S12-D03 S12-D04 S12-D05 S12-D06 S12-D07 S12-D08 S12-D09 S12-D10 S12-D11 S12-X01 S12-X02 S12-X03 S12-X04 S12-X05 S12-X07 S12-X08 S12-X09 S12-X10 S12-X11

**S13** - YOLO26: training, other tasks and results. The model is used as published.

*method*: S13-I02

S13-F01 S13-F02 S13-F03 S13-F04 S13-F05 S13-F06 S13-F07 S13-F08 S13-F09 S13-F10 S13-F11 S13-F12 S13-F13 S13-F14 S13-F15 S13-F16 S13-F17 S13-F18 S13-C01 S13-C02 S13-C03 S13-C04 S13-C05 S13-C06 S13-C07 S13-C08 S13-C10 S13-C11 S13-C12 S13-C13 S13-C14 S13-C15 S13-C16 S13-C17 S13-C18 S13-C19 S13-C20 S13-C21 S13-C22 S13-C23 S13-C24 S13-C25 S13-C26 S13-C27 S13-C28 S13-C29 S13-C30 S13-C31 S13-C32 S13-C33 S13-C34 S13-C35 S13-C36 S13-C37 S13-C38 S13-C39 S13-C40 S13-C41 S13-C42 S13-C43 S13-C44 S13-C45 S13-C46 S13-C47 S13-C48 S13-C49 S13-C50 S13-C51 S13-C52 S13-C53 S13-C54 S13-C55 S13-C56 S13-C57 S13-C58 S13-C59 S13-C60 S13-C61 S13-C62 S13-C63 S13-C64 S13-C65 S13-C66 S13-C67 S13-C68 S13-C69 S13-C70 S13-C71 S13-C72 S13-C73 S13-C74 S13-C75 S13-C76 S13-C77 S13-C78 S13-C79 S13-C80 S13-C81 S13-C82 S13-C83 S13-C84 S13-C85 S13-C86 S13-C87 S13-C88 S13-C89 S13-C90 S13-C91 S13-C92 S13-C93 S13-C94 S13-C95 S13-C96 S13-C97 S13-C98 S13-C99 S13-C100 S13-C101 S13-C102 S13-C103 S13-C104 S13-C105 S13-C106 S13-C107 S13-C108 S13-C109 S13-C110 S13-C111 S13-C112 S13-C113 S13-C114 S13-C115 S13-C116 S13-C117 S13-C118 S13-C119 S13-C120 S13-C121 S13-C122 S13-C123 S13-C124 S13-C125 S13-C126 S13-C127 S13-C128 S13-C129 S13-C130 S13-C131 S13-C132 S13-C133 S13-C134 S13-C135 S13-C136 S13-C137 S13-C138 S13-C139 S13-C140 S13-C141 S13-C142 S13-C143 S13-C144 S13-C145 S13-C146 S13-C147 S13-C148 S13-C149 S13-C150 S13-C151 S13-C152 S13-C153 S13-C154 S13-C155 S13-C156 S13-C157 S13-C158 S13-C159 S13-C160 S13-C161 S13-C162 S13-C163 S13-C164 S13-C165 S13-C166 S13-C167 S13-C168 S13-C169 S13-C170 S13-C171 S13-C172 S13-C173 S13-C174 S13-C175 S13-C176 S13-C177 S13-C178 S13-C179 S13-C180 S13-C181 S13-R01 S13-R03 S13-R05 S13-R06 S13-R07 S13-R08 S13-R09 S13-R10 S13-R11 S13-R12 S13-R13 S13-R14 S13-R15 S13-R16 S13-R17 S13-R18 S13-R19 S13-R20 S13-R21 S13-R22 S13-R23 S13-R24 S13-R25 S13-R26 S13-R27 S13-R28 S13-R29 S13-R30 S13-R31 S13-R32 S13-R33 S13-R34 S13-R35 S13-I01 S13-I03 S13-I04 S13-I05 S13-I06 S13-I07 S13-I08 S13-I11 S13-I12 S13-I13 S13-I14 S13-I15 S13-I16 S13-I17 S13-I18 S13-I19 S13-I20 S13-I21 S13-I22 S13-I23 S13-I24 S13-I25 S13-I27 S13-D01 S13-D02 S13-D03 S13-D04 S13-D05 S13-D06 S13-D07 S13-D08 S13-D09 S13-D10 S13-D11 S13-D12 S13-D13 S13-D14 S13-X01 S13-X02 S13-X03 S13-X04 S13-X06 S13-X07 S13-X08 S13-X09 S13-X10 S13-X11 S13-X12 S13-X13

**S14** - Raft: etcd does the voting; the project writes no voting code (S1-X19).

*method*: S14-R58

S14-F01 S14-F02 S14-F03 S14-C01 S14-C02 S14-C03 S14-C04 S14-C05 S14-C06 S14-C07 S14-C08 S14-C09 S14-C10 S14-C11 S14-C12 S14-C13 S14-C14 S14-C15 S14-C16 S14-C17 S14-C18 S14-C19 S14-C20 S14-R01 S14-R02 S14-R03 S14-R04 S14-R05 S14-R06 S14-R07 S14-R08 S14-R09 S14-R10 S14-R11 S14-R12 S14-R13 S14-R14 S14-R15 S14-R16 S14-R17 S14-R18 S14-R19 S14-R20 S14-R21 S14-R22 S14-R23 S14-R24 S14-R25 S14-R26 S14-R27 S14-R28 S14-R29 S14-R30 S14-R31 S14-R32 S14-R33 S14-R34 S14-R35 S14-R36 S14-R37 S14-R38 S14-R39 S14-R40 S14-R41 S14-R42 S14-R43 S14-R44 S14-R45 S14-R46 S14-R47 S14-R48 S14-R49 S14-R50 S14-R51 S14-R52 S14-R53 S14-R54 S14-R55 S14-R56 S14-R57 S14-R59 S14-R60 S14-R61 S14-R62 S14-R63 S14-R64 S14-R65 S14-R66 S14-R67 S14-R68 S14-R69 S14-R70 S14-R71 S14-R72 S14-R73 S14-R74 S14-R75 S14-R76 S14-R77 S14-R78 S14-R79 S14-R80 S14-R81 S14-R82 S14-R83 S14-R84 S14-R85 S14-R86 S14-R87 S14-R88 S14-R89 S14-R90 S14-R91 S14-R92 S14-R93 S14-R94 S14-R95 S14-R96 S14-R97 S14-R98 S14-R99 S14-R100 S14-R101 S14-R102 S14-R103 S14-R104 S14-R105 S14-R106 S14-R107 S14-R108 S14-R109 S14-R110 S14-R111 S14-R112 S14-R113 S14-R114 S14-R115 S14-R116 S14-R117 S14-R118 S14-R119 S14-I01 S14-I02 S14-I03 S14-I04 S14-I05 S14-I06 S14-I07 S14-I08 S14-I09 S14-I10 S14-I11 S14-I12 S14-I13 S14-I14 S14-I15 S14-I16 S14-I17 S14-I18 S14-I19 S14-I20 S14-I21 S14-I22 S14-I23 S14-I24 S14-I25 S14-I26 S14-I27 S14-I28 S14-I29 S14-I30 S14-I31 S14-I32 S14-I33 S14-I34 S14-I35 S14-I36 S14-I37 S14-I38 S14-I39 S14-I40 S14-I41 S14-I42 S14-I43 S14-I44 S14-I45 S14-I46 S14-I47 S14-I48 S14-I49 S14-I50 S14-I51 S14-I52 S14-I53 S14-I54 S14-I55 S14-I56 S14-D01 S14-D02 S14-D03 S14-D04 S14-D05 S14-D06 S14-D07 S14-D08 S14-D09 S14-D10 S14-D11 S14-D12 S14-D13 S14-D14 S14-D15 S14-D16 S14-X01 S14-X02 S14-X03 S14-X04 S14-X05 S14-X06 S14-X07 S14-X08 S14-X09 S14-X10 S14-X11 S14-X12 S14-X13 S14-X14 S14-X15 S14-X16 S14-X17 S14-X18 S14-X19 S14-X20 S14-X21 S14-X22 S14-X23 S14-X24 S14-X25 S14-X26 S14-X27

**S15** - Chameleon: automatic change of model and image size. In S1 the user selects these (CF-047).

S15-F01 S15-F02 S15-F03 S15-F04 S15-F05 S15-F06 S15-F07 S15-F08 S15-F09 S15-F10 S15-F11 S15-F12 S15-F13 S15-F14 S15-F15 S15-C01 S15-C02 S15-C03 S15-C04 S15-C05 S15-C06 S15-C07 S15-C08 S15-C09 S15-C10 S15-C11 S15-C12 S15-C13 S15-C14 S15-C15 S15-C16 S15-C17 S15-C18 S15-C19 S15-C20 S15-C21 S15-C22 S15-C23 S15-C24 S15-C25 S15-C26 S15-C27 S15-C28 S15-C29 S15-C30 S15-C31 S15-C32 S15-C33 S15-C34 S15-C35 S15-C36 S15-C37 S15-C38 S15-C39 S15-C40 S15-C41 S15-C42 S15-C43 S15-C44 S15-C45 S15-C46 S15-C47 S15-C48 S15-C49 S15-C50 S15-C51 S15-C52 S15-C53 S15-C54 S15-C55 S15-C56 S15-C57 S15-C58 S15-C59 S15-C60 S15-C61 S15-C62 S15-C63 S15-C64 S15-C65 S15-C66 S15-C67 S15-R01 S15-R02 S15-R03 S15-R04 S15-R05 S15-R06 S15-R07 S15-R08 S15-R09 S15-R10 S15-R11 S15-R12 S15-R13 S15-R14 S15-R15 S15-R16 S15-R17 S15-R18 S15-R19 S15-R20 S15-R21 S15-R22 S15-R23 S15-R24 S15-R25 S15-R26 S15-R27 S15-R28 S15-R29 S15-R30 S15-R31 S15-R32 S15-R33 S15-R34 S15-R35 S15-R36 S15-R37 S15-R38 S15-R39 S15-R40 S15-R41 S15-R42 S15-R43 S15-R44 S15-R45 S15-R46 S15-R47 S15-R48 S15-R49 S15-R50 S15-R51 S15-R52 S15-R53 S15-R54 S15-R55 S15-R56 S15-R57 S15-R58 S15-I01 S15-I02 S15-I03 S15-I04 S15-I05 S15-I06 S15-I07 S15-D01 S15-D02 S15-D03 S15-D04 S15-D05 S15-D06 S15-D07 S15-D08 S15-D09 S15-D10 S15-D11 S15-D12 S15-D13 S15-D14 S15-D15 S15-D16 S15-D17 S15-D18 S15-D19 S15-D20 S15-D21 S15-D22 S15-D23 S15-D24 S15-D25 S15-X01 S15-X02 S15-X03 S15-X04 S15-X05 S15-X06 S15-X07 S15-X08 S15-X09 S15-X10 S15-X11 S15-X12

**S16** - Nexus: packing for the fewest GPUs, lazy and early drop, query plans. S1 has other rules (CF-043 to CF-046).

S16-F01 S16-F02 S16-F03 S16-F04 S16-F05 S16-F06 S16-F07 S16-F08 S16-F09 S16-F10 S16-F11 S16-F12 S16-F13 S16-F14 S16-F15 S16-F16 S16-F17 S16-F18 S16-F19 S16-F20 S16-F21 S16-F22 S16-F23 S16-F24 S16-F25 S16-F26 S16-F27 S16-F28 S16-F29 S16-F30 S16-F31 S16-F32 S16-F33 S16-F34 S16-F35 S16-C01 S16-C02 S16-C03 S16-C04 S16-C05 S16-C06 S16-C07 S16-C08 S16-C09 S16-C10 S16-C11 S16-C12 S16-C13 S16-C14 S16-C15 S16-C16 S16-C17 S16-C18 S16-C19 S16-C20 S16-C21 S16-C22 S16-C23 S16-C24 S16-C25 S16-C26 S16-C27 S16-C28 S16-C29 S16-C30 S16-C31 S16-C32 S16-C33 S16-C34 S16-C35 S16-C36 S16-C37 S16-C38 S16-C39 S16-C40 S16-C41 S16-C42 S16-C43 S16-C44 S16-C45 S16-C46 S16-C47 S16-C48 S16-C49 S16-C50 S16-C51 S16-C52 S16-C53 S16-C54 S16-C55 S16-C56 S16-C57 S16-C58 S16-C59 S16-C60 S16-C61 S16-C62 S16-C63 S16-C64 S16-C65 S16-C66 S16-R01 S16-R02 S16-R03 S16-R04 S16-R05 S16-R06 S16-R07 S16-R08 S16-R09 S16-R10 S16-R11 S16-R12 S16-R13 S16-R14 S16-R15 S16-R16 S16-R17 S16-R18 S16-R19 S16-R20 S16-R21 S16-R22 S16-R23 S16-R24 S16-R25 S16-R26 S16-R27 S16-R28 S16-R29 S16-R30 S16-R31 S16-R32 S16-R33 S16-R34 S16-R35 S16-R36 S16-R37 S16-R38 S16-R39 S16-R40 S16-R41 S16-R42 S16-R43 S16-R44 S16-R45 S16-R46 S16-R47 S16-R48 S16-R49 S16-R50 S16-R51 S16-R52 S16-R53 S16-R54 S16-R55 S16-R56 S16-R57 S16-R58 S16-R59 S16-R60 S16-R61 S16-R62 S16-R63 S16-R64 S16-R65 S16-R66 S16-R67 S16-R68 S16-R69 S16-I01 S16-I02 S16-I03 S16-I04 S16-I05 S16-I06 S16-I07 S16-I08 S16-I09 S16-I10 S16-I11 S16-I12 S16-I13 S16-I14 S16-I15 S16-I16 S16-I17 S16-I18 S16-I19 S16-I20 S16-I21 S16-I22 S16-I23 S16-I24 S16-I25 S16-I26 S16-I27 S16-I28 S16-I29 S16-I30 S16-I31 S16-D01 S16-D02 S16-D03 S16-D04 S16-D05 S16-D06 S16-D07 S16-D08 S16-D09 S16-D10 S16-D11 S16-D12 S16-D13 S16-D14 S16-D15 S16-D16 S16-D17 S16-D18 S16-D19 S16-D20 S16-D21 S16-D22 S16-D23 S16-D24 S16-D25 S16-D26 S16-D27 S16-D28 S16-D29 S16-D30 S16-D31 S16-D32 S16-X01 S16-X02 S16-X03 S16-X04 S16-X05 S16-X06 S16-X07 S16-X08 S16-X09 S16-X10 S16-X11 S16-X12 S16-X13 S16-X14 S16-X15 S16-X16 S16-X17 S16-X18 S16-X19 S16-X20 S16-X21 S16-X22 S16-X23 S16-X24

**S17** - Ekya: training on the serving device. In S1 training is separate and approved by the user (CF-048, CF-049).

S17-F01 S17-F02 S17-F03 S17-F04 S17-F05 S17-F06 S17-C01 S17-C02 S17-C03 S17-C04 S17-C05 S17-C06 S17-C07 S17-C08 S17-C09 S17-C10 S17-C11 S17-C12 S17-C13 S17-C14 S17-C15 S17-C16 S17-C17 S17-C18 S17-C19 S17-C20 S17-C21 S17-C22 S17-C23 S17-C24 S17-C25 S17-C26 S17-C27 S17-C28 S17-C29 S17-C30 S17-C31 S17-C32 S17-C33 S17-C34 S17-C35 S17-C36 S17-C37 S17-C38 S17-C39 S17-C40 S17-C41 S17-C42 S17-C43 S17-C44 S17-C45 S17-C46 S17-C47 S17-C48 S17-C49 S17-C50 S17-C51 S17-C52 S17-C53 S17-C54 S17-C55 S17-C56 S17-C57 S17-C58 S17-C59 S17-C60 S17-C61 S17-C62 S17-C63 S17-C64 S17-C65 S17-C66 S17-C67 S17-C68 S17-C69 S17-C70 S17-C71 S17-C72 S17-C73 S17-C74 S17-C75 S17-C76 S17-C77 S17-R01 S17-R02 S17-R03 S17-R04 S17-R05 S17-R06 S17-R07 S17-R08 S17-R09 S17-R10 S17-R11 S17-R12 S17-R13 S17-R14 S17-R15 S17-R16 S17-R17 S17-R18 S17-R19 S17-R20 S17-R21 S17-R22 S17-R23 S17-R24 S17-R25 S17-R26 S17-R27 S17-R28 S17-R29 S17-R30 S17-R31 S17-R32 S17-R33 S17-R34 S17-R35 S17-R36 S17-R37 S17-R38 S17-R39 S17-R40 S17-R41 S17-R42 S17-R43 S17-R44 S17-R45 S17-R46 S17-R47 S17-R48 S17-R49 S17-R50 S17-R51 S17-R52 S17-R53 S17-R54 S17-R55 S17-R56 S17-R57 S17-R58 S17-R59 S17-R60 S17-R61 S17-R62 S17-R63 S17-R64 S17-R65 S17-R66 S17-R67 S17-R68 S17-R69 S17-R70 S17-R71 S17-R72 S17-R73 S17-I01 S17-I02 S17-I03 S17-I04 S17-I05 S17-I06 S17-I07 S17-I08 S17-I09 S17-I10 S17-I11 S17-I12 S17-I13 S17-I14 S17-I15 S17-I16 S17-I17 S17-I18 S17-I19 S17-I20 S17-I21 S17-D01 S17-D02 S17-D03 S17-D04 S17-D05 S17-D06 S17-D07 S17-D08 S17-D09 S17-D10 S17-D11 S17-D12 S17-D13 S17-D14 S17-D15 S17-D16 S17-D17 S17-D18 S17-D19 S17-D20 S17-D21 S17-D22 S17-D23 S17-D24 S17-D25 S17-D26 S17-D27 S17-X01 S17-X02 S17-X03 S17-X04 S17-X05 S17-X06 S17-X07 S17-X08 S17-X09 S17-X10 S17-X11 S17-X12 S17-X13 S17-X14 S17-X15 S17-X16 S17-X17 S17-X18 S17-X19 S17-X20 S17-X21 S17-X22 S17-X23 S17-X24 S17-X25 S17-X26 S17-X27 S17-X28 S17-X29
