# person-tracking-results

ByteTrack ablations and benchmark tables. Locators: `sources/<ID>.md`.

## Data
- S8-R30: MOT17 and MOT20 contain training sets and test sets, without validation sets; for ablation studies, the first half of each video in the training set of MOT17 is used for training and the last half for validation.
- S8-R31: For ablation studies, training is on the combination of the CrowdHuman dataset and the MOT17 half training set.
- S8-C58: BDD100K dataset splits of the MOT task: 1400 videos for training, 200 videos for validation, 400 videos for testing; objects of 8 classes.
- S8-D09: MOTA: CLEAR metric computed based on FP, FN and IDs; it focuses more on detection performance because FP and FN amounts are larger than IDs.
- S8-D10: IDF1: evaluates identity preservation ability and focuses more on association performance.
- S8-D11: HOTA: metric that explicitly balances the effect of accurate detection, association and localization.
- S8-D12: mMOTA / mIDF1: computed by averaging the MOTA / IDF1 of all the classes (multi-class metrics, BDD100K).

## Similarity and association ablations
- S8-R19: Either IoU or Re-ID can be a good choice for Similarity#1 on MOT17: IoU achieves better MOTA and IDs, Re-ID achieves higher IDF1.
- S8-R20: With large camera motion and low frame rate annotations (BDD100K) motion cues fail, and Re-ID achieves much better results than IoU in the first association.
- S8-C13: IoU as Similarity#2 increases about 1.0 MOTA compared to Re-ID.
- S8-C14: Similarity#1 IoU, Similarity#2 Re-ID: MOT17 MOTA 75.8, IDF1 77.5, IDs 231; BDD100K mMOTA 39.2, mIDF1 48.3, IDs 29172 (validation sets).
- S8-C15: Similarity#1 IoU, Similarity#2 IoU: MOT17 MOTA 76.6, IDF1 79.3, IDs 159; BDD100K mMOTA 39.4, mIDF1 48.9, IDs 27902 (validation sets).
- S8-C16: Similarity#1 Re-ID, Similarity#2 Re-ID: MOT17 MOTA 75.2, IDF1 78.7, IDs 276; BDD100K mMOTA 45.0, mIDF1 53.4, IDs 10425 (validation sets).
- S8-C17: Similarity#1 Re-ID, Similarity#2 IoU: MOT17 MOTA 76.3, IDF1 80.5, IDs 216; BDD100K mMOTA 45.5, mIDF1 54.8, IDs 9140 (validation sets).
- S8-C18: SORT, without Re-ID: MOT17 MOTA 74.6, IDF1 76.9, IDs 291; BDD100K mMOTA 30.9, mIDF1 41.3, IDs 10067; FPS 30.1 (validation sets).
- S8-C19: DeepSORT, with Re-ID: MOT17 MOTA 75.4, IDF1 77.2, IDs 239; BDD100K mMOTA 24.5, mIDF1 38.2, IDs 10720; FPS 13.5 (validation sets).
- S8-C20: MOTDT, with Re-ID: MOT17 MOTA 75.8, IDF1 77.6, IDs 273; BDD100K mMOTA 26.7, mIDF1 39.8, IDs 14520; FPS 11.1 (validation sets).
- S8-C21: BYTE, without Re-ID: MOT17 MOTA 76.6, IDF1 79.3, IDs 159; BDD100K mMOTA 39.4, mIDF1 48.9, IDs 27902; FPS 29.6 (validation sets).
- S8-C22: BYTE, with Re-ID: MOT17 MOTA 76.3, IDF1 80.5, IDs 216; BDD100K mMOTA 45.5, mIDF1 54.8, IDs 9140; FPS 11.8 (validation sets).
- S8-R21: A simple Kalman filter can perform long-range association and achieve better IDF1 and IDs when the detection boxes are accurate enough; in severe occlusion Re-ID features are vulnerable and may lead to identity switches, instead, the motion model behaves more reliably.
- S8-X04: The Kalman filter fails in autonomous driving scenes, so it is not used on BDD100K.
- S8-R22: The detection score threshold tau_high is a sensitive hyper-parameter and needs to be carefully tuned; BYTE is more robust to it than SORT over the tested range 0.2 to 0.8.
- S8-C23: BYTE MOTA on MOT17 validation at detection score threshold 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8: approx. 75.8, 76.1, 76.1, 76.5, 76.6, 76.2, 74.1.
- S8-C24: BYTE IDF1 on MOT17 validation at detection score threshold 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8: approx. 78.0, 78.2, 78.5, 79.3, 79.3, 79.1, 76.8.
- S8-C59: SORT MOTA on MOT17 validation at detection score threshold 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8: approx. 72.7, 73.9, 74.6, 74.5, 74.0, 72.8, 66.3.
- S8-C60: SORT IDF1 on MOT17 validation at detection score threshold 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8: approx. 74.3, 75.3, 76.9, 77.2, 77.2, 77.1, 72.5.
- S8-D13: Low score detection boxes (analysis): boxes whose scores range from tau_low to tau_high.
- S8-R23: BYTE obtains notably more TPs than FPs from the low score detection boxes, even on sequences with many more FPs in all low score boxes (MOT17-02).

