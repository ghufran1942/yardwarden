# video-to-alert-pipeline

The 24 steps from camera to alert, time targets, frame rates, faster processing. Locators: `sources/<ID>.md`.

## Steps 1-24
- S1-R186: Connect: the stream service gets the low-resolution and high-resolution streams from the camera, and gives each frame a time.
- S1-C42: Record: the recorder writes the high-resolution stream to disk, and keeps the last 10 seconds in memory, so each clip starts before the event.
- S1-R187: Decode: the motion service turns the low-resolution stream into frames, and drops old frames if it is late.
- S1-R188: Mask: the motion service hides the privacy areas before any analysis.
- S1-R189: Find motion: the motion service compares frames and ignores small changes and full-image light changes; it saves the motion level for the timeline.
- S1-R190: Cut out: the motion service keeps only the area with motion, and the areas around people that it already tracks.
- S1-R191: Set the rate: the full rate near a door, fence, or window, and a lower rate elsewhere.
- S1-R192: Group: the detection service puts frames from many cameras into one group, and the load balancer selects the accelerator.
- S1-R193: Detect: the model that the user picked finds people and other objects.
- S1-R194: Filter: the detection service removes results with a low score or an impossible size for that part of the image.
- S1-R195: Track: the event engine gives each person an ID and keeps the path, the speed, and the direction.
- S1-R196: Locate: the event engine uses the position of the feet to find the zone.
- S1-R197: Check the rules: the event engine compares the path and the time with the approach, fence, and window rules.
- S1-R198: Check the head: for a person near a window, a pose model finds if the head is turned to the window.
- S1-R199: Save the event: when a rule is true, the engine saves the event to disk with its reason, before any other step.
- S1-C43: Join: the engine adds the event to an open event if the same person was seen in the last 30 seconds, or on another camera.
- S1-R200: Add details: the enrichment service looks for a known face or a license plate on the best frame.
- S1-R201: Set the level: the alert service uses the event, the mode, the known face, and the learned routine.
- S1-R202: Check again: if the user turned it on, a vision-language model looks at the image; an urgent alert does not wait for this step.
- S1-R203: Send: the alert service sends the snapshot and the reason; the clip follows when it is ready.
- S1-R204: Respond: lights, a siren, or recorded speech start, if the user permits it for this level.
- S1-R205: Follow up: if the alert is not delivered, the service uses the second path; if the level rises, it updates the same alert.
- S1-C44: Close: the event ends when the person leaves and does not return in 30 seconds; the recorder keeps the full clip.
- S1-R206: Learn: the user marks the alert as correct or false; the image goes to the training set.
- S1-C45: Steps 17 and 19 can add time, so an alert does not wait more than 1 second for them; if they finish later, the platform updates the alert.
- S1-C46: Time target, Camera to frame (steps 1 to 4): 0.5 seconds.
- S1-C47: Time target, Frame to track (steps 5 to 12): 0.3 seconds.
- S1-C48: Time target, Rule time (steps 13 and 14): set by the rule, such as 1.5 seconds for approach.
- S1-C49: Time target, Rule to alert (steps 15 to 20): less than 2 seconds, as in Q3.

## Frame rates
- S1-R207: Detection and viewing use separate paths, so a slow model never makes the live video slow.
- S1-C50: Path Detection: low resolution stream; 15 frames per second by default, and 1 to 30 as a user setting.
- S1-I41: Path Live view: high resolution stream; full camera rate, such as 30 or 60.
- S1-I42: Path Recording: high resolution stream; full camera rate.
- S1-C51: The user sets the camera's low-resolution stream to 15 frames per second if the camera permits it; this uses the least compute.
- S1-R208: If the camera sends more frames, the platform skips frames before detection; it must still decode them.
- S1-R209: If the model falls behind, the platform drops old frames and uses the newest one; a queue of old frames would delay alerts.
- S1-I43: Each detection has the time of its frame; the live view uses this time to draw boxes in the correct place on the faster video.
- S1-R210: The intrusion rules measure seconds, not frames, so they work the same at each rate.
- S1-F01: highest detection load = number of cameras x detection rate; highest detection load in detections per second, detection rate in frames per second; example: at 15 frames per second, 16 cameras with motion at the same time need 240 detections per second.
- S1-R325: Motion detection keeps the normal load much lower.
- S1-R330: The user changes the detection rate in the camera settings.
- S1-R211: One default detection rate applies to all cameras, and each camera can have its own value.
- S1-R212: Before the user saves the detection rate, the page shows the expected load on the detection device, and warns if the load is too high.
- S1-R213: A detection rate change starts immediately; live view and recording do not stop.
- S1-R214: The page shows the rate that the user set and the rate that the device reaches, so an overload is easy to see.
- S1-X26: The detection rate cannot be higher than the rate of the camera stream; the page tells the user when the camera must change first.

## Faster image processing
- S1-R215: Detect only the area with motion: the motion service cuts out the area with motion, and the model gets only this part.
- S1-C52: A person who stands still stays in the detection area until the track ends; a full frame is checked every 5 seconds.
- S1-C53: Automatic rate: 5 frames per second when nothing is near a zone, and the full rate near a door, fence, or window; the rate that the user set is the maximum; the user can turn this off.
- S1-C54: Frames from many cameras together: the detection service gives the model a group of frames in one step, and waits 10 milliseconds at most, so alerts are not late.
- S1-R216: Best frame only: face and license plate recognition run on the sharpest and largest image of each track; if a much better image arrives later, recognition runs one more time.
- S1-D07: Best frame: the sharpest and largest image of each track.
- S1-R217: The device keeps each frame in memory from decode to detection; on a GPU, the frame stays in GPU memory where the adapter permits it.

## Requirements
- S1-R10: F2: Use a low-resolution stream at 15 frames per second for detection, and a separate high-resolution stream at the full camera frame rate for live view and recording.
- S1-R24: F16: Let the user change the detection frame rate in the web interface, for all cameras or for each camera, with no restart.
- S1-R32: F24: Detect only the area with motion, change the detection rate automatically, and process frames from many cameras together.
- S1-R33: F25: Run face and license plate recognition only on the best frame of each person or vehicle.
- S1-C02: Q3 Alert delay: 95% of alerts leave the hub less than 2 seconds after the rule becomes true.
- S1-C07: Q12 Frame rates: Detection runs at 15 frames per second by default; live view and recording keep the full camera frame rate, and detection load does not change them.
