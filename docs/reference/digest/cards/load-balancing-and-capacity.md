# load-balancing-and-capacity

Camera assignment, load balancer, overload, frame groups, load formulas. Locators: `sources/<ID>.md`.

## Requirements
- S1-R31: F23: Balance the detection load between accelerators and between devices.
- S1-R23: F15: Share cameras between many recording and detection devices, and let the user add a device at any time.
- S1-R55: Q11 Overload: Recording continues, detection slows down, and the user gets a warning.
- S1-C06: Q10 Camera count: No fixed limit in the code; tests run with 1, 16, 64, and 128 cameras.
- S1-C11: Q17 Load balance: No device stays above 80% load for more than 60 seconds while another device has free capacity.
- S1-C01: Q2 CPU fallback: One camera at 5 frames per second on a 4-core CPU, with no accelerator.

## Scaling and load balancer
- S1-R124: A user adds cameras by adding devices; there is one coordinator, but the services that do the heavy work can run as many copies on many devices.
- S1-R125: Each device measures its own capacity and reports it to the hub.
- S1-R126: The hub gives each camera to a device that has free capacity; the user can also choose the device.
- S1-R127: Before the user adds a camera, the hub shows the load and warns if the hardware cannot keep up.
- S1-R128: If a detection device stops, the hub moves its cameras to other devices with free capacity.
- S1-C21: If all devices are full, the platform lowers the detection rate to 5 frames per second at the lowest; it never raises a rate that the user set below 5.
- S1-R129: When all devices are full, cameras with door, fence, or window zones keep the highest rate.
- S1-R132: The load balancer shares image processing at three levels; it is part of the coordinator and the detection service, not a separate service.
- S1-I11: Level "Between devices": shares full cameras; the Coordinator decides.
- S1-I12: Level "Inside a device": shares frames, between its GPUs or accelerators; the Detection service decides.
- S1-I13: Level "Overflow": shares small images of the motion area, sent to another device; the Detection service decides.
- S1-R133: Each device measures how many detections it can do each second, and reports its current load.
- S1-R134: The coordinator gives a new camera to the device with the most free capacity, not the fewest cameras.
- S1-C26: If a device stays above 80% load, the coordinator moves a camera to a device with free capacity.
- S1-X10: The coordinator moves only cameras with no active event, so the tracker does not lose a person.
- S1-C27: After a move, the coordinator waits 5 minutes before it moves the same camera again; this prevents cameras that move back and forth.
- S1-R135: For a short peak, the device sends motion areas to another device as compressed images; the boxes return to the first device, which keeps the tracks.
- S1-X11: The balancer does not send full raw frames between devices.
- S1-C28: The balancer does not send full raw frames between devices. At 640 x 360 and 15 frames per second, 16 cameras would need about 1.3 Gbps.
- S1-R136: The user can fix a camera to one device.
- S1-R137: If the coordinator stops, cameras stay on their present devices, and detection continues.
- S1-R150: When there is not enough capacity, the platform keeps recording first, and then gives detection to cameras with door, fence, or window zones.
- S1-F01: highest detection load = number of cameras x detection rate; highest detection load in detections per second, detection rate in frames per second; example: at 15 frames per second, 16 cameras with motion at the same time need 240 detections per second.
- S1-R325: Motion detection keeps the normal load much lower.
- S1-C52: A person who stands still stays in the detection area until the track ends; a full frame is checked every 5 seconds.
- S1-C53: Automatic rate: 5 frames per second when nothing is near a zone, and the full rate near a door, fence, or window; the rate that the user set is the maximum; the user can turn this off.
- S1-C54: Frames from many cameras together: the detection service gives the model a group of frames in one step, and waits 10 milliseconds at most, so alerts are not late.

## Tests
- S1-R299: Scale tests: simulated RTSP streams test Q10 and Q11, so the project does not need 128 real cameras.
- S1-R301: Load tests: start motion on many simulated cameras at the same time; check Q17, and check that no track is lost during a move.

## Helper: Nexus capacity terms
- S16-D11: Duty cycle: the time period over which a GPU cycles through batches of the different types of models assigned to it, in a round-robin manner.
- S16-F04: worst-case latency = duty cycle + batch execution cost for that task type; applies when multiple models share a GPU
- S16-F07: worst case latency = 2ℓ_{k_i}(b); ℓ_{k_i}(b) = latency of executing b invocations of model M_{k_i}; b = batch size; session S_i alone on a GPU
- S16-F08: B_i = maximum value for b that meets the constraint 2ℓ_{k_i}(b) ≤ L_i; b = batch size; ℓ_{k_i}(b) = latency of executing b invocations of model M_{k_i}; L_i = latency constraint of session S_i
- S16-F09: T_i = B_i/ℓ_{k_i}(B_i); T_i = maximal throughput for session S_i on a single GPU; B_i = maximum batch size of S_i; ℓ_{k_i}(B_i) = latency of executing B_i invocations of model M_{k_i}
- S16-F10: n = ⌊R_i/T_i⌋; n = number of GPU nodes allocated to execute just S_i requests; R_i = request rate of session S_i; T_i = maximal throughput for S_i on a single GPU; n = 0 for sessions that don't have sufficient requests to utilize an entire GPU
- S16-C31: Epoch length: typically 30-60s.
- S16-C32: Minimum period between two epochs: 10 seconds, to prevent oscillation from frequent reconfiguration.
- S16-R47: The algorithm is incremental across epochs, thus minimizing the movement of models across nodes.
- S16-R48: If the overall workload decreases, the scheduler attempts to move sessions from the least utilized backends to other backends.
- S16-R49: If a backend no longer executes any session, the scheduler releases the backend.
- S16-R50: If workload increases such that a backend becomes overloaded, evict the cheapest sessions on this backend until it is no longer overloaded and perform bin packing again to relocate these evicted sessions.