## Other trackers and benchmarks
- S8-C61: JDE: Motion(K) + Re-ID without BYTE 60.0, 63.6, 473; Motion(K) + Re-ID with BYTE 60.3, 64.1, 418; Motion(K) with BYTE 60.6, 66.0, 360 (MOT17 validation; format per entry: MOTA, IDF1, IDs; K = Kalman Filter).
- S8-C62: CSTrack: Motion(K) + Re-ID without BYTE 68.0, 72.3, 325; Motion(K) + Re-ID with BYTE 69.2, 73.9, 285; Motion(K) with BYTE 69.3, 71.7, 279 (MOT17 validation; format per entry: MOTA, IDF1, IDs; K = Kalman Filter).
- S8-C63: FairMOT: Motion(K) + Re-ID without BYTE 69.1, 72.8, 299; Motion(K) + Re-ID with BYTE 70.4, 74.2, 232; Motion(K) with BYTE 70.3, 73.2, 236 (MOT17 validation; format per entry: MOTA, IDF1, IDs; K = Kalman Filter).
- S8-C64: TraDes: Motion + Re-ID without BYTE 68.2, 71.7, 285; Motion + Re-ID with BYTE 68.6, 71.1, 259; Motion(K) with BYTE 67.9, 72.0, 178 (MOT17 validation; format per entry: MOTA, IDF1, IDs; K = Kalman Filter).
- S8-C65: QuasiDense: Re-ID without BYTE 67.3, 67.8, 377; Motion(K) + Re-ID with BYTE 67.7, 72.0, 281; Motion(K) with BYTE 67.9, 70.9, 258 (MOT17 validation; format per entry: MOTA, IDF1, IDs; K = Kalman Filter).
- S8-C25: CenterTrack on MOT17 validation: MOTA 66.1, IDF1 64.2, IDs 528; with BYTE mode 1: 66.3, 64.8, 334; with BYTE mode 2 (Kalman motion): 67.4, 74.0, 144.
- S8-C66: CTracker: Chain without BYTE 63.1, 60.9, 755; Motion(K) with BYTE 65.0, 66.7, 346 (MOT17 validation; format per entry: MOTA, IDF1, IDs; K = Kalman Filter).
- S8-C67: TransTrack: Attention without BYTE 67.1, 68.3, 254; Attention with BYTE 68.6, 69.0, 232; Motion(K) with BYTE 68.3, 72.4, 181 (MOT17 validation; format per entry: MOTA, IDF1, IDs; K = Kalman Filter).
- S8-C68: MOTR: Attention without BYTE 64.7, 67.2, 346; Attention with BYTE 64.3, 69.3, 263; Motion(K) with BYTE 65.7, 68.4, 260 (MOT17 validation; format per entry: MOTA, IDF1, IDs; K = Kalman Filter).
- S8-C69: MOT17 test set: ByteTrack outperforms the second-performance tracker (ReMOT, Table 4) by +3.3 MOTA, +5.3 IDF1 and +3.4 HOTA.
- S8-C70: MOT17 training data: ByteTrack uses 29K images vs. 73K images for many high performance methods.
- S8-C71: Other trackers, MOT17 test set, private detector; format per entry: MOTA, IDF1, HOTA, FP, FN, IDs, FPS ("-" as printed): DAN 52.4, 49.5, 39.3, 25423, 234592, 8431, <3.9; Tube_TK 63.0, 58.6, 48.0, 27060, 177483, 4137, 3.0; MOTR 65.1, 66.4, -, 45486, 149307, 2049, -; CTracker 66.6, 57.4, 49.0, 22284, 160491, 5529, 6.8; CenterTrack 67.8, 64.7, 52.2, 18498, 160332, 3039, 17.5; QuasiDense 68.7, 66.3, 53.9, 26589, 146643, 3378, 20.3; TraDes 69.1, 63.9, 52.7, 20892, 150060, 3555, 17.5; MAT 69.5, 63.1, 53.8, 30660, 138741, 2844, 9.0; SOTMOT 71.0, 71.9, -, 39537, 118983, 5184, 16.0; TransCenter 73.2, 62.2, 54.5, 23112, 123738, 4614, 1.0; GSDT 73.2, 66.5, 55.2, 26397, 120666, 3891, 4.9; Semi-TCL 73.3, 73.2, 59.8, 22944, 124980, 2790, -; FairMOT 73.7, 72.3, 59.3, 27507, 117477, 3303, 25.9; RelationTrack 73.8, 74.7, 61.0, 27999, 118623, 1374, 8.5; PermaTrackPr 73.8, 68.9, 55.5, 28998, 115104, 3699, 11.9; CSTrack 74.9, 72.6, 59.3, 23847, 114303, 3567, 15.8; TransTrack 75.2, 63.5, 54.1, 50157, 86442, 3603, 10.0; FUFET 76.2, 68.0, 57.9, 32796, 98475, 3237, 6.8; SiamMOT 76.3, 72.3, -, -, -, -, 12.8; CorrTracker 76.5, 73.6, 60.7, 29808, 99510, 3369, 15.6; TransMOT 76.7, 75.1, 61.7, 36231, 93150, 2346, 9.6; ReMOT 77.0, 72.0, 59.7, 33204, 93612, 2853, 1.8.
- S8-C26: ByteTrack, MOT17 test set, private detector: MOTA 80.3, IDF1 77.3, HOTA 63.1, FP 25491, FN 83721, IDs 2196, FPS 29.6.
- S8-C27: Average number of pedestrians in an image in the MOT20 test set: 170.
- S8-C72: MOT20 test set: ByteTrack increases MOTA from 68.6 to 77.8 and IDF1 from 71.4 to 75.2, and decreases IDs by 71% from 4209 to 1223.
- S8-C73: Other trackers, MOT20 test set, private detector; format per entry: MOTA, IDF1, HOTA, FP, FN, IDs, FPS ("-" as printed): MLT 48.9, 54.6, 43.2, 45660, 216803, 2187, 3.7; FairMOT 61.8, 67.3, 54.6, 103440, 88901, 5243, 13.2; TransCenter 61.9, 50.4, -, 45895, 146347, 4653, 1.0; TransTrack 65.0, 59.4, 48.5, 27197, 150197, 3608, 7.2; CorrTracker 65.2, 69.1, -, 79429, 95855, 5183, 8.5; Semi-TCL 65.2, 70.1, 55.3, 61209, 114709, 4139, -; CSTrack 66.6, 68.6, 54.0, 25404, 144358, 3196, 4.5; GSDT 67.1, 67.5, 53.6, 31913, 135409, 3131, 0.9; SiamMOT 67.1, 69.1, -, -, -, -, 4.3; RelationTrack 67.2, 70.5, 56.5, 61134, 104597, 4243, 2.7; SOTMOT 68.6, 71.4, -, 57064, 101154, 4209, 8.5.
- S8-C28: ByteTrack, MOT20 test set, private detector: MOTA 77.8, IDF1 75.2, HOTA 61.3, FP 26249, FN 87594, IDs 1223, FPS 17.5.
- S8-C74: Other trackers, HiEve test set, private detector; format per entry: MOTA, IDF1, MT, ML, FP, FN, IDs: DeepSORT 27.1, 28.6, 8.5%, 41.5%, 5894, 42668, 2220; MOTDT 26.1, 32.9, 8.7%, 54.6%, 6318, 43577, 1599; IOUtracker 38.6, 38.6, 28.3%, 27.6%, 9640, 28993, 4153; JDE 33.1, 36.0, 15.1%, 24.1%, 9526, 33327, 3747; FairMOT 35.0, 46.7, 16.3%, 44.2%, 6523, 37750, 995; CenterTrack 40.9, 45.1, 10.8%, 32.2%, 3208, 36414, 1568.
- S8-C29: ByteTrack, HiEve test set, private detector: MOTA 61.7, IDF1 63.1, MT 38.3%, ML 21.6%, FP 2822, FN 22852, IDs 1031.
- S8-R32: For HiEve, ByteTrack is trained on the CrowdHuman dataset and the training set of HiEve.
- S8-C30: HiEve result as stated in the text: MOTA increases from 40.9 to 61.3 and IDF1 from 45.1 to 62.9.
- S8-I06: BDD100K Re-ID: a simple ResNet-50 ImageNet classification model from UniTrack extracts Re-ID features to compute appearance similarity.
- S8-C75: BDD100K: ByteTrack increases mMOTA from 36.6 to 45.5 on the validation set and from 35.5 to 40.1 on the test set.
- S8-C76: Other trackers, BDD100K; format per entry: mMOTA, mIDF1, MOTA, IDF1, FN, FP, IDs, MT, ML; val: Yu et al. 25.9, 44.5, 56.9, 66.8, 122406, 52372, 8315, 8396, 3795; QDTrack 36.6, 50.8, 63.5, 71.5, 108614, 46621, 6262, 9481, 3034; test: Yu et al. 26.3, 44.7, 58.3, 68.2, 213220, 100230, 14674, 16299, 6017; DeepBlueAI 31.6, 38.7, 56.9, 56.0, 292063, 35401, 25186, 10296, 12266; madamada 33.6, 43.0, 59.8, 55.7, 209339, 76612, 42901, 16774, 5004; QDTrack 35.5, 52.3, 64.3, 72.3, 201041, 80054, 10790, 17353, 5167.
- S8-C31: ByteTrack, BDD100K val: mMOTA 45.5, mIDF1 54.8, MOTA 69.1, IDF1 70.4, FN 92805, FP 34998, IDs 9140, MT 9626, ML 3005.
- S8-C32: ByteTrack, BDD100K test: mMOTA 40.1, mIDF1 55.8, MOTA 69.6, IDF1 71.3, FN 169073, FP 63869, IDs 15466, MT 18057, ML 5107.

