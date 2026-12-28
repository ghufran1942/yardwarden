# recording-and-storage

Recorder, rolling window, storage sizes, NAS, disk protection, data retention. Locators: `sources/<ID>.md`.

## Requirements
- S1-R21: F13: Record video, show it on a timeline, delete old video automatically, and keep saved events.
- S1-R29: F21: Save recordings on a NAS as an option, so that every device can read them.
- S1-R38: F30: Protect the disks: keep free space, warn before a disk fails or fills, and continue on another disk after a failure.
- S1-R39: F31: Record in a rolling window that the user sets for each camera, such as the last 15 days.
- S1-R57: Q20 Full disk: A full recording disk never stops recording, the database, or alerts.
- S1-R55: Q11 Overload: Recording continues, detection slows down, and the user gets a warning.
- S1-C07: Q12 Frame rates: Detection runs at 15 frames per second by default; live view and recording keep the full camera frame rate, and detection load does not change them.
- S1-C08: Q14 Playback: Video starts less than 1 second after the user selects a time.

## Video group and recorder
- S1-X08: The video group uses two proven open-source programs (go2rtc, FFmpeg), so the project does not write its own stream or codec code.
- S1-R114: go2rtc (MIT license) connects to each camera and shares the stream with the other parts and the browser.
- S1-I69: Link "go2rtc": https://pkg.go.dev/github.com/AlexxIT/go2rtc ; supports: "go2rtc (MIT license) connects to each camera and shares the stream with the other parts and the browser."
- S1-R115: FFmpeg writes the high-resolution stream to disk in short files; it copies the video and does not encode it again, which keeps the CPU load low.
- S1-R116: The decode adapter turns the low-resolution stream into frames for motion and person detection.
- S1-R117: The hub keeps an index of the files; the timeline, clips, and retention use this index.
- S1-R118: Recording does not depend on detection: if the model stops, the cameras still record.
- S1-R186: Connect: the stream service gets the low-resolution and high-resolution streams from the camera, and gives each frame a time.
- S1-C42: Record: the recorder writes the high-resolution stream to disk, and keeps the last 10 seconds in memory, so each clip starts before the event.
- S1-I42: Path Recording: high resolution stream; full camera rate.
- S1-R100: Recorder: copies Many; if it stops, its cameras do not record, but alerts continue.

## Rolling recording
- S1-R119: The recorder keeps the newest days of video and deletes the oldest automatically; with a window of 15 days, day 16 replaces day 1.
- S1-I09: Setting for each camera "Recording mode": options Continuous, only motion, only events, or off; default Continuous.
- S1-C16: Setting for each camera "Rolling window": 1 to 365 days; default 15 days.
- S1-I10: Setting for each camera "Full quality": options All days, or only the newest days; default All days.
- S1-R120: If the user keeps full quality for only the newest days, the older days stay in low resolution.
- S1-R121: The recorder saves both streams from the start, so it does not convert video later.
- S1-X09: The rolling window does not delete events that the user saved; event clips have their own retention time.
- S1-C17: Storage figures assume 15 days of continuous recording, with 4 Mbps for full quality and 0.5 Mbps for low resolution.
- S1-C18: 1 camera: full quality for 15 days = 0.65 TB; full quality for 3 days, low resolution for 15 = 0.21 TB.
- S1-C19: 4 cameras: full quality for 15 days = 2.6 TB; full quality for 3 days, low resolution for 15 = 0.84 TB.
- S1-C20: 16 cameras: full quality for 15 days = 10.4 TB; full quality for 3 days, low resolution for 15 = 3.4 TB.
- S1-R122: Before the user saves the recording setting, the page shows the space that is necessary and the days that fit on the disk.
- S1-R123: If the disk cannot hold the full window, disk protection deletes the oldest video early, and the platform warns the user.
- S1-C71: Events and tracks: storage SQLite; default retention 90 days.
- S1-C72: Continuous recording: storage Disk or NAS; default retention 15 days, and 1 to 365 days as a user setting.
- S1-C73: Event clips and snapshots: storage Disk or NAS; default retention 30 days.
- S1-I66: Settings, zones, users, jobs: storage SQLite; default retention Until deleted.

