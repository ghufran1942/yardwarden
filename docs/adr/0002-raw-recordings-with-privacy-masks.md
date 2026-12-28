# Recordings stay raw, also for cameras with a privacy mask

The requirements document says that privacy masks hide neighbors' property before detection and recording (S1-R286). It also says that the recorder copies the camera video without a new encode (S1-R115). Both cannot hold for a masked camera. Masks apply to detection, and the web pages cover the area. The recording is not changed.

## Considered Options

- Encode the video again for masked cameras: the area is hidden in each copy, but each masked camera needs more compute.
- Use the mask function inside the camera: no compute, but not all cameras have it.

## Consequences

- Recordings, snapshots, alert clips and evidence exports show the masked area.
- The cover on a web page does not stop a person with technical skill who can view the camera.