## Light models, input size, training data
- S8-C33: Light models: input image size 1088 x 608; shortest side ranges from 384 to 832 during multi-scale training; trained on CrowdHuman and the half training set of MOT17.
- S8-C34: YOLOX-M (25.3 M params, 118.7 GFLOPs), DeepSORT: MOTA 74.5, IDF1 76.2, IDs 197 (MOT17 validation).
- S8-C35: YOLOX-M (25.3 M params, 118.7 GFLOPs), BYTE: MOTA 75.3, IDF1 77.5, IDs 200 (MOT17 validation).
- S8-C36: YOLOX-S (8.9 M params, 43.0 GFLOPs), DeepSORT: MOTA 69.6, IDF1 71.5, IDs 205 (MOT17 validation).
- S8-C37: YOLOX-S (8.9 M params, 43.0 GFLOPs), BYTE: MOTA 71.1, IDF1 73.6, IDs 224 (MOT17 validation).
- S8-C38: YOLOX-Tiny (5.0 M params, 24.5 GFLOPs), DeepSORT: MOTA 68.6, IDF1 72.0, IDs 224 (MOT17 validation).
- S8-C39: YOLOX-Tiny (5.0 M params, 24.5 GFLOPs), BYTE: MOTA 70.5, IDF1 72.1, IDs 222 (MOT17 validation).
- S8-C40: YOLOX-Nano (0.9 M params, 4.0 GFLOPs), DeepSORT: MOTA 61.4, IDF1 66.8, IDs 212 (MOT17 validation).
- S8-C41: YOLOX-Nano (0.9 M params, 4.0 GFLOPs), BYTE: MOTA 64.4, IDF1 68.4, IDs 161 (MOT17 validation).
- S8-C42: Input size 512 x 928: MOTA 75.0, IDF1 77.6, IDs 200, time 17.9+4.0 ms (detection time + association time; MOT17 validation).
- S8-C43: Input size 608 x 1088: MOTA 75.6, IDF1 76.4, IDs 212, time 21.8+4.0 ms (detection time + association time; MOT17 validation).
- S8-C44: Input size 736 x 1280: MOTA 76.2, IDF1 77.4, IDs 188, time 26.2+4.2 ms (detection time + association time; MOT17 validation).
- S8-C45: Input size 800 x 1440: MOTA 76.6, IDF1 79.3, IDs 159, time 29.6+4.2 ms (detection time + association time; MOT17 validation).
- S8-C46: As stated in the text: detector running time ranges from 17.9 ms to 30.0 ms, association time is all around 4.0 ms; 75.0 MOTA at 45.7 FPS and 76.6 MOTA at 29.6 FPS.
- S8-C47: Training data MOT17 half training set (2.7K images): MOTA 75.8, IDF1 76.5, IDs 205 (MOT17 validation).
- S8-C48: Training data MOT17 + CrowdHuman (22.0K images): MOTA 76.6, IDF1 79.3, IDs 159 (MOT17 validation).
- S8-C49: Training data MOT17 + CrowdHuman + Cityperson and ETHZ (26.6K images): MOTA 76.7, IDF1 79.7, IDs 183 (MOT17 validation).
- S8-C79: ByteTrack is not data hungry, compared with previous methods [33, 34, 65, 85] that require more than 7 data sources to achieve high performance.

