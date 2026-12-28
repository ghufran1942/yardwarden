# build-and-test-plan

Risks, tests, build order, live test after step 2, quality targets the tests check. Locators: `sources/<ID>.md`.

## Risks
- S1-R290: Risk: too many false alerts; effect: users turn off alerts; response: test on full days of real video, and use the second check to reject weak alerts.
- S1-R291: Risk: peeking is hard to see at night; effect: missed events; response: use a longer time rule when the head is not visible.
- S1-R292: Risk: too many devices to support; effect: slow progress; response: test CPU and NVIDIA first, and mark an adapter as experimental until someone tests it on the real device.
- S1-R293: Risk: the video group takes longer than planned; effect: all later steps are late; response: use go2rtc and FFmpeg, and keep the timeline simple.
- S1-X47: Risk: few training images; effect: the new model is worse; response: never replace a model that does not win the test.
- S1-R294: Risk: all features in one release; effect: long wait, and no public feedback until the end; response: make a private build after each step, and give it to a few testers from step 6.
- S1-R295: Risk: many services; effect: more setup, more tests, and faults that are hard to find; response: use one repository, one version number, one Compose file, and one page that shows the health of all services.
- S1-X48: Risk: two devices become active at the same time; effect: damaged data and double alerts; response: permit an automatic switch only with a majority of votes, and give each event one ID, so that a second alert is rejected.
- S1-X49: Risk: an intruder acts like a normal visitor; effect: a learned routine hides a real approach; response: use routines only for approach events, always record, and send an alert if the person stays longer or leaves the usual path.

## Tests
- S1-R296: Recorded scenes test: friends who agree act out approach, fence crossing, and peeking, by day and by night; each build runs against these clips.
- S1-R297: Normal days test: full days with no intrusion measure false alerts for Q8.
- S1-R298: Device tests: the same clips run on each adapter to check Q3 and Q4.
- S1-C75: Failure tests: stop the camera, network, worker, and accelerator, and check that the rest continues; record for 7 days and look for gaps that have no known cause.
- S1-X50: Clean data split: frames from one clip never appear in both training and test sets.
- S1-R299: Scale tests: simulated RTSP streams test Q10 and Q11, so the project does not need 128 real cameras.
- S1-R300: Cluster tests: remove the power of each device in turn, and cut the network between devices; check Q16, and check that only one hub is active.
- S1-R301: Load tests: start motion on many simulated cameras at the same time; check Q17, and check that no track is lost during a move.
- S1-R302: Health tests: freeze a service, cover a camera, set a wrong clock, and cut the internet; check that the user gets the correct warning.
- S1-R303: Disk tests: fill a disk, make it read-only, and disconnect it during recording; check Q20, and check that no saved event is lost.
- S1-C76: User tests: watch 5 new users do the setup without help; check Q21, and correct each step where a user stops.
- S1-R304: Access and evidence tests: try to use guest access after its end time, and change one byte in an exported clip; check that both fail.

## Build order
- S1-R305: Build the CPU adapter first; it runs everywhere, and it proves that the core has no hidden link to one device.
- S1-R306: Version 1.0 is the only public release in this plan; each step ends with a private build that passes the tests.
- S1-R307: Build step 1: record test clips, write the rules for approach and fence crossing, and build the rule test tool.
- S1-R308: Build step 2: build the stream, motion, and detection services and the event engine, with the CPU adapter and one camera; detect only the area with motion, and check the output of each service.
- S1-R309: Build step 3: build the recorder: live view, recording, timeline, retention, disk protection, and NAS storage.
- S1-R310: Build step 4: add the second model family; this tests the model interface.
- S1-R311: Build step 5: add the NVIDIA adapter, share cameras between two devices, and add the load balancer and frame groups; this tests the hardware interface and scaling.
- S1-R312: Build step 6: add alerts on two paths, modes, the feedback buttons, camera and clock checks, the setup wizard, alert reasons, the phone web app, backup, and the activity log; start tests with a few users.
- S1-R313: Build step 7: add labels, the training worker, model comparison, and rollback.
- S1-R314: Build step 8: add peeking, the other model types, and the Intel and Mac adapters.
- S1-R315: Build step 9: add events across cameras, the second alert check, known people, and other objects.
- S1-R316: Build step 10: add cluster mode, the outside watch, updates one device at a time, automatic response, and Home Assistant.
- S1-R317: Build step 11: add text search, license plates, sound detection, autotracking, event summaries, two-way talk, guest access, evidence export, and the learned routine.
- S1-R318: Build step 12: add the Jetson, AMD, Coral, Hailo, and Rockchip adapters.
- S1-R319: Build step 13: run all tests on all devices, and publish version 1.0.

## Live test after step 2
- S1-X51: If approach and fence crossing do not pass the live test, fix the rules before any other work.
- S1-R329: The rules are not tested yet.
- S1-R320: The live test uses one real camera with a live stream, and it decides if the project continues to step 3.
- S1-C77: Live test "Real events are found": people who agree act out approach and fence crossing, 20 times each, half of them at night; pass = at least 18 of 20 for each event.
- S1-C78: Live test "Normal movement is ignored": people walk past the house 20 times and do not enter; pass = no more than 1 alert.
- S1-C79: Live test "False alerts": the camera runs for 7 days; pass = fewer than 1 each day.
- S1-C80: Live test "Speed": compare the time in the video with the time of the alert; pass = 95% in less than 2 seconds after the rule becomes true.
- S1-C81: Live test "Long operation": the camera runs for 7 days; pass = no growing delay, and no restart by hand.
- S1-R321: Record the live stream during the live test; if a rule fails, the recording lets the developer repeat the same case after each correction.

## Quality targets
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
