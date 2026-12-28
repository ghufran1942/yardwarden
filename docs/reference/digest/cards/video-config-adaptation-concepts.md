# video-config-adaptation-concepts

Chameleon terms, pipelines, knobs, accuracy and cost, update policies, correlations. Locators: `sources/<ID>.md`.

## Terms and claims
- S15-R51: While it is promising to balance resource and accuracy by selecting a suitable NN configuration (e.g., the resolution and frame rate of the input video), one must also address the significant dynamics of the NN configuration's impact on video analytics accuracy.
- S15-D01: Pipeline: a typical video analytics application consists of a pipeline of video processing modules, e.g. a decoder, a component to re-size and sample frames, and an object detector.
- S15-D02: Knob: a setting of the pipeline such as frame resolution, frame sampling rate, or detector model (e.g., Yolo, VGG or AlexNet).
- S15-D03: Configuration: a particular combination of knob values.
- S15-D04: "Best" configuration: the one with the lowest resource demand whose accuracy is over a desired threshold.
- S15-R01: Accuracy thresholds are set by the applications, e.g. traffic light changes can function with moderate accuracy while amber alert detection requires very high accuracy.
- S15-C52: Configurations that meet the accuracy threshold can often vary by many orders of magnitude in their resource demands; the best configuration varies over time, often at a timescale of minutes or even seconds.
- S15-C01: Low frame rate example: 5 frames/sec instead of 30 fps when cars are moving slowly consumes 6x fewer resources without impacting the accuracy of the vehicle count.
- S15-X01: Using a low frame rate to count fast-moving cars will significantly hurt the accuracy.
- S15-R02: The configuration of the pipeline needs to change frequently to minimize the resource usage while achieving the desired accuracy.
- S15-C53: The number of possible configurations is exponential in the number of knobs and their values; even a simple video pipeline with just a few knobs can have thousands of potential configurations.
- S15-X02: Bayesian optimization, multi-armed bandits, or optimal experiment design are very expensive for updating pipeline configurations at the granularity of seconds, and typically assume a stationary environment, whereas this setting is non-stationary.
- S15-D05: Top-k best configurations: the cheapest k configurations with accuracy above the desired threshold; they tend to be relatively stable over time for a small value of k.
- S15-D06: Cross-camera correlation: video feeds of cameras deployed in geographical proximity (e.g., in the same city or building) often share properties (e.g., the velocities and sizes of objects) that affect the optimal configuration.
- S15-D07: Golden configuration: the most expensive configuration, which uses the best (and most expensive) values for all knobs and whose output is used as the "ground truth".
- S15-C02: Example golden configuration for a traffic pipeline: a resolution of 1080p, at 30 fps, using a full Yolo model.
- S15-D08: Knob independence: for a given configuration knob, the relationship between its resource and accuracy is largely independent of the values of the other configuration knobs.
- S15-R03: The profiler measures the value of a given knob (e.g., frame rate) by holding the values of the other knobs fixed (e.g., to a reasonably inexpensive value).
- S15-C03: Claimed result on five traffic cameras against a baseline that picks the optimal configuration offline: 20-50% higher accuracy with the same amount of resources, or the same accuracy with only 30-50% of the resources (2-3x speedup).
- S15-C54: Continuously adapting NN configurations compared to one-time tuning can save compute resources by up to 10x and raise accuracy by up to 2x.
- S15-D09: Object detection: identify objects of interest, their classes (e.g., car), and sometimes their locations in each frame of the video.
- S15-R52: Running each decoded frame through an object-detection NN (e.g., Yolo, Faster RCNN) may be necessary to detect even small objects when the objects present change very frequently; it requires a significant amount of GPU resources.

