# cluster-and-failover

Cluster modes, votes, switch steps, standby types, settings, clocks, updates. Locators: `sources/<ID>.md`.

## Requirements
- S1-R28: F20: Run as a cluster of devices, and move the services of a failed device to other devices, automatically or by a user command.
- S1-R30: F22: Run standby services on one or more backup devices, which take over from the main device in the order that the user sets.
- S1-R37: F29: Update one device at a time, and go back to the old version if the update fails.
- S1-C10: Q16 Device failure: In a cluster with 3 or more votes, services with a hot standby run again in less than 10 seconds, and the others in less than 30 seconds, if the other devices have enough capacity.
- S1-C13: Q19 Clocks: All devices agree to 100 milliseconds, and all cameras to 1 second.
- S1-R56: Q13 Hub failure: Recording devices continue to record when the hub stops, and send their file index when it returns.

## Cluster size and votes
- S1-R138: In cluster mode, the other devices take over the work when one device fails; cluster mode is optional, and a system with one device does not need it.
- S1-I14: 1 device: restart failed services; there is no other device to use.
- S1-I15: 2 devices: keep a standby copy; the user starts the switch.
- S1-I16: 2 devices and a small witness: switch automatically; the witness only votes and can be a small computer, or a NAS that can run containers.
- S1-I17: 3 or more devices: switch automatically.
- S1-D04: Witness: the witness only votes; it can be a small computer, or a NAS that can run containers.
- S1-X12: An automatic switch needs a majority of votes; with only two devices, neither can know if the other failed or if the network failed, and both could then become active and damage the data.
- S1-C29: etcd rule: a cluster of 2 permits no failures, and a cluster of 3 permits 1.
- S1-I70: Link "etcd": https://etcd.io/docs/next/faq ; supports: "etcd shows the same rule: a cluster of 2 permits no failures, and a cluster of 3 permits 1."
- S1-C30: Each device sends a signal to the cluster every second.
- S1-C31: After 5 seconds with no signal, the cluster marks the device as failed; the user can change this time.
- S1-R139: For each service, the first available backup device in the user's list becomes active.
- S1-R140: The coordinator gives the cameras of the failed device to other devices.
- S1-R141: The shared network address moves to the new active hub, so the user keeps the same web address.
- S1-R142: After a switch, the user gets an alert that names the failed device.
- S1-R143: When the failed device returns, it joins as a standby; the user decides if it becomes active again.
- S1-R144: The user selects one main device and one or more backup devices, and sets their order; each backup device uses one of three standby types.
- S1-X48: Risk: two devices become active at the same time; effect: damaged data and double alerts; response: permit an automatic switch only with a majority of votes, and give each event one ID, so that a second alert is rejected.

## Standby types and copies
- S1-C32: Standby type Hot: before a failure, services run, the model is in memory, and camera streams are connected; expected switch time less than 10 seconds; uses compute and network all the time.
- S1-C33: Standby type Warm: before a failure, services run, but the model and the streams start after the failure; expected switch time less than 30 seconds; uses little compute.
- S1-I18: Standby type Off: before a failure, nothing; the user starts it; cost None.
- S1-X13: A standby service gets all changes to settings and events, but it does not send alerts or write recordings; only the active copy does this.
- S1-R145: Even a hot standby leaves a short gap in the recording; for important cameras, the user can turn on double recording, where two devices record the camera at the same time, so there is no gap.
- S1-D05: Double recording: two devices record the camera at the same time, so there is no gap.
- S1-R150: When there is not enough capacity, the platform keeps recording first, and then gives detection to cameras with door, fence, or window zones.
- S1-R151: The hub shows if the cluster can survive the loss of any one device, before a failure occurs.
- S1-I20: Copies of settings, users, zones, and events: on each hub device.
- S1-I21: Copies of models, in the format of each device: on each device that can run them.
- S1-C34: Copies of event clips: on 2 devices.
- S1-I22: Copies of continuous recording: on 1 device, on the NAS, or on 2 devices with double recording.
- S1-R152: Without a NAS or double recording, the continuous recording of a failed device is not available until the device returns.
- S1-R153: The NAS is also a single device that can fail, so use one with more than one disk.

## Settings
- S1-I23: Setting "Cluster mode": On or off; default Off.
- S1-I24: Setting "Main device": Any device; default The first device.
- S1-I25: Setting "Backup devices": One or more, in order; default None.
- S1-I26: Setting "Standby type": Hot, warm, or off, for each backup device; default Warm.
- S1-I27: Setting "Services to protect": All, or selected services; default All.
- S1-I28: Setting "Switch": Automatic, or only by the user; default Automatic, if there are 3 votes.
- S1-C35: Setting "Time before a switch": 3 to 60 seconds; default 5 seconds.
- S1-I29: Setting "When the main device returns": Stay on the backup, or go back; default Stay on the backup.
- S1-I30: Setting "NAS storage": On or off, for each camera; default Off.
- S1-I31: Setting "Double recording": On or off, for each camera; default Off.
- S1-R154: A Test switch button moves the services on purpose, so the user can check that the backup works.

## Clocks and updates
- S1-R173: One hub device is the time server for all devices and cameras, so the clocks agree even with no internet.
- S1-R174: The platform warns the user when a clock is wrong; correct time is necessary for playback, for events across cameras, and for the cluster.
- S1-R175: Update step 1: the platform saves a copy of the database and settings.
- S1-R176: Update step 2: the platform updates one backup device and runs the output checks.
- S1-R177: Update step 3: if the checks pass, the platform moves the services to the updated device and updates the next device.
- S1-R178: Update step 4: if a check fails, the platform stops and puts the old version back.
- S1-R179: Two versions that follow each other must work together during an update.
- S1-R180: A system with one device stops for a short time during an update.
- S1-X19: The project does not write its own voting or database copy software; it uses etcd for votes and Patroni for PostgreSQL.
- S1-I71: Link "Patroni": https://docs.percona.com/postgresql/16/solutions/patroni-info.html ; supports: "It uses etcd for votes and Patroni for PostgreSQL."
- S1-R181: The MQTT broker also has a standby copy.
- S1-X20: The cluster cannot protect against a failure of the network switch, the power, or a camera; use a battery backup for the devices and the switch.

## Tests
- S1-R300: Cluster tests: remove the power of each device in turn, and cut the network between devices; check Q16, and check that only one hub is active.

## Helper: consensus basics
- S14-C01: Typical cluster size = 5 servers; tolerates the failure of any 2 servers.
- S14-R02: Consensus algorithms for practical systems are fully functional (available) as long as any majority of the servers are operational and can communicate with each other and with clients.
- S14-R04: In the common case, a command can complete as soon as a majority of the cluster has responded to a single round of remote procedure calls; a minority of slow servers need not impact overall system performance.
- S14-D09: Election timeout: the period of time without communication after which a follower assumes there is no viable leader and begins an election.
- S14-C02: Election timeout = chosen randomly from a fixed interval (e.g., 150-300ms); the recommendation is "a conservative election timeout such as 150-300ms" (the source gives the range as an example in both places).
- S14-R65: When the leader crashes, the system will be unavailable for roughly the election timeout.
- S14-D12: Up-to-date: determined by comparing the index and term of the last entries in the logs; if the last entries have different terms, the log with the later term is more up-to-date; if the logs end with the same term, whichever log is longer is more up-to-date.
