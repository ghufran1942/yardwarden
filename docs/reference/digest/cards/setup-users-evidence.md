# setup-users-evidence

Setup wizard, phone app, two-way talk, guest access, evidence export, backup, activity log. Locators: `sources/<ID>.md`.

## Setup
- S1-R40: F32: Guide the first setup: find cameras, test streams, and suggest zones.
- S1-C14: Q21 Setup time: A new user sees the first camera and gets a test alert in less than 10 minutes after installation.
- S1-R255: A user who has no experience with video systems can set up, tune, and use the platform.
- S1-R256: The wizard finds cameras on the network; the user can also type an address.
- S1-R257: The wizard asks for the camera password and tests both streams.
- S1-R258: The wizard shows an image and suggests door, yard, and window zones; the user corrects and accepts them.
- S1-R259: The wizard checks the disk space and recommends a model for the hardware.
- S1-R260: The wizard sends a test alert to the phone.

## Phone web app and two-way talk
- S1-R43: F35: Supply a phone web app with alerts, live view, and playback.
- S1-R46: F38: Let the user talk through a camera that has a speaker, and hear the reply if it has a microphone.
- S1-R269: The web pages work as an app on a phone, with no app store; the app has alerts, live view, playback, modes, and two-way talk.
- S1-X31: Phone alerts need a secure (HTTPS) address; on an iPhone, the user must first add the app to the Home Screen.
- S1-R270: The user holds a button and speaks; the camera plays the voice.
- S1-R271: The user hears the camera's microphone, if it has one and the user turned it on.
- S1-X32: Only one person can talk through a camera at a time.
- S1-X33: The browser permits the microphone only on a secure address.
- S1-R272: The platform does not record the two-way talk conversation by default.
- S1-R273: The wizard tests if the camera supports two-way talk.

## Guest access
- S1-R47: F39: Give a guest access to selected cameras for a limited time.
- S1-R274: The owner makes a guest access with a start time, an end time, and a list of cameras; it stops automatically, and the owner can stop it earlier.
- S1-I57: A guest can see live video of the selected cameras; a guest cannot see other cameras or change settings.
- S1-I58: A guest can get alerts, if the owner permits it; a guest cannot export or delete video.
- S1-I59: A guest can change the mode, if the owner permits it; a guest cannot see old recordings, unless the owner permits it.
- S1-R275: Indoor cameras are not selected by default for guest access.
- S1-R276: The activity log shows what the guest did.

## Evidence export
- S1-R48: F40: Export a clip as evidence, with the time, the camera name, and a check that shows if someone changed it.
- S1-I79: The evidence export is one package with the parts in S1-I60 to S1-I63.
- S1-I60: Evidence package part: the original video, which is not converted.
- S1-I61: Evidence package part: a copy that shows the time and camera name in the image.
- S1-I62: Evidence package part: a text file with the camera, the start and end times, the clock status, and the person who made the export.
- S1-I63: Evidence package part: a digital signature of all files.
- S1-R277: The recorder also makes a digital fingerprint of each video file when it writes the file.
- S1-R278: A check page tells anyone if a file changed after the recording.
- S1-X34: The evidence check does not prove that the camera clock was correct, and a court or an insurance company decides if it accepts the video.

## Backup and activity log
- S1-R44: F36: Back up and restore settings, zones, labels, and models in one encrypted file.
- S1-R45: F37: Keep a log of who viewed, exported, deleted, or changed something.
- S1-R54: Q9 Moving: A user can move settings, labels, and models to a new device with one export file.
- S1-C69: The platform makes a backup each day on a different disk, the NAS, or another device.
- S1-I64: The backup file contains settings, users, zones, labels, and models, but no recordings.
- S1-R281: The backup is encrypted with a password that only the user knows; if the user loses this password, nobody can open the backup.
- S1-R282: A test button checks that the backup file can be restored.
- S1-I65: The activity log shows the person, the time, the device, and the action.
- S1-R283: The activity log covers sign-ins, live view, playback, exports, deletions, guest access, and changes to settings.
- S1-X37: Users can read the activity log but not change it.
- S1-C70: The platform keeps the activity log for one year.

## Tests
- S1-C76: User tests: watch 5 new users do the setup without help; check Q21, and correct each step where a user stops.
- S1-R304: Access and evidence tests: try to use guest access after its end time, and change one byte in an exported clip; check that both fail.
