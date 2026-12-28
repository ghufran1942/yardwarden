# video-config-adaptation-results

Chameleon evaluation data, results, limits. Locators: `sources/<ID>.md`.

## Evaluation
- S15-C27: Traffic dataset: five traffic video cameras (Bellevue, WA), 120 video clips across 24 hours from each camera, MP4, 1280×960p resolution, 30fps frame rate, 150 seconds length.
- S15-C28: Indoor dataset: 10 cameras in an indoor cafeteria area over 3 days, MP4, 1920×1080 resolution, 25 fps, 90 video clips sampled, 9 clips from each camera.
- S15-R43: Video frames are streamed in chronological order to the video analytics pipelines, whose configurations are controlled by Chameleon.
- S15-C29: Knob levels in the evaluation: Pipeline A 5 levels of frame rate, 5 levels of image size, 6 pre-trained object detection models; Pipeline B 5 levels of minimum region size with detected motion, 4 pre-trained classifier models.
- S15-I06: Inference models are implemented in Tensorflow and are pre-trained on standard image datasets; the switching of video frame rate and resolution is done by FFmpeg.
- S15-C30: Accuracy thresholds evaluated for Pipeline A: α = 0.8 and α = 0.9, each for bounding box-based and label-based F1-score; each dot is one hour of video from five concurrent video feeds.
- S15-D25: 1-σ ellipse: marks the performance variance of a solution; it shows the maximum-likelihood 2-D Gaussian distribution of the data points.
- S15-C64: Accuracy threshold in the Pipeline B end-to-end comparison of Chameleon with one-time update: α = 0.8, for (a) bounding box-based F1-score and (b) label-based F1-score.
- S15-C31: Indoor camera group A: resource (avg. GPU time in seconds per frame) Chameleon 0.24, Baseline 0.60, Improv. 60.2%; accuracy (frac. frames w/ bounding box F1 score > 0.8) Chameleon 0.65, Baseline 0.65, Improv. 1%
- S15-C32: Indoor camera group B: resource (avg. GPU time in seconds per frame) Chameleon 0.21, Baseline 0.28, Improv. 24.6%; accuracy (frac. frames w/ bounding box F1 score > 0.8) Chameleon 0.62, Baseline 0.28, Improv. 119%
- S15-C33: Indoor camera group C: resource (avg. GPU time in seconds per frame) Chameleon 0.33, Baseline 0.52, Improv. 37.4%; accuracy (frac. frames w/ bounding box F1 score > 0.8) Chameleon 0.72, Baseline 0.70, Improv. 3%
- S15-C34: Indoor camera group D: resource (avg. GPU time in seconds per frame) Chameleon 0.41, Baseline 0.67, Improv. 38.6%; accuracy (frac. frames w/ bounding box F1 score > 0.8) Chameleon 0.71, Baseline 0.69, Improv. 2%
- S15-D22: Bounding box-based accuracy (as stated in §6.2): accuracy computed based on specific locations of objects on the image.
- S15-D23: Label-based accuracy (as stated in §6.2): accuracy that only compares the set of objects on a frame (and ignores locations).
- S15-R44: Reported resource (GPU) consumption includes both profiling of different configurations and running the best configuration to get inference results.
- S15-C35: For most of the frames, Chameleon partitions the five traffic cameras into two groups: three cameras in the suburb area and two cameras in the downtown area.
- S15-C36: End-to-end result as stated in §6.2: 20-50% higher accuracy with the same resource consumption; 30-50% reduction in resource consumption (a 2-3x speed up) while achieving almost the same accuracy as the baseline.
- S15-C37: In Pipeline B, Chameleon gives accurate results (F1 score over 0.8) on over 90% of the frames.
- S15-C46: Indoor dataset test setup (Table 1): the 10 camera feeds are partitioned into four groups (rows A to D) based on the cameras' geographical proximity; the baseline uses one-time profiling on each camera feed.
- S15-C47: Table 1 result as stated in the text: for three groups (A, B, D), Chameleon reduces the GPU consumption by 37.4% to 60.2% without sacrificing accuracy; in the other group (C), it increases accuracy by 119% while reducing GPU usage by 24.6%.
- S15-C38: Profiling window size "knee point": around 3-5 segments, after which further increases bring diminishing savings in cost while reducing accuracy; tested range 1 to 8 segments, label-based F1 score, α = 0.8.
- S15-C39: Top-k set size: good balance at around k = 5; below it accuracy degrades, above it the increased cost of checking does not yield much benefit; tested range k = 1 to 15, label-based F1 score, α = 0.8.
- S15-C65: Profiling window length from 1 to 8 segments, points (fraction of frames with accurate result, inference + profiling cost in sec avg GPU time per frame): 1 (0.834, 1.09), 2 (0.78, 0.59), 3 (0.74, 0.43), 4 (0.725, 0.35), 5 (0.71, 0.30), 6 (0.695, 0.27), 7 (0.684, 0.25), 8 (0.672, 0.22); inference cost alone stays at about 0.04 sec; only the end points are labelled, printed as "T=1 segments" and "T=8 segments".
- S15-C66: Top-k size, points (fraction of frames with accurate result, inference + profiling cost in sec avg GPU time per frame): k = 1 (0.775, 0.27), k = 5 (0.849, 0.34), k = 15 (0.856, 0.53); inference cost alone stays at about 0.04 sec; only k = 1 and k = 15 are labelled, k = 5 is counted from the left.
- S15-R45: When cameras are similar, the cost of profiling should drop almost linearly with the number of cameras.
- S15-C40: Camera scaling test: 1 to 10 video feeds, created from 5 cameras by horizontally splitting the view of each camera into two non-overlapping video feeds; similar feeds form one group, not all similar feeds form two (sometimes three) groups.
- S15-C41: Accuracy drop from grouping more cameras: less than 10%
- S15-C48: Similar cameras, from 1 to 10 cameras: inference + profiling cost falls from about 0.162 to about 0.048 sec avg GPU time per frame; inference cost alone from about 0.034 to about 0.021 sec; fraction of frames with accurate result from about 0.777 to about 0.716.
- S15-C49: Cameras not all similar, from 1 to 10 cameras: inference + profiling cost falls from about 0.148 to about 0.08 sec avg GPU time per frame; inference cost alone stays at about 0.02 to 0.025 sec; fraction of frames with accurate result from about 0.684 to about 0.633.
- S15-R46: The grouping algorithm bounds the maximum discrepancy between the accuracy of a randomly chosen configuration on different video feeds in the same group.
- S15-C42: Exhaustive search against Chameleon Algorithm 3: accuracy about 0.95 against 0.96; inference cost about 0.134 against 0.139 (the Chameleon bar ends just below the top of the axis, 0.14, and is not clipped); profiling cost about 0.43 against 0.12; cost axis units are not printed.
- S15-D24: "Exhaustive" method in Figure 14: an exhaustive search that is not optimal, because it only profiles the first second of each segment (not every second).
- S15-C43: Contribution to profiling cost reduction: temporal incremental updates about ~50%, cross-camera inference an additional ~30-60%, knob independence another 40-60%