## Interpolation and public detector tables
- S8-C50: Interpolation interval No: MOTA 76.6, IDF1 79.3, FP 3358, FN 9081, IDs 159 (MOT17 validation).
- S8-C51: Interpolation interval 10: MOTA 77.4, IDF1 79.7, FP 3638, FN 8403, IDs 150 (MOT17 validation).
- S8-C52: Interpolation interval 20: MOTA 78.3, IDF1 80.2, FP 3941, FN 7606, IDs 146 (MOT17 validation).
- S8-C53: Interpolation interval 30: MOTA 78.3, IDF1 80.2, FP 4237, FN 7337, IDs 147 (MOT17 validation).
- S8-C54: sigma = 20 improves MOTA from 76.6 to 78.3 and IDF1 from 79.3 to 80.2; sigma = max interpolation interval.
- S8-R29: Tracklet interpolation is used in the test sets of MOT17, MOT20 and HiEve under the private detection protocol.
- S8-C55: Public detection protocol: a new trajectory is initialized only when its IoU with a public detection box is larger than 0.8.
- S8-X07: Tracklet interpolation is not used under the public detection protocol.
- S8-C77: Other trackers, MOT17 test set, public detector; format per entry: MOTA, IDF1, HOTA, FP, FN, IDs ("-" as printed): STRN 50.9, 56.0, 42.6, 25295, 249365, 2397; FAMNet 52.0, 48.7, -, 14138, 253616, 3072; Tracktor++v2 56.3, 55.1, 44.8, 8866, 235449, 1987; MPNTrack 58.8, 61.7, 49.0, 17413, 213594, 1185; LPC_MOT 59.0, 66.8, 51.5, 23102, 206948, 1122; Lif_T 60.5, 65.6, 51.1, 14966, 206619, 1189; CenterTrack 61.5, 59.6, 48.2, 14076, 200672, 2583; TMOH 62.1, 62.8, 50.4, 10951, 201195, 1897; ArTIST_C 62.3, 59.7, 48.9, 19611, 191207, 2062; QDTrack 64.6, 65.1, -, 14103, 182998, 2652; SiamMOT 65.9, 63.3, -, 18098, 170955, 3040.
- S8-C56: ByteTrack, MOT17 test set, public detector: MOTA 67.4, IDF1 70.0, HOTA 56.1, FP 9939, FN 172636, IDs 1331.
- S8-C78: Other trackers, MOT20 test set, public detector; format per entry: MOTA, IDF1, HOTA, FP, FN, IDs: SORT 42.7, 45.1, 36.1, 27521, 264694, 4470; Tracktor++v2 52.6, 52.7, 42.1, 6930, 236680, 1648; ArTIST_C 53.6, 51.0, 41.6, 7765, 230576, 1531; LPC_MOT 56.3, 62.5, 49.0, 11726, 213056, 1562; MPNTrack 57.6, 59.1, 46.8, 16953, 201384, 1210; TMOH 60.1, 61.2, 48.9, 38043, 165899, 2342.
- S8-C57: ByteTrack, MOT20 test set, public detector: MOTA 67.0, IDF1 70.2, HOTA 56.4, FP 9685, FN 160303, IDs 680.