## Network and disk sizing
- S1-R130: If a recording device stops, another device can continue to record its cameras; the old video stays on the stopped device until it returns, unless the video is on shared storage.
- S1-R131: Small systems use SQLite; large systems and clusters use PostgreSQL, because many devices write events at the same time.
- S1-X52: Disk space and network speed usually set the limit for recording.
- S1-C22: Scaling figures assume 4 Mbps for each camera and the default of 15 days of continuous recording.
- S1-C23: 16 cameras: network load 64 Mbps; disk space for 15 days 10.4 TB.
- S1-C24: 64 cameras: network load 256 Mbps; disk space for 15 days 41.5 TB.
- S1-C25: 128 cameras: network load 512 Mbps; disk space for 15 days 82.9 TB.

## Double recording and NAS
- S1-R145: Even a hot standby leaves a short gap in the recording; for important cameras, the user can turn on double recording, where two devices record the camera at the same time, so there is no gap.
- S1-D05: Double recording: two devices record the camera at the same time, so there is no gap.
- S1-R146: With a NAS, the backup device can play and continue the recordings of the failed device immediately.
- S1-R147: The recorder writes each short file to its local disk first, and then copies it to the NAS.
- S1-R148: If the NAS stops, the recorder keeps the files on the local disk, and copies them when the NAS returns.
- S1-R149: If the main device fails, only the files that it did not copy yet are missing; this is usually the last few seconds.
- S1-I19: Each recording file name includes the camera, the time, and the device, so two devices never write the same file.
- S1-X14: The database stays on the local disks of the hub devices, because a database on a network share can become slow or damaged.
- S1-C34: Copies of event clips: on 2 devices.
- S1-I22: Copies of continuous recording: on 1 device, on the NAS, or on 2 devices with double recording.
- S1-R152: Without a NAS or double recording, the continuous recording of a failed device is not available until the device returns.
- S1-R153: The NAS is also a single device that can fail, so use one with more than one disk.
- S1-I30: Setting "NAS storage": On or off, for each camera; default Off.
- S1-I31: Setting "Double recording": On or off, for each camera; default Off.

## Disk protection
- S1-C39: The platform keeps 10% of each recording disk free.
- S1-R161: When less than the free-space limit is free, the platform deletes video in this order: 1. the oldest continuous recordings; 2. the oldest event clips.
- S1-X15: The platform never deletes an event that the user saved.
- S1-R162: If saved events fill the disk, the platform warns the user and moves new recordings to another disk or device, if there is one.
- S1-R163: The disk is too small for the retention time: the platform shows how many days fit, and warns before the user saves the setting.
- S1-R164: The disk fills faster than usual: the platform warns the user while there is still free space.
- S1-R165: The disk shows early signs of failure: the platform reads the disk's own health data every day, and warns the user.
- S1-R166: The disk gives write errors or becomes read-only: the platform changes to another disk, the NAS, or another device, and sends an urgent alert.
- S1-X16: The disk or NAS is not connected: the platform does not write to the empty folder, because this would fill the system disk.
- S1-X17: The database and the system use a different disk or a fixed reserved space; recordings cannot fill it.
- S1-C40: The user can change the 10% free-space limit, but not set it below 5%.
- S1-R303: Disk tests: fill a disk, make it read-only, and disconnect it during recording; check Q20, and check that no saved event is lost.

## Privacy masks and deletion
- S1-R286: Privacy masks hide neighbors' property before detection and recording.
- S1-R188: Mask: the motion service hides the privacy areas before any analysis.
- S1-R288: The user can delete all images of an event, including its training copies.
- S1-I60: Evidence package part: the original video, which is not converted.
