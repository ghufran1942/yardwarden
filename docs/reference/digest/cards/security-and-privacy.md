# security-and-privacy

Sign-in, passwords, tokens, network exposure, masks, privacy defaults, data retention. Locators: `sources/<ID>.md`.

## Data
- S1-X38: Video stays on the user's network unless the user sends it out.
- S1-I66: Settings, zones, users, jobs: storage SQLite; default retention Until deleted.
- S1-C71: Events and tracks: storage SQLite; default retention 90 days.
- S1-C72: Continuous recording: storage Disk or NAS; default retention 15 days, and 1 to 365 days as a user setting.
- S1-C73: Event clips and snapshots: storage Disk or NAS; default retention 30 days.
- S1-I67: Training images and labels: storage Disk, COCO format; default retention Until deleted.
- S1-C74: Models: storage Disk, ONNX, with version and test results; default retention Current and last 3.

## Security
- S1-R284: Every user signs in; a viewer cannot change settings.
- S1-X39: Camera passwords are encrypted and never appear in logs or video exports; a backup contains them only in encrypted form.
- S1-R285: Each worker has its own token, which the user can cancel.
- S1-X40: The platform does not accept uploaded .pt files, because they can run harmful code; it accepts ONNX.
- S1-X41: Remote access uses a VPN or a secure proxy; the platform opens no port to the internet.

## Privacy
- S1-R286: Privacy masks hide neighbors' property before detection and recording.
- S1-R287: Audio recording and face recognition are off by default.
- S1-X42: An outside AI service receives images only if the user turns it on for a camera.
- S1-R288: The user can delete all images of an event, including its training copies.
- S1-R289: The user must check local laws on video, audio, and face data.
- S1-R188: Mask: the motion service hides the privacy areas before any analysis.
- S1-X28: Motion inside a privacy mask does not count.
- S1-X04: Out of scope for now: identification of strangers by face.
- S1-X18: The outside signal contains no video and no camera names.
- S1-X29: A known face can lower the level of an approach event only; it never lowers fence crossing or peeking, because face recognition can be wrong.
- S1-X33: The browser permits the microphone only on a secure address.
- S1-X31: Phone alerts need a secure (HTTPS) address; on an iPhone, the user must first add the app to the Home Screen.

## Accounts, backup, log
- S1-I57: A guest can see live video of the selected cameras; a guest cannot see other cameras or change settings.
- S1-I58: A guest can get alerts, if the owner permits it; a guest cannot export or delete video.
- S1-I59: A guest can change the mode, if the owner permits it; a guest cannot see old recordings, unless the owner permits it.
- S1-I64: The backup file contains settings, users, zones, labels, and models, but no recordings.
- S1-R281: The backup is encrypted with a password that only the user knows; if the user loses this password, nobody can open the backup.
- S1-R282: A test button checks that the backup file can be restored.
- S1-I65: The activity log shows the person, the time, the device, and the action.
- S1-R283: The activity log covers sign-ins, live view, playback, exports, deletions, guest access, and changes to settings.
- S1-X37: Users can read the activity log but not change it.

## Helper: misuse and bias limits of face and image-text models
- S7-X18: Benchmark accuracy is only one approximation of algorithmic fairness; higher accuracy and lower disparities on sub-groups do not mean lower disparities in impact
- S7-X21: Class design and threshold values alter the labels a model outputs and can heighten or lower certain kinds of harm
- S7-X35: CelebA identity recognition of 'in the wild' 8k celebrity images (59.2% top-1 of 100 classes, 43.3% of 1k classes) is "not competitive when compared to production level models such as Google's Celebrity Recognition"
- S7-R39: CLIP's performance and fitness for purpose need to be evaluated, and its broader impacts analyzed in context
- S7-R40: CLIP and models like it need to be analyzed in relation to their specific deployments to understand how bias manifests and identify potential interventions
- S7-R44: Before deploying multimodal models, people will need to carefully study them for behaviors in a given context and domain
- S7-X34: The CelebA dataset is more representative of faces with lighter skin tones, and race, gender, age, etc. could not be controlled for
- S4-X02: The face region is unreliable for re-ID due to the low resolution of surveillance images.
