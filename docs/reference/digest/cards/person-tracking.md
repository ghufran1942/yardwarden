# person-tracking

ByteTrack BYTE association, thresholds, lost tracks, interpolation; project tracking rules. Locators: `sources/<ID>.md`.

## Requirements
- S1-R11: F3: Detect people and give each person a track ID.
- S1-R60: Feature: person detection and tracking.
- S1-R194: Filter: the detection service removes results with a low score or an impossible size for that part of the image.
- S1-R195: Track: the event engine gives each person an ID and keeps the path, the speed, and the direction.
- S1-C52: A person who stands still stays in the detection area until the track ends; a full frame is checked every 5 seconds.
- S1-C53: Automatic rate: 5 frames per second when nothing is near a zone, and the full rate near a door, fence, or window; the rate that the user set is the maximum; the user can turn this off.
- S1-C66: If the tracker loses a person and finds a person again in the same area in 30 seconds, the platform adds to the same event and does not send a second alert.
- S1-R209: If the model falls behind, the platform drops old frames and uses the newest one; a queue of old frames would delay alerts.
- S1-R210: The intrusion rules measure seconds, not frames, so they work the same at each rate.
- S1-X10: The coordinator moves only cameras with no active event, so the tracker does not lose a person.

## Terms and association
- S8-D01: MOT (multi-object tracking): estimating bounding boxes and identities of objects in videos.
- S8-C01: ByteTrack on the MOT17 test set: 80.3 MOTA, 77.3 IDF1, 63.1 HOTA, 30 FPS on a single V100 GPU.
- S8-I01: Source code, pre-trained models with deploy versions and tutorials: https://github.com/ifzhang/ByteTrack
- S8-R01: Low confidence detection boxes sometimes indicate the existence of objects (e.g. occluded objects); filtering them out causes irreversible errors: missing detections and fragmented trajectories.
- S8-C02: BYTE applied to 9 different state-of-the-art trackers: consistent IDF1 improvement ranging from 1 to 10 points.
- S8-X01: If every detection box is taken into consideration, more false positives are introduced immediately.
- S8-D02: BYTE: association method in which each detection box is a basic unit of the tracklet, as a byte in a computer program.
- S8-D03: ByteTrack: tracker made of the YOLOX detector plus the BYTE association method.
- S8-R02: BYTE distinguishes objects from background in low score detection boxes by their similarity with tracklets; a background box is removed because it has no matched tracklet.
- S8-R03: First matching: match high score detection boxes to the tracklets by motion similarity or appearance similarity; a Kalman filter predicts the tracklet locations in the new frame, and similarity is the IoU or Re-ID feature distance of the predicted box and the detection box.
- S8-R04: Second matching: match the unmatched tracklets to the low score detection boxes using the same motion similarity.
- S8-R34: A desirable solution to MOT is never a detector and the following association; the design of their junction area is also important, and in BYTE low score detection boxes are the bridges that boost both of them.
- S8-C03: Most MOT methods keep only the detection boxes with a score above a threshold, i.e. 0.5, as the input of data association; BYTE keeps all the detection boxes.
- S8-D04: Data association: computes the similarity between tracklets and detection boxes, then matches them according to the similarity.
- S8-D05: SORT similarity: a Kalman filter predicts the tracklet locations in the new frame, then the IoU between detection boxes and predicted boxes is the similarity.
- S8-D06: Appearance similarity: can be measured by the cosine similarity of the Re-ID features.
- S8-R05: Location and motion similarity are accurate in short-range matching; appearance similarity is helpful in long-range matching and can re-identify an object occluded for a long period of time.
- S8-D07: Matching strategy: assigns identities to objects after similarity computation, by Hungarian Algorithm or greedy assignment.
- S8-D15: SORT matching strategy: matches the detection boxes to the tracklets by once matching.
- S8-D16: DeepSORT matching strategy: a cascaded matching strategy which first matches the detection boxes to the most recent tracklets and then to the lost ones.
- S8-D17: MOTDT matching strategy: first uses appearance similarity to match, then uses the IoU similarity to match the unmatched tracklets.
- S8-D18: QDTrack matching strategy: turns the appearance similarity into probability by a bi-directional softmax operation and uses a nearest neighbor search to do the matching.
- S8-I02: BYTE input: a video sequence V; object detector Det; detection score threshold tau.
- S8-I03: BYTE output: tracks T of the video; each track contains the bounding box and identity of the object in each frame.
- S8-R06: Initialization: T <- empty set; T = tracks.
- S8-R07: For each frame f_k in V: D_k <- Det(f_k); D_high <- empty set; D_low <- empty set; D_k = detection boxes and scores of frame k.
- S8-F01: for d in D_k: if d.score > tau then D_high <- D_high U {d} else D_low <- D_low U {d}; d = detection box, d.score = its detection score, tau = detection score threshold, D_high = high score boxes, D_low = low score boxes.
- S8-R08: for t in T: t <- KalmanFilter(t); predicts the new location in the current frame of each track in T, before the first association.
- S8-R09: First association: associate T (all tracks, including the lost tracks T_lost) and D_high using Similarity#1, with matching by the Hungarian Algorithm.
- S8-D08: Similarity#1: the IoU or the Re-ID feature distances between the detection boxes D_high and the predicted boxes of tracks T.
- S8-R10: D_remain <- remaining object boxes from D_high; T_remain <- remaining tracks from T.
- S8-R11: Second association: associate T_remain and D_low using Similarity#2.
- S8-R12: T_re-remain <- remaining tracks from T_remain; the unmatched low score detection boxes are deleted because they are viewed as background.
- S8-X02: Use IoU alone as Similarity#2; do not adopt appearance similarity in the second association, because low score boxes usually contain severe occlusion or motion blur and appearance features are not reliable.
- S8-F02: T <- T \ T_re-remain; T = tracks, T_re-remain = tracks unmatched after the second association, \ = set difference.
- S8-R13: Initialize new tracks from unmatched high score boxes: for d in D_remain: T <- T U {d}.
- S8-R14: Track rebirth is not shown in Algorithm 1 for simplicity, but it is necessary for long-range association to preserve the identity of the tracks.
- S8-R15: Tracks T_re-remain unmatched after the second association are put into T_lost; lost tracks T_lost otherwise remain in T.
- S8-C04: A track in T_lost is deleted from T only when it exists for more than a certain number of frames, i.e. 30.
- S8-X03: Do not output the boxes and identities of T_lost; the output of each frame is the bounding boxes and identities of the tracks T in the current frame.
- S8-R16: When BYTE is combined with a Re-ID tracker (FairMOT), the Re-ID feature is added into the first association only; the other steps are the same.