## Pipelines and knobs
- S15-C04: Processing only 1 frame per second and resizing it from 960p to 480p would reduce resource demand by 120x with essentially no impact on accuracy when only relatively large objects need to be detected.
- S15-I01: Pipeline A structure: video frames (1280p) -> Resizing & Frame Selection -> 480p frames -> DNN Object Detection (e.g., YOLO); output feeds back to Chameleon: Configuration Controller, which controls Resizing & Frame Selection; configuration = {Resolution, Frame rate, Object detector}.
- S15-I02: Pipeline B structure: video frames -> Selecting Regions of interest -> cropped regions -> DNN Classification (e.g., ResNet); output feeds back to Chameleon: Configuration Controller, which controls Selecting Regions of interest; configuration = {Min bounding box size, Classifier, Resolution, Frame rate}.
- S15-R04: Pipeline A first pre-processes raw video frames by sampling frames (to reduce the frame rate) and resizing them, then feeds them into one of several pre-trained object-detection models (e.g., Faster RCNN, Yolo).
- S15-R05: Pipeline B uses a light-weight background subtraction logic (a non-NN model for which CPU is sufficient) to first detect regions with motion, and only sends these smaller regions to an NN-based classifier (e.g., ResNet, MobileNet) to label them.
- S15-R06: Pipeline selection: Pipeline A is more generally applicable; Pipeline B is preferred if the regions of interest are few and easy to identify (e.g., moving objects in front of a static background) and is often a better, cheaper choice if the camera is static (e.g., mounted on a pole).
- S15-C05: Pipeline A knob "frame rate" values: {30, 10, 5, 2, 1}fps
- S15-C06: Pipeline A knob "image size" values: {960, 840, 720, 600, 480}p
- S15-C07: Pipeline A knob "object detection model" values: FasterRCNN+{InceptionResNet, ResNet101, ResNet50, InceptionV2}, SSD+{InceptionV2, MobileNetV1}
- S15-C08: Pipeline B knob "minimum size" of the region with detected motion (to ignore spurious detections), as a fraction of the whole frame: {0.5, 0.1, 0.05, 0.01, 0.005}%
- S15-C09: Pipeline B knob "classifier model" values: ResNet101, ResNet50, InceptionV2, MobileNetV1
- S15-I07: Model sources: Pipeline A object detection models from the Tensorflow detection model zoo (https://github.com/tensorflow/models/blob/master/research/object_detection/g3doc/detection_model_zoo.md); Pipeline B classifier models from the Tensorflow-slim image classification model library (https://github.com/tensorflow/models/tree/master/research/slim).
- S15-R07: Only regions larger than the minimum size are sent to the classifier for inference.
- S15-C10: The configuration space comprises all possible combinations of the knob values: Pipeline A has 150 configurations and Pipeline B has 20.
- S15-D10: Cascade: a pipeline of modules where an upstream module (e.g., frame sampler) decides if a frame will be processed by downstream modules.

## Accuracy and cost
- S15-F01: F1 score = 2/(1/Precision+1/Recall); Precision = (# of true positives) / (# of detected objects); Recall = (# of true positives) / (# of objects); objects = objects detected by the golden configuration (ground truth)
- S15-C11: F1 worked example as printed: Precision = 3 (# of true positives) / 5 (# of detected objects), Recall = 3 (# of true positives) / 4 (# of objects), F1 score = 2/3
- S15-R08: The accuracy of a single frame under configuration c is computed by comparing the detected objects with the objects detected by the golden configuration, using the F1 score, which is the harmonic mean of precision and recall.
- S15-D11: Bounding box-based true-positive condition: checks if the detected bounding box has the same label as some ground truth box.
- S15-D12: Label-based true-positive condition: checks if the bounding box has the same label and sufficient spatial overlap with some ground truth box.
- S15-R09: To compute the accuracy of a frame that was not sampled by c, use the location of objects from the previous sampled frame.
- S15-F02: Accuracy of a video segment = fraction of frames with F1 score >= α; α = accuracy threshold on per-frame F1 score, unitless
- S15-C12: In a traffic analytics deployment, the fraction of frames with F1 score >= 0.7 was a good indicator of the error in the application-level traffic counts.
- S15-R48: The techniques can also directly work with other accuracy metrics.
- S15-D13: Cost (resource consumption): average GPU processing time (with 100% utilization) per frame, in seconds.
- S15-R10: Bias in overall accuracy from correlated content of consecutive frames is mitigated by using long videos sampled across different hours.
- S15-C44: Per-knob resource-accuracy measurement setup: 120 clips of traffic videos (30fps frame rate and 960p resolution); each knob is set to different values while the other knobs are fixed to their most expensive values.
- S15-C13: Accuracy threshold used in the per-knob resource-accuracy measurement: α = 0.8
- S15-C55: Pipeline A, frame rate knob, points (F1 score, avg GPU time per frame in sec): (0.934, 0.016), (0.945, 0.033), (0.957, 0.066), (0.975, 0.166), (1.0, 0.33); the points are not labelled with knob values.
- S15-C56: Pipeline A, image size knob, points (F1 score, avg GPU time per frame in sec): (0.74, 0.165), (0.82, 0.20), (0.87, 0.24), (0.93, 0.28), (0.95, 0.33); the points are not labelled with knob values.
- S15-C57: Pipeline A, detection model knob, points (F1 score, avg GPU time per frame in sec): (0.70, 0.017), (0.74, 0.025), (0.88, 0.047), (0.90, 0.08), (0.91, 0.095), (1.0, 0.33); the points are not labelled with model names.
- S15-C58: Pipeline B, min bounding box size knob, points (F1 score, avg GPU time per frame in sec): (0.52, 0.13), (0.58, 0.19), (0.64, 0.25), (0.76, 0.42), (1.0, 1.0); the points are not labelled with knob values.
- S15-C59: Pipeline B, classifier knob, points (F1 score, avg GPU time per frame in sec): (0.56, 0.06), (0.85, 0.12), (0.86, 0.16), (0.85, 0.40), (1.0, 1.0); the plot has five points and they are not labelled with model names.

## Update policies
- S15-D14: One-time update: a one-time offline policy that exhaustively profiles all configurations on the first x seconds of the video, picks the cheapest configuration that has at least α accuracy, and sticks with it for the whole duration of the video.
- S15-C14: One-time update profiling length: x = 10 (seconds)
- S15-D15: Periodic update: divides the video into T-second intervals, profiles all configurations in each interval for the first t seconds of that interval, then sticks with the cheapest configuration whose accuracy is greater than α for the rest of the interval, i.e. for T - t seconds.
- S15-C15: Periodic update parameters: T = 4 and t = 1; T = interval length in seconds; t = profiled seconds at the start of each interval
- S15-C16: Target accuracy threshold α in the policy comparison of Figure 4 on 30 traffic videos: "0.7 and 0.8, respectively"; the text does not name what the two values refer to; Figure 4 has two plots, (a) Pipeline A and (b) Pipeline B.
- S15-C17: Periodic policy without profiling cost reduces per-frame resource consumption by over 10x and improves the accuracy by up to 2x over the one-time policy.
- S15-R53: If the video content becomes more challenging (e.g., traffic moves faster, or there is less lighting), move to another configuration that increases the accuracy, likely with more resources; if it becomes less demanding, there might be the opportunity to move to a configuration that consumes less resources while still maintaining the desired accuracy.
- S15-C60: Time-varying accuracy (F1 score) of two video clips at 1 fps and 30 fps: "Picking configurations using the first 20 minutes causes resource waste (5a) or low accuracy (5b) in the rest of the video."; the grey accuracy threshold line is at F1 score = 0.8 (read from the plot); the time axes are in seconds, 0 to 100 (5a) and 0 to 60 (5b).
- S15-C61: F1 score at 1 fps: in 5a mostly about 0.45 to 0.7 before about 28 sec, then alternating above and below 0.8, and about 0.97 after about 62 sec; in 5b 1.0 until about 28 sec, then about 0.5 to 0.75; at 30 fps it stays above 0.8 in both clips.
- S15-C18: When the cars slow down (Figure 5b), the periodic policy reduces the frame sampling rate and saves GPU resources by over 2x compared to the one-time policy.
- S15-X11: Profiling all configurations every T seconds induces a significant profiling cost, which grows exponentially in the number of configuration knobs and the number of values per knob; T = update interval length in seconds.
- S15-C19: Periodic update total cost including profiling is almost 20x higher than the actual cost of running the selected configuration, and at least as high as (or in Pipeline A, over 3x higher than) profiling configurations once.
- S15-C20: On average, running the golden configuration requires an order of magnitude more GPU resources than other configurations; e.g. FasterRCNN+ResNet101 at 1280p and 30fps requires 10x more GPU resources than SSD-MobileNet at 1280p and 10fps.
- S15-X03: The cost of a profiling event must be significantly lower than the actual cost of running the selected configuration between two profiling events.
- S15-X12: Naive continuous profiling is expensive for three reasons: the golden configuration has to be run frequently on each video stream, all video streams have to be profiled, and the configuration space is exponentially large.
- S15-X04: Do not rely on simply increasing the update interval T: if it is too large, changes in the video content are missed, which could negatively impact accuracy, or opportunities to reduce the resource consumption are missed.

## Temporal and cross-camera correlation
- S15-R11: Configurations that are particularly bad tend to remain so and can be learned and discarded from profiling for longer periods of time.
- S15-R54: For videos that tend to have static content (e.g., surveillance video), a low-cost configuration (e.g., low frame rate) would be sufficient for a long period of time.
- S15-D16: Persistence of a configuration c: the length of contiguous frames for which c's accuracy exceeds a threshold α for over 95% of the frames.
- S15-C21: Persistence frame fraction: over 95% of the frames (100% is not used, to avoid noise)
- S15-C22: Half of the time, the configurations persistently exceed the accuracy threshold for more than 200 frames (roughly 6 seconds at 30fps); measured on 120 150-second video clips for (30 fps, 800p, ResNet101) and (30 fps, 1200p, ResNet50).
- S15-R12: Periodically explore the full configuration space, to give previously bad configurations the opportunity to prove their worth and allow previously good configurations to fall from grace.
- S15-R55: Even if the cameras are not in geographic proximity, cameras deployed for the same purpose, such as traffic analytics, are likely to exhibit similarities; this can also occur for surveillance cameras covering an enterprise building.
- S15-X05: The best configuration of one video should not be blindly reused on another video, even when the characteristics of the two videos are deemed very similar.
- S15-R13: Use the most promising configurations from one camera (e.g., the top-k best configurations) to guide the profiling of a spatially-related camera.
- S15-X06: Do not simply apply the same configurations on all cameras; only cameras with similar resource-accuracy profiles can share the set of best configurations.