## Per-camera spread, related work, limits
- S15-C50: Pipeline A avg GPU time per frame in seconds, centre of the dots (range of the dots): Periodic Exhaustive Search about 1.17 (1.14-1.21); Chameleon temporal only about 0.59 (0.51-0.63); spatial+temporal about 0.39 (0.34-0.45); full about 0.17 (0.15-0.20).
- S15-C51: Pipeline B avg GPU time per frame in seconds, centre of the dots (range of the dots): Periodic Exhaustive Search about 4.9 (4.0-5.3); Chameleon temporal only about 2.65 (2.1-2.9); spatial+temporal about 0.93 (0.7-1.0); full about 0.47 (0.3-0.5).
- S15-C67: Specialized NN example from prior work (NoScope, MCDNN, Focus): instead of a NN that can classify across 1000 objects, train a much smaller (and more efficient) one for the top 20 objects that typically appear in a specific video stream.
- S15-R57: The search of the exponentially large configuration space is done, at a minimum, for the leader of each spatially-related group of videos.
- S15-X08: Re-profiling must be frequent (every few seconds) and must keep up with a real-time video feed, because the optimal configuration for a video is non-stationary.
- S15-R50: Bandwidth can be saved by streaming the video at a low frame rate or resolution if it still maintains high inference accuracy.
- S15-X09: Chameleon optimizes only the computational cost; network bandwidth is not covered and will require techniques for joint consideration of multiple resources.
- S15-X10: On edge cameras a separate profiling cluster would be hard to achieve: the camera's compute would be insufficient for periodic profiling, and periodically shipping video clips to the cloud for profiling may overload the network.
- S15-R47: Profiling is triggered at a pre-fixed time interval; predicting the need to re-profile (e.g., by scene understanding) is future work.
- S15-R58: Video processing pipelines have to be adapted over time, otherwise they might achieve very low levels of accuracy.