## Settings
- S8-C05: Default detection score threshold tau = 0.6, unless otherwise specified.
- S8-R17: For MOT17, MOT20 and HiEve benchmark evaluation, only IoU is used as the similarity metric.
- S8-C06: In the linear assignment step, the matching is rejected if the IoU between the detection box and the tracklet box is smaller than 0.2.
- S8-C07: Lost tracklets are kept for 30 frames in case they appear again.
- S8-I04: Re-ID models: UniTrack for BDD100K; FastReID for MOT17 in the ablation study.
- S8-I05: ByteTrack detector: YOLOX with YOLOX-X as the backbone and a COCO-pretrained model as the initialized weights.
- S8-C08: Training schedule: 80 epochs for MOT17 on the combination of MOT17, CrowdHuman, Cityperson and ETHZ; 50 epochs for BDD100K with no additional training data.
- S8-R18: For MOT20 and HiEve, only CrowdHuman is added as additional training data.
- S8-C09: Input image size 1440 x 800; shortest side ranges from 576 to 1024 during multi-scale training.
- S8-C10: Training: 8 NVIDIA Tesla V100 GPU, batch size 48, total training time about 12 hours; data augmentation includes Mosaic and Mixup.
- S8-C11: Optimizer: SGD, weight decay 5 x 10^-4, momentum 0.9, initial learning rate 10^-3, 1 epoch warm-up, cosine annealing schedule.
- S8-C12: FPS is measured with FP16-precision and batch size of 1 on a single GPU.
- S8-R19: Either IoU or Re-ID can be a good choice for Similarity#1 on MOT17: IoU achieves better MOTA and IDs, Re-ID achieves higher IDF1.
- S8-R20: With large camera motion and low frame rate annotations (BDD100K) motion cues fail, and Re-ID achieves much better results than IoU in the first association.
- S8-C13: IoU as Similarity#2 increases about 1.0 MOTA compared to Re-ID.
- S8-R21: A simple Kalman filter can perform long-range association and achieve better IDF1 and IDs when the detection boxes are accurate enough; in severe occlusion Re-ID features are vulnerable and may lead to identity switches, instead, the motion model behaves more reliably.
- S8-X04: The Kalman filter fails in autonomous driving scenes, so it is not used on BDD100K.
- S8-R22: The detection score threshold tau_high is a sensitive hyper-parameter and needs to be carefully tuned; BYTE is more robust to it than SORT over the tested range 0.2 to 0.8.
- S8-D13: Low score detection boxes (analysis): boxes whose scores range from tau_low to tau_high.
- S8-R23: BYTE obtains notably more TPs than FPs from the low score detection boxes, even on sequences with many more FPs in all low score boxes (MOT17-02).
- S8-R24: Mode 1 to apply BYTE to a tracker: after the original association, select all unmatched tracklets and associate them with the low score detection boxes by the second association, with only the IoU between detection boxes and tracklet boxes after motion prediction as similarity.
- S8-R25: Mode 2 to apply BYTE to a tracker: use the tracker's detection boxes directly and associate with the whole procedure in Algorithm 1.
- S8-X05: Mode 1 is not applied to Chained-Tracker because it is difficult to implement in the chain structure.

