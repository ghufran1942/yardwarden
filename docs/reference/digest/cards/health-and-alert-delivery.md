# health-and-alert-delivery

Output checks, camera checks, alert delivery, outside watch, disk warnings. Locators: `sources/<ID>.md`.

## Requirements
- S1-C02: Q3 Alert delay: 95% of alerts leave the hub less than 2 seconds after the rule becomes true.
- S1-C04: Q5 Camera recovery: Reconnect less than 30 seconds after the camera returns, and show the gap on the timeline.
- S1-C09: Q15 Service failure: A stopped service restarts in less than 10 seconds, and the other services continue.
- S1-C12: Q18 Output checks: In less than 15 seconds, the platform finds a stream, recorder, or detection service that runs but gives no output.
- S1-R34: F26: Save each event to disk before the alert is sent, and send alerts on two paths.
- S1-R35: F27: Warn the user when a camera is covered, moved, out of focus, or offline.
- S1-R36: F28: Let a system outside the home warn the user when the full platform stops.
- S1-R73: Feature: two alert paths, and a watch from outside the home.

## Output checks and camera problems
- S1-R155: A service can run and still do nothing; the platform checks what each service produces, and restarts a service that fails the check.
- S1-C36: Output check, Stream service: the newest frame is less than 5 seconds old.
- S1-R156: Output check, Recorder: the current file grows.
- S1-C37: Output check, Detection service: a stored test image gives the correct result every 10 seconds.
- S1-R157: Output check, Event engine: a test track produces a test event.
- S1-C38: Output check, Alert service: a test alert reaches each path one time each day.
- S1-R158: The platform compares each camera with a saved reference image and warns if the image is dark or covered, out of focus, or shows a different view.
- S1-R159: The platform uses separate reference images for day and night.
- S1-R160: If a camera moved, its zones are wrong, so the warning asks the user to check them.

## Alert delivery and outside watch
- S1-R167: The event engine saves each event to disk before it tells the alert service.
- S1-R168: The alert service keeps the event in its list until the alert is delivered; a restart does not lose it.
- S1-R169: An urgent alert goes out on two paths at the same time, such as phone push and email.
- S1-R170: Other (not urgent) alerts use the second path only if the first one fails.
- S1-R171: If the internet is off, a local path such as a siren or a light still works.
- S1-C41: The platform sends a short signal to a service outside the home every minute; if the signal stops for 5 minutes, the outside service warns the user.
- S1-R326: The outside watch finds failures of power, internet, or the full cluster.
- S1-X18: The outside signal contains no video and no camera names.
- S1-R172: The user must turn the outside watch on.
- S1-R107: Alert service: copies One; if it stops, alerts wait, and are marked as late when it returns.
- S1-C45: Steps 17 and 19 can add time, so an alert does not wait more than 1 second for them; if they finish later, the platform updates the alert.
- S1-R205: Follow up: if the alert is not delivered, the service uses the second path; if the level rises, it updates the same alert.
- S1-R302: Health tests: freeze a service, cover a camera, set a wrong clock, and cut the internet; check that the user gets the correct warning.

## Disk warnings
- S1-R163: The disk is too small for the retention time: the platform shows how many days fit, and warns before the user saves the setting.
- S1-R164: The disk fills faster than usual: the platform warns the user while there is still free space.
- S1-R165: The disk shows early signs of failure: the platform reads the disk's own health data every day, and warns the user.
- S1-R166: The disk gives write errors or becomes read-only: the platform changes to another disk, the NAS, or another device, and sends an urgent alert.
- S1-X16: The disk or NAS is not connected: the platform does not write to the empty folder, because this would fill the system disk.

## Helper: camera tampering terms
- S11-D03: Covered tampering: the view of the camera is blocked, which results in an occluded image; causes include an intentional block, accumulation of dust on the lens, and partial occlusion from foliage growing in front of the camera.
- S11-D04: Defocussed tampering: the lens of the camera is not focused correctly, which results in a blurred video; causes include an intentional focus change and day/night autofocus cameras that fail to focus when switching between modes.
- S11-D05: Moved tampering: the viewing direction of the camera is altered, intentionally or naturally due to strong winds.
- S11-D06: Unified tampering detection: one algorithm detects the three types of tampering simultaneously; it has low complexity but cannot classify the tampering type.
- S11-D07: Independent tamper detection: one algorithm for each tampering type, which may share common preprocessing and training stages; the choice between unified and independent is driven by the application and the computational resources available.
- S11-F01: R = D(T(I_t), F(I_r)); R = residual; D = distance metric; T = feature extraction step; I_t = test image; F = reference model that predicts the reference features of normal operation; I_r = reference images that represent normal operating conditions
- S11-R02: The reference images (I_r) are often gradually replaced with test images (I_t) to enable an online learning system, for example to let the reference model adapt to naturally occurring illumination changes.
- S11-R22: Selectivity: only frames identified as normal are included in the reference model, to avoid drift; the performance is then contingent on the ability of the system to detect tampering.
- S11-X07: If images in the immediate past are tampered, a temporal-constancy reference model accumulates their features, drifts, fails to detect tampering, and falsely identifies normal frames as tampered.
- S11-X08: A thresholding mechanism has limitations and often requires parameter tuning to choose an appropriate threshold; a non-linear decision making capability may cope better with the complexity of observations from surveillance cameras.