## Data set notes and box handling
- S8-D09: MOTA: CLEAR metric computed based on FP, FN and IDs; it focuses more on detection performance because FP and FN amounts are larger than IDs.
- S8-D10: IDF1: evaluates identity preservation ability and focuses more on association performance.
- S8-D11: HOTA: metric that explicitly balances the effect of accurate detection, association and localization.
- S8-D12: mMOTA / mIDF1: computed by averaging the MOTA / IDF1 of all the classes (multi-class metrics, BDD100K).
- S8-R26: MOT17 requires bounding boxes that cover the whole body, even though the object is occluded or partly out of the image.
- S8-R33: The default implementation of YOLOX clips the detection boxes inside the image area; YOLOX is modified in data pre-processing and label assignment to avoid wrong detection results around the image boundary.
- S8-X06: For MOT17, do not clip the bounding boxes inside the image during data pre-processing and data augmentation; delete only the boxes which are fully outside the image after data augmentation.
- S8-R27: For MOT17, in the SimOTA label assignment, clip the center of the object inside the image, because the positive samples need to be around the center of the object, while the center of the whole body boxes may lie out of the image.
- S8-R28: For MOT20, HiEve and BDD100K, use the original YOLOX setting, because those annotations are clipped inside the image.
- S8-C33: Light models: input image size 1088 x 608; shortest side ranges from 384 to 832 during multi-scale training; trained on CrowdHuman and the half training set of MOT17.

## Interpolation
- S8-D14: Tracklet interpolation: post-processing method that obtains the boxes of fully-occluded objects between the frames where the tracklet box is lost; fully-occluded pedestrians in MOT17 are those whose visible ratio is 0 in the ground truth annotations.
- S8-I07: Tracklet box B_t1 in R^4: contains the top left and bottom right coordinate of the bounding box of tracklet T at frame t1.
- S8-F03: Interpolation is performed when t_2 - t_1 <= sigma; t_1 to t_2 = frames between which the tracklet box is lost due to occlusion, sigma = hyper-parameter, the max interval for tracklet interpolation.
- S8-F04: B_t = B_t1 + (B_t2 - B_t1) * (t - t_1) / (t_2 - t_1), where t_1 < t < t_2; B_t = interpolated box of tracklet T at frame t, B_t1 and B_t2 = tracklet boxes of T at frames t_1 and t_2 (top left and bottom right coordinates).
- S8-C54: sigma = 20 improves MOTA from 76.6 to 78.3 and IDF1 from 79.3 to 80.2; sigma = max interpolation interval.
- S8-R29: Tracklet interpolation is used in the test sets of MOT17, MOT20 and HiEve under the private detection protocol.
- S8-C55: Public detection protocol: a new trajectory is initialized only when its IoU with a public detection box is larger than 0.8.
- S8-X07: Tracklet interpolation is not used under the public detection protocol.
