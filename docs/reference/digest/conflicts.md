# Conflicts

No conflict is resolved here. S1 is the authority where S1 and a helper document (S2-S17) disagree.
Order: S1 (requirements and design): CF-001 to CF-038; S1 and a helper document (S1 is the authority): CF-039 to CF-058; Between helper documents: CF-059 to CF-064; S2: CF-065 to CF-072; S3: CF-073 to CF-082; S4: CF-083 to CF-090; S5: CF-091 to CF-103; S6: CF-104 to CF-113; S7: CF-114 to CF-127; S8: CF-128 to CF-135; S9: CF-136 to CF-145; S10: CF-146 to CF-156; S11: CF-157 to CF-174; S12: CF-175 to CF-191; S13: CF-192 to CF-206; S14: CF-207 to CF-215; S15: CF-216 to CF-238; S16: CF-239 to CF-249; S17: CF-250 to CF-259.

| ID | Items | Kind | Statement |
| --- | --- | --- | --- |
| CF-001 | S1-R286, S1-R115, S1-R188, S1-I60, S1-X28 | contradiction | Privacy masks hide property "before detection and recording" (R286), but the recorder copies the high-resolution stream with no new encode (R115), the mask step is after decode of the low-resolution stream (R188), and the evidence package holds the original video (I60). A copied stream has no mask. |
| CF-002 | S1-R131, S1-I66, S1-C71 | contradiction | Large systems and clusters use PostgreSQL (R131); the data table gives SQLite as the only storage for settings, zones, users, jobs, events and tracks (I66, C71). |
| CF-003 | S1-R57, S1-X15, S1-R162, S1-R161, S1-X09, S1-R21, S1-C73 | contradiction | A full disk never stops recording (R57) and saved events are never deleted (X15, X09, R21). New recordings move to another disk only "if there is one" (R162). No rule covers one disk that is full of saved events. |
| CF-004 | S1-R161, S1-C73, S1-X15, S1-X09 | ambiguity | The deletion order ("the oldest event clips", R161) and the 30-day default retention of event clips (C73) state no exception for saved events; X15 and X09 say saved events are never deleted. |
| CF-005 | S1-C80, S1-R321, S1-R308, S1-R309, S1-R312, S1-R320 | contradiction | The live test decides if the project goes past build step 2 (R320). It measures the time of the alert (C80) and records the live stream (R321). The recorder is build step 3 (R309) and alerts are build step 6 (R312); step 2 has neither (R308). |
| CF-006 | S1-R12, S1-R258, S1-C62, S1-C63 | contradiction | Zone types differ: F4 lists zones, fence lines, door areas, window areas and privacy masks (R12); the wizard suggests door, yard and window zones (R258); the rules use "approach area" (C62) and "yard" (C63). |
| CF-007 | S1-X13, S1-R145, S1-D05 | ambiguity | A standby service does not write recordings; only the active copy does (X13). With double recording, two devices record the camera at the same time (R145, D05). The state of the second recorder (active or standby) is not given. |
| CF-008 | S1-R112, S1-R295, S1-X23, S1-I37 | contradiction | One Docker Compose file starts all services on one computer (R112, R295); on a Mac the detection service, the enrichment service and the worker must run as native programs (X23, I37). |
| CF-009 | S1-C11, S1-C26, S1-C27, S1-X10 | ambiguity | No device stays above 80% load for more than 60 seconds while another has free capacity (C11). The coordinator moves only cameras with no active event (X10) and waits 5 minutes before it moves the same camera again (C27). When each candidate camera is blocked, C11 cannot hold. |
| CF-010 | S1-C10, S1-C35, S1-C31, S1-C32, S1-C33 | contradiction | Services run again in less than 10 seconds (hot) or 30 seconds (others) after a device failure (C10, C32, C33). "Time before a switch" can be 3 to 60 seconds (C35). High values break both limits. |
| CF-011 | S1-R10, S1-C42, S1-I42, S1-R115, S1-R121, S1-R120, S1-I10, S1-C17, S1-C22 | ambiguity | Recording is the high-resolution stream only in several places (R10, C42, I42, R115). The recorder "saves both streams from the start" in another (R121, needed for R120 and I10). The scaling figures count 4 Mbps for each camera (C22), not 4 Mbps and 0.5 Mbps (C17). |
| CF-012 | S1-I09, S1-R240, S1-C44, S1-R56 | ambiguity | Recording mode can be "off" (I09); the platform "always records the event" (R240) and the recorder keeps the full clip (C44). The result of an event on a camera with recording off is not given. |
| CF-013 | S1-X36, S1-I49, S1-R279 | ambiguity | A learned routine applies only to approach events and is off in Away and Night by default (X36). An approach event in Home is already "Record only" (I49), so by default a routine has no effect. |
| CF-014 | S1-X06, S1-R102, S1-I13, S1-R135 | ambiguity | The motion and detection services of one camera run on the same device (X06). Overflow sends motion areas to a different device for detection (I13, R135), and a stopped detection service moves its cameras to another copy (R102). It is not stated if X06 permits these cases or if the motion service moves too. |
| CF-015 | S1-R190, S1-R195, S1-C52, S1-I02 | ambiguity | The motion service keeps areas around people "that it already tracks" (R190); the event engine owns tracking (R195, I02). No path for track data back to the motion service is given. |
| CF-016 | S1-R197, S1-R198, S1-R199, S1-C64, S1-C65, S1-C48 | ambiguity | The rule check is step 13 and the head check is step 14 (R197, R198), but the peeking rule needs the head direction for 3 seconds (C64). It is not stated which step decides peeking or when the 8-second rule for a head that is not visible (C65) starts. |
| CF-017 | S1-C53, S1-C21, S1-C50 | ambiguity | The automatic rate is 5 frames per second when nothing is near a zone (C53). The user can set 1 to 30 (C50), and the platform never raises a rate set below 5 (C21, stated for overload only). The idle rate for a setting below 5 is not stated. |
| CF-018 | S1-R44, S1-R54, S1-I64 | ambiguity | Backup contents differ: settings, zones, labels, models (R44); settings, labels, models (R54); settings, users, zones, labels, models, no recordings (I64). |
| CF-019 | S1-R93, S1-R287, S1-R104 | ambiguity | Sound detection is a version 1.0 feature (R93). Audio recording is off by default (R287). It is not stated if sound detection works when audio recording is off, or if sound detection is off by default. |
| CF-020 | S1-C43, S1-C66, S1-R85, S1-R315 | undefined | An event joins an open event if "the same person" was seen on another camera (C43, R85). No method or threshold decides that two cameras saw the same person. |
| CF-021 | S1-R194, S1-R246 | undefined | "Low score" and "impossible size" have no values. Each model has its own score threshold (R246); no value or method to set it is given. |
| CF-022 | S1-R216, S1-D07 | undefined | "Much better image", the trigger to run recognition one more time, has no measure. The balance between "sharpest" and "largest" is not given. |
| CF-023 | S1-R198, S1-C64 | undefined | The service that runs the pose model and the angle that counts as "turned to the window" are not given. |
| CF-024 | S1-C63, S1-R12 | undefined | How the inward direction of a fence line is set is not given. |
| CF-025 | S1-C62 | undefined | "Gets nearer to the door for 1.5 seconds" has no distance measure, and no rule for a short stop or a step back. |
| CF-026 | S1-R196, S1-R238 | undefined | How the position of the feet is found, and what the platform uses when the feet are hidden, is not given. |
| CF-027 | S1-I32 | undefined | The box layout is not given: corner points or center with width and height. Label names are not given. |
| CF-028 | S1-R186, S1-C28, S1-R215 | undefined | The input size of the detection model and the size of the low-resolution stream are not given; 640 x 360 is only an example (C28). |
| CF-029 | S1-C61, S1-R189 | undefined | The formula for the motion level from 0 to 100, and the limits for "small changes" and "full-image light changes", are not given. |
| CF-030 | S1-R158, S1-R159, S1-R160 | undefined | The method, thresholds and interval of the camera check (dark or covered, out of focus, moved), and how the reference images are made and updated, are not given. |
| CF-031 | S1-R157, S1-R156, S1-C12 | undefined | The interval of the event engine check and of the recorder check is not given; both must find a fault in less than 15 seconds (C12). |
| CF-032 | S1-R284, S1-I57, S1-I58, S1-I59 | undefined | The roles owner, user, viewer and guest are used; only the guest role has a permission table. |
| CF-033 | S1-C67, S1-R280, S1-C68 | undefined | "Similar" time, path and duration of a learned routine have no tolerances; "stays longer" and "a different path" have no limits. |
| CF-034 | S1-I05, S1-R22 | undefined | The HTTP API endpoints, MQTT topics and message schemas are not given. |
| CF-035 | S1-C01, S1-C07, S1-R323, S1-R324, S1-R08 | undefined | The first hub device and first training device are not chosen (R323), and the quality targets are not confirmed (R324, R08). The CPU fallback target is 5 frames per second (C01); the default rate is 15 (C07). |
| CF-036 | S1-R15 | undefined | Home, Away and Night modes have schedules; the schedule rules, and the order of priority between a schedule and a manual change, are not given. |
| CF-037 | S1-R115, S1-R149 | undefined | The length of the "short files" is not given. It sets how much video is lost when the main device fails (R149 says usually the last few seconds). |
| CF-038 | S1-I56, S1-R322 | undefined | Open decisions: the license of the YOLO27 family is not confirmed (I56), and the name Yardwarden needs a trademark check (R322). |
| CF-039 | S1-R194, S8-F01, S8-R02, S8-R11 | contradiction | S1 removes results with a low score before tracking. BYTE keeps low score boxes and uses them in the second association. S1 is the authority. |
| CF-040 | S1-R210, S1-C66, S1-C52, S8-C04, S8-C07 | contradiction | S1 rules measure seconds, and a lost person is found again within 30 seconds. ByteTrack keeps a lost track for 30 frames (2 seconds at 15 frames per second). S1 is the authority. |
| CF-041 | S1-C53, S1-C01, S8-R20, S8-C06 | ambiguity | S1 lowers detection to 5 frames per second. S8 states that motion cues fail at low frame rate with large camera motion. No association setting for 5 frames per second is given. S1 is the authority. |
| CF-042 | S1-R158, S1-R159, S11-R02, S11-R21, S11-X07 | contradiction | S1 compares with saved reference images, one set for day and one for night. S11 describes references that are replaced gradually from recent frames and can drift. S1 is the authority. |
| CF-043 | S1-C54, S16-D11, S16-F04, S16-I05, S2-C19 | contradiction | S1 waits 10 milliseconds at most to form a frame group. In Nexus a request can wait for a full duty cycle (example 125 ms). S1 is the authority. |
| CF-044 | S1-R209, S16-R58, S16-D13, S2-R41 | contradiction | S1 drops old frames and uses the newest one. Nexus drops only the requests that prevent a full batch within the latency limit, and keeps the queue order. S1 is the authority. |
| CF-045 | S1-R134, S16-F11, S16-R43 | contradiction | S1 gives a new camera to the device with the most free capacity. Nexus packs load to use the fewest GPUs (best-fit decreasing). S1 is the authority. |
| CF-046 | S1-C27, S1-C11, S16-C31, S16-C32 | contradiction | S1 waits 5 minutes before it moves the same camera again. Nexus plans again each 30-60 s, with a minimum of 10 seconds. S1 is the authority. |
| CF-047 | S1-R01, S1-R16, S1-C53, S15-R02, S15-R18 | contradiction | In S1 the user picks the model, and the rate that the user set is the maximum. Chameleon changes the model, resolution and frame rate automatically for the lowest cost. S1 is the authority. |
| CF-048 | S1-R03, S1-R53, S1-R249, S1-R253, S17-R01, S17-R02, S17-R09 | contradiction | In S1, training is optional, runs on a separate worker, is started or scheduled by the user, and the user approves the new model. Ekya retrains in each window on the same edge server and shares its GPUs with inference. S1 is the authority. |
| CF-049 | S1-R18, S1-R80, S1-R206, S17-R54 | contradiction | In S1 the user makes or corrects the labels. In Ekya a golden model makes the labels. S1 is the authority. |
| CF-050 | S1-R216, S3-R12 | contradiction | S1 runs face recognition on the best frame of a track. S3 uses the feature center of all frames of a video. S1 is the authority. |
| CF-051 | S1-R200, S1-X29, S3-R16 | undefined | S1 uses a "known face" to lower an alert level. Neither S1 nor S3 gives a similarity threshold or a false match limit for a known face. |
| CF-052 | S1-C43, S4-F11, S4-F13 | undefined | S4 gives two distances for person matching across cameras and no match threshold; S1 gives no method. |
| CF-053 | S1-R198, S10-D02, S10-D03, S10-C07, S9-R05 | ambiguity | S1 says "a pose model" finds the head direction. S9 is a body keypoint model with no head angle; S10 is a separate head pose network with yaw, pitch and roll. S10 accepts training crops of at least 320 for both axes; heads in the S1 low-resolution stream are smaller. |
| CF-054 | S1-C30, S1-C31, S1-X19, S14-C02, S14-C09 | ambiguity | S1 uses a signal each second and marks a device as failed after 5 seconds, and uses etcd for votes. Raft examples use an election timeout of 150-300ms. S1 does not state if its times are etcd settings or a separate check. S1 is the authority. |
| CF-055 | S1-D04, S1-I16, S14-R47, S14-R58, S14-D16 | ambiguity | The S1 witness only votes. In Raft a voter stores the log, and its log decides the vote; S14 describes only the opposite, a member that has the log and does not count for majorities. S1 is the authority. |
| CF-056 | S1-I32, S13-I09, S13-I10, S13-X05 | ambiguity | S1 uses one format (label, score, box from 0 to 1). YOLO26 has two output shapes, one with NMS and one without; some runtimes fall back to the one that needs NMS during export. The adapter part that does NMS and scaling is not named. S1 is the authority. |
| CF-057 | S1-C05, S1-C79, S6-F02, S6-F03 | contradiction | S1 counts false alerts for each camera each day. ActEV measures the proportion of time with a false detection (TFA) and missed activities (pMiss). S1 is the authority. |
| CF-058 | S1-R91, S1-R93, S5-R23, S7-X14, S7-X22 | undefined | S1 requires event search by text and sound detection. No model, class list or decision threshold is given in S1, S5 or S7; S7 reports results near random for small objects in CCTV images. |
| CF-059 | S2-D07, S2-F01, S16-X04, S16-F07 | contradiction | Clipper limits the batch latency to the full latency objective. Nexus limits the batch execution cost to half of it, because a request can miss one batch. |
| CF-060 | S13-C137, S12-C13, S12-C30 | contradiction | D-FINE (M) COCO AP is 52.3 in S13 and 55.1 (reported) or 55.0 (FP16) in S12. |
| CF-061 | S13-C137, S12-C10, S12-C20 | contradiction | YOLO11 (M) COCO AP is 51.5 in S13; S12 measures 49.7 (FP32) and 48.3 (FP16) and states that 51.5 is not reproduced in TensorRT (S12-R32). |
| CF-062 | S13-X09, S13-C46, S12-R29, S12-C07 | ambiguity | S13 latency values of Tables S9 and S10 exclude NMS time. S12 states that latency without NMS is an unfair comparison and pauses 200ms between passes. The latencies of S12 and S13 are not directly comparable. |
| CF-063 | S8-D06, S4-F11, S4-F13, S3-D03 | ambiguity | Appearance matching uses cosine similarity in S8, l_2 distance and cosine distance in S4, and the cosine of normalized features in S3. |
| CF-064 | S15-D19, S15-D20, S16-D03, S17-D02, S17-D13 | ambiguity | "Window" and "T" have different meanings in S15 (group of segments; segment length), S16 (part of a frame) and S17 (retraining window). |
| CF-065 | S2-F05, S2-F06 | contradiction | Confidence is the number of models that agree (F05) or the fraction of models that agree (F06). |
| CF-066 | S2-D11, S2-F03, S2-F04 | contradiction | The example given for the loss is a fraction of correct words, which is an accuracy; the update lowers a weight when the loss is high. |
| CF-067 | S2-C09 | contradiction | "Increased by 1.6x" does not match 6K to 11K observations per second (about 1.8x). |
| CF-068 | S2-C12, S2-C14 | contradiction | Linear SVM throughput is nearly 30,000 qps in the text; the figure prints 48386 qps over each model. |
| CF-069 | S2-F01, S2-F04 | undefined | The fixed amount of the additive increase and the value of eta are not given. |
| CF-070 | S2-D08, S2-C16, S2-C19 | undefined | No default for the delayed batching timeout is given; 0 to 4000 us were measured. |
| CF-071 | S2-R45 | ambiguity | "Average value" for a missing prediction does not state the average of what (model history or other models). |
| CF-072 | S2-R21 | ambiguity | The policy is named LRU, but the algorithm is CLOCK, which only approximates LRU. |
| CF-073 | S3-C13, S3-C15 | contradiction | Celeb500K has 50M images (Table 1) or 25M images (text). |
| CF-074 | S3-F01, S3-C02 | contradiction | The bias b_j is printed as an element of R^N, but it is one number for each class. |
| CF-075 | S3-F10, S3-D17 | contradiction | BN layers store the running variance, but eq.8 compares standard deviations; the text prints the symbols without the tilde. |
| CF-076 | S3-F10 | ambiguity | The sum runs from i = 0 to L, which is L + 1 terms for L layers. |
| CF-077 | S3-C07, S3-C12, S3-C37, S3-R09 | ambiguity | The angle to drop noisy samples is 77 degrees, 70 to 80 degrees, or 75 degrees. |
| CF-078 | S3-C04, S3-C79 | contradiction | The angle at the end of training is about 30 degrees in the text and about 35 degrees in the plot. |
| CF-079 | S3-C52 | contradiction | Two rows for PFE give IJB-C 93.3 and 93.25. |
| CF-080 | S3-R16 | undefined | No verification threshold is given; the text says only that the best threshold increases with pose and age gaps. |
| CF-081 | S3-R12, S3-R03 | undefined | It is not stated if features are normalized before or after the feature center is computed. |
| CF-082 | S3-C22, S3-C23 | undefined | The initial learning rate and the reduction factor for VGG2, MS1MV3 and IBUG-500K are not given. |
| CF-083 | S4-F11, S4-F13 | contradiction | Matching uses the l_2 distance (main paper) or the cosine distance (supplement recipe). |
| CF-084 | S4-C16, S4-R28 | contradiction | The learning rate for fine-tuning is reduced in steps (main paper) or by cosine annealing (supplement recipe). |
| CF-085 | S4-C06, S4-C37, S4-C60 | ambiguity | OSNet has 2.2M parameters and 978.9M Mult-Adds, or 2.7M and 1511M in the ImageNet table (other input size and classifier). |
| CF-086 | S4-C05, S4-R17, S4-I07 | ambiguity | "256 x 128" does not state which number is the height. |
| CF-087 | S4-F11, S4-F13, S4-R32 | undefined | No match threshold and no feature normalization rule are given. |
| CF-088 | S4-R14 | undefined | The label smoothing value is not given. |
| CF-089 | S4-F14, S4-F15 | undefined | L_ID is not defined in the paper. |
| CF-090 | S4-R44, S4-C75 | contradiction | The fused model is called the best, but on Duke R1 it has 89.0 and model-2 has 89.6. |
| CF-091 | S5-C89, S5-C90 | contradiction | ESC-50 accuracy of Freeze_L1 and Freeze_L3 is 0.908 and 0.918 in the table, and the opposite in the text. |
| CF-092 | S5-C92, S5-C93 | contradiction | DCASE 2019 accuracy of Freeze_L1 is 0.589 in the table and 0.689 in the text. |
| CF-093 | S5-C105, S5-C73, S5-C75 | contradiction | The text says ResNet38 has fewer multi-adds than CNN14; the table gives 48.962 and 42.220 (x10^9). |
| CF-094 | S5-C106, S5-C76, S5-C83 | contradiction | The text says ResNet54 has the most multi-adds; the table gives more for Res1dNet51 (61.833 against 54.563, x10^9). |
| CF-095 | S5-I15, S5-C71, S5-C85 | contradiction | The figure axis unit is million; the table unit is x10^9. |
| CF-096 | S5-I16, S5-C66, S5-C67, S5-C68, S5-C81, S5-C82, S5-C83 | contradiction | The figure labels are LeeNet18, Res1dNet30 and Res1dNet44; the tables use LeeNet24, Res1dNet31 and Res1dNet51. |
| CF-097 | S5-I03, S5-I04, S5-I05, S5-I06, S5-I13 | ambiguity | The input is 1000 frames in the architecture tables and 1001 frames in the text. |
| CF-098 | S5-C59 | ambiguity | ResNet22 has d-prime 0.270 with AUC 0.973; models with the same AUC have about 2.73. |
| CF-099 | S5-C04, S5-I04, S5-I05 | contradiction | The 10- and 14-layer CNNs "consist of 4 and 6 convolutional layers" in the text; the table has 4 and 6 blocks of two layers. |
| CF-100 | S5-F01 | ambiguity | The parentheses of the loss are not balanced as printed. |
| CF-101 | S5-C18, S5-C19, S5-C20 | ambiguity | Ranks 250th to 260th and 517th to 527th are 11 ranks, but 10 classes are listed. |
| CF-102 | S5-R08, S5-F04, S5-F05, S5-R17, S5-D16 | undefined | The dropout rate, the Beta parameters of mixup, the frequency and time mask sizes, and the d-prime formula are not given. |
| CF-103 | S5-F03, S5-I12 | undefined | The number of channels C and of frequency bins F of the Wavegram are not given. |
| CF-104 | S6-C07, S6-C31 | contradiction | GPS trackpoints: over three million, or over 2.7 million. |
| CF-105 | S6-C02, S6-C06, S6-C09, S6-C18, S6-C23 | ambiguity | The number of cameras is 38 (recorded), 29 (released) and 28 (unique fields of view); the relation is not stated. |
| CF-106 | S6-C04, S6-C08 | contradiction | Released ground-camera data is 306 hours or 328 hours. |
| CF-107 | S6-C11 | ambiguity | The average number of samples (1200) is above the range 5-750, because the two values cover different data. |
| CF-108 | S6-C36 | ambiguity | The track type percentages add to 99.92%. |
| CF-109 | S6-C35 | undefined | The unit of the mean box area is not given. |
| CF-110 | S6-R21, S6-R22 | undefined | The threshold number of annotation iterations and the agreement limit are not given. |
| CF-111 | S6-F02, S6-F03 | undefined | pMiss and TFA are given in words only; the denominators and the rule for a match are not given. |
| CF-112 | S6-C38, S6-I09 | ambiguity | The text gives nine teams and a baseline; the legend has 11 entries, one of them a NIST test. |
| CF-113 | S6-D04, S6-C28 | undefined | EO is used but not expanded. |
| CF-114 | S7-C12, S7-C147 | contradiction | The vocabulary size is 49,152 or 49408. |
| CF-115 | S7-C45, S7-C144 | contradiction | Zero-shot CLIP on ImageNet-A is 77.1 or 77.2. |
| CF-116 | S7-C29, S7-C130 | contradiction | Zero-shot STL10 accuracy is 99.3% or 99.4. |
| CF-117 | S7-C92, S7-I16 | contradiction | The Country211 training set is 43,200 images; 211 countries with 200 photos each is 42,200. |
| CF-118 | S7-C133 | contradiction | Country211 zero shot 5.2 against 5.3 is printed as +0.1; the other rows need -0.1. |
| CF-119 | S7-C86, S7-C194 | contradiction | FER2013 has 8 classes (Table 9) or 7 (Figure 21). |
| CF-120 | S7-C73, S7-C194 | contradiction | Food-101 has 102 classes (Table 9) or 101 (Figure 21). |
| CF-121 | S7-C27, S7-C120, S7-C130 | contradiction | The KITTI difference is -34.0 in Figure 5; the tables give 21.9 - 67.1 = -45.2. |
| CF-122 | S7-C64, S7-C62 | ambiguity | For ages over 70, 0% of images go to crime-related classes in the text; Table 7 gives 10.4 for crime-related and non-human together. |
| CF-123 | S7-C51, S7-C53 | ambiguity | The number of data sets with a significant effect of overlap is 2 (after Bonferroni correction) or 5 to 6 (without). |
| CF-124 | S7-X03, S7-C149, S7-C16, S7-F07, S7-F12 | ambiguity | "Temperature" is the divisor (0.07), the learned log value t, or the logit multiplier (maximum 100). |
| CF-125 | S7-R25, S7-D06, S7-C69 | contradiction | The 336-pixel ViT-L/14 is "pre-trained" for one more epoch, or "fine-tuned". |
| CF-126 | S7-C13, S7-I08 | ambiguity | It is not stated if the maximum length of 76 includes the [SOS] and [EOS] tokens. |
| CF-127 | S7-C50, S7-D18 | undefined | "Dirty" is not defined; the defined subsets are Overlap, Clean and All. |
| CF-128 | S8-C29, S8-C30 | contradiction | ByteTrack on HiEve is MOTA 61.7 and IDF1 63.1 (table) or 61.3 and 62.9 (text). |
| CF-129 | S8-C45, S8-C46 | contradiction | The longest detector time is 29.6 ms (table) or 30.0 ms (text). |
| CF-130 | S8-F02, S8-R15, S8-C04, S8-C07 | contradiction | Algorithm 1 deletes unmatched tracks at once; the text keeps them for 30 frames. |
| CF-131 | S8-F01 | ambiguity | A box with a score equal to tau goes to the low score group in Algorithm 1; the text does not state this case. |
| CF-132 | S8-C05, S8-R22, S8-D13, S8-I02 | undefined | The algorithm has one threshold tau (0.6). The analysis uses tau_high and tau_low; the value of tau_low is not given. |
| CF-133 | S8-C06, S8-R09, S8-R11 | ambiguity | It is not stated if the IoU limit of 0.2 applies to the first association, the second, or both. |
| CF-134 | S8-X04, S8-R08 | ambiguity | The Kalman filter is a step of Algorithm 1 but is not used on BDD100K; the replacement for the second association is not given. |
| CF-135 | S8-R08, S8-D05 | undefined | The Kalman filter state and noise values are not given. |
| CF-136 | S9-F05 | ambiguity | The denominator index is printed r_l, but the sum runs over k. |
| CF-137 | S9-F03, S9-F02, S9-R18 | ambiguity | K has three meanings: upper limit of a sum, a linear transformation, and the number of frames between detections. |
| CF-138 | S9-F01, S9-F02, S9-F03, S9-F04, S9-F05 | ambiguity | phi has two meanings: activation function and distance metric. |
| CF-139 | S9-F01, S9-F02 | undefined | X, n and the weight matrices are not defined. |
| CF-140 | S9-C166, S9-C87, S9-C150, S9-C156 | contradiction | RTMPose-s at 256x192 has 0.42 GFLOPs or 0.68 GFLOPs. |
| CF-141 | S9-C79, S9-C156 | contradiction | RTMPose-s has AP 71.1 or 71.2. |
| CF-142 | S9-C94, S9-C95, S9-C128 | contradiction | MoveNet single-person AP is 53.6 and 64.8 (table) or 66.3 and 77.4 (figure). |
| CF-143 | S9-C43, S9-C28, S9-C29, S9-C30 | contradiction | The temperature change gives 71.9% to 72.7% in the text; the figure has a step at 72.2 between these values. |
| CF-144 | S9-C01, S9-C05, S9-C158, S9-C39 | ambiguity | RTMPose-m has 75.8% AP with flipping and 75.3 in the tables; the tables do not state the flip setting. |
| CF-145 | S9-R18, S9-R19, S9-C18, S9-C19 | undefined | The detection interval K, the pose NMS threshold, the OneEuro filter parameters, the unit of the rotation factor and the weak rotation range are not given. |
| CF-146 | S10-C33, S10-C11, S10-C13 | contradiction | The BIWI pitch error is reduced by 33% in the text; 5.32 to 3.87 is about 27%. |
| CF-147 | S10-C36 | ambiguity | "By a margin of more to 10%" is not clear. |
| CF-148 | S10-C15, S10-C18 | contradiction | One method is named MFDNet and MDFNet. |
| CF-149 | S10-F12 | ambiguity | The sum runs from 0 to N (N + 1 terms) with a factor 1/N; the symbols are not defined. |
| CF-150 | S10-F10, S10-F11 | undefined | The treatment of the angle wrap-around, and how the error is averaged over angles and vectors, are not given. |
| CF-151 | S10-F09 | undefined | Clamping of the inverse cosine argument and the unit of the loss are not given. |
| CF-152 | S10-I02, S10-I03, S10-R03 | undefined | The Euler angle convention (axis order and signs) is not given. |
| CF-153 | S10-I08 | undefined | The input image size and normalization are not given. |
| CF-154 | S10-C07 | undefined | The unit of the minimum head size 320 is not given. |
| CF-155 | S10-C09 | ambiguity | The word "rate" is missing in "learning of 1e^{-4}". |
| CF-156 | S10-R04, S10-R05 | undefined | The crop margin and the augmentation values, except rotation, are not given. |
| CF-157 | S11-F17, S11-F18 | contradiction | Eq.18 has the superscript k1, but the text describes feature k2. |
| CF-158 | S11-F23, S11-F24, S11-F25 | contradiction | The moving average coefficients are theta_i or phi_i. |
| CF-159 | S11-F26 | contradiction | The unit root condition uses alpha_i, but the equation uses psi_i. |
| CF-160 | S11-F07, S11-F12 | contradiction | Eq.7 centers the sum on the maximum bin value; eq.12 centers it on the position (argmax), and centers the background sum on the image peak. |
| CF-161 | S11-F08 | ambiguity | The sum has n + 1 terms with a factor 1/n. |
| CF-162 | S11-F09, S11-F11, S11-F15 | ambiguity | The sums use signed differences, so positive and negative changes cancel; the text calls them differences only. |
| CF-163 | S11-F05, S11-F07, S11-F11, S11-F12, S11-F13, S11-D16 | undefined | The values of x, K, n, the moving average coefficient and the strong edge threshold are not given. |
| CF-164 | S11-C21, S11-C29, S11-C30 | contradiction | b2 and k2 need 2.19 MA parameters on average in the text; Table II gives 2.92 for each. |
| CF-165 | S11-C18, S11-C22, S11-C27 | contradiction | The mean of 4.79 AR terms is given for b3 and e4; Table II gives 4.79 for b3 and 4.46 for e4. |
| CF-166 | S11-C35, S11-C42 | contradiction | The p-value of b3 against k2 is 1xe-4 or 0.000. |
| CF-167 | S11-R37, S11-C64, S11-C71 | contradiction | b2 has "the least number of false positives" for covered tampering, but k1 has 0. |
| CF-168 | S11-R38, S11-C78, S11-C80 | contradiction | e2 "produces the lowest false positives" for defocussed tampering, but e4 has 0. |
| CF-169 | S11-R40, S11-C93, S11-C101 | contradiction | b1 "produces the least number of false positives" for unified detection, but k1 has 0. |
| CF-170 | S11-C71, S11-C80, S11-C101 | ambiguity | The f1 score for no detection is "-" or 0.0. |
| CF-171 | S11-R54, S11-C67, S11-C68, S11-C69, S11-C77, S11-C78, S11-C79 | contradiction | The text says defocussed detection gives many more false positives than covered detection; for e1, e2 and e3 the table gives fewer. |
| CF-172 | S11-R24, S11-R48 | contradiction | The ARIMA parameters are estimated with maximum likelihood or with gradient descent. |
| CF-173 | S11-R55, S11-R34 | contradiction | e2 has the highest capability to capture deviations, but the largest deviation is k1 for covered and b3 for moved tampering. |
| CF-174 | S11-X09, S11-D16, S11-F15 | ambiguity | e2 is an image-size feature and e3 is a number, but the two are computed in the same way. |
| CF-175 | S12-D11, S12-C87 | contradiction | The batch size against LW-DETR is larger, smaller, or the same. |
| CF-176 | S12-C57, S12-C61, S12-C66, S12-C178, S12-C181, S12-C184 | contradiction | Parameters and GFLOPS of the same RF100-VL models differ between Table 4 and Table 17 (the AP is the same); S12-C58, S12-C62, S12-C67 and S12-C179, S12-C182, S12-C185 have the same difference. |
| CF-177 | S12-C31, S12-C79, S12-C94 | contradiction | RF-DETR (M) has 78.8 GFLOPS (Table 2) or 64.8 (Table 5) with the same parameters and latency. |
| CF-178 | S12-C29, S12-C70 | contradiction | LW-DETR (M) has 83.9 or 83.7 GFLOPS. |
| CF-179 | S12-C71, S12-C81 | contradiction | LW-DETR (M) with Gentler Hyperparameters has AP 51.6 or 52.3. |
| CF-180 | S12-C72, S12-C82 | contradiction | The same model with the DINOv2 backbone has AP 53.6 or 54.3. |
| CF-181 | S12-C202, S12-C203 | contradiction | The gain over FastInst is 4.4% or 5.4%. |
| CF-182 | S12-C204, S12-C205 | contradiction | The gain of DINOv2 over CAEv2 is 2% or 2.4%. |
| CF-183 | S12-C134, S12-C157 | contradiction | D-FINE XL has 62M parameters and 202 GFLOPS, or 59.3 (no unit) and 76.8. |
| CF-184 | S12-C08, S12-C45 | contradiction | The value 0.01 is a confidence threshold or an NMS threshold. |
| CF-185 | S12-C116, S12-C117, S12-C118, S12-C25 | contradiction | FLOPs are printed in M in Table 9 and in GFLOPS in Table 2 for the same values. |
| CF-186 | S12-C107, S12-C109, S12-C110, S12-C114, S12-C115 | ambiguity | Removal of "the final decoder layer" gives 10% less latency and 2 mAP less; it is not stated which layer count this is, and the step from 6 to 5 layers does not match. |
| CF-187 | S12-C88 | ambiguity | "Clip all gradients greater than 0.1" does not state clipping by value or by norm. |
| CF-188 | S12-X11, S12-R42 | contradiction | RF-DETR is "scheduler-free", but an EMA scheduler is necessary. |
| CF-189 | S12-X04, S12-C91, S12-R25 | ambiguity | Augmentations are limited to flips and crops, but multi-scale resize (0.5 to 1.5) is also used. |
| CF-190 | S12-I08, S12-C92 | undefined | The set of values for each NAS knob is not given; only the selected configurations are. |
| CF-191 | S12-C86, S12-C87, S12-C89, S12-R42 | undefined | The optimizer, the number of epochs and the EMA values are not given. |
| CF-192 | S13-C10, S13-C11, S13-C134, S13-I08, S13-I24 | contradiction | topk of the one-to-one path is 7, 8 or 5 (table S7), or 1 (figure S2). The meaning of the config field `topk` is not given. |
| CF-193 | S13-C21, S13-C103, S13-C133, S13-R33 | contradiction | The one-to-many weight goes from 0.8 to 0.1 and is fixed; the config tables give `o2m` 0.10, 1.00 or 0.71. |
| CF-194 | S13-C100, S13-C101, S13-C102, S13-C130, S13-C131, S13-C132, S13-R08 | undefined | `muon_w`, `sgd_w` and `cls_w` have no definition; the first two do not always add to 1. No MuSGD formula is given. |
| CF-195 | S13-I09 | undefined | The order and unit of the 6 output values are not given. |
| CF-196 | S13-I10 | undefined | The input size that gives 8400 is not stated. |
| CF-197 | S13-I24, S13-R04, S13-R05, S13-R15, S13-R25 | contradiction | The one-to-many head is "train-only" in the figure; the text uses it at inference with NMS. |
| CF-198 | S13-R17, S13-R28 | ambiguity | The training has three stages (YOLOE) or four stages (YOLOE-26). |
| CF-199 | S13-I15, S13-R19 | ambiguity | The default text encoder is MobileCLIP (Table 12) or MobileCLIP2 (model text). |
| CF-200 | S13-C48, S13-C143, S13-C144 | contradiction | The YOLO11s segmentation baseline has mask AP 32.0 (Table 8) or 37.8 (Table S9); 32.0 is the value of YOLO11n-seg. |
| CF-201 | S13-C01, S13-C41, S13-C45, S13-D13 | ambiguity | The headline 40.9-57.5 mAP is the result with NMS; the NMS-free default gives 40.1 to 56.9. |
| CF-202 | S13-C02, S13-C162 | ambiguity | The headline 40.6 AP is the result with NMS; the end-to-end result is 39.5. |
| CF-203 | S13-C12, S13-F13 | contradiction | The angle range of the earlier OBB models is (0, 90 deg], but eq.12 gives -45 to 135 degrees. |
| CF-204 | S13-C18, S13-C70, S13-C105 | ambiguity | Models are trained in end-to-end mode, but the pretraining table has no value for `end2end`. |
| CF-205 | S13-I26 | undefined | It is not stated if the YOLO26 pose head still has a visibility output. |
| CF-206 | S13-C166 | contradiction | The total AP^m of YOLOE-26m (23.8) is below each of its three parts (24.2, 25.6, 29.4). |
| CF-207 | S14-R15, S14-R80 | contradiction | A server always updates its term when it sees a higher term, or it ignores a RequestVote and does not update its term when it heard from a leader recently. |
| CF-208 | S14-F01, S14-I14 | ambiguity | "Index of last new entry" is not defined for a heartbeat, which has no entries. |
| CF-209 | S14-R22, S14-C09 | undefined | No heartbeat interval is given; the tests used half of the minimum election timeout. |
| CF-210 | S14-X24, S14-X03 | undefined | Client interaction and log compaction are not in this paper. |
| CF-211 | S14-I52, S14-X07 | ambiguity | The proof names the "Log Completeness Property"; the paper defines Leader Completeness and Log Matching. |
| CF-212 | S14-R90 | ambiguity | "Upper-left box" does not name the box; the server rules have their own box in the figure. |
| CF-213 | S14-I55, S14-R100, S14-X22 | contradiction | C_new can act alone when its entry is created (figure), or when it is committed (text). |
| CF-214 | S14-R118, S14-I42, S14-I43 | contradiction | The text cites Figure 8(d) for an entry that is committed indirectly; this case is Figure 8(e). |
| CF-215 | S14-R119 | undefined | alpha is not defined. |
| CF-216 | S15-D11, S15-D12, S15-D22, S15-D23 | contradiction | The box-based and label-based conditions in §2.2 are the opposite of the descriptions in §6.2. |
| CF-217 | S15-F03, S15-I03, S15-R24 | contradiction | The last segment of a window is w(l+1)-1 or wl+l-1. |
| CF-218 | S15-C03, S15-C36 | contradiction | The method uses 30-50% of the resources, or 30-50% less. |
| CF-219 | S15-C31, S15-C32, S15-C33, S15-C34, S15-C47 | contradiction | The text names groups A, B, D for lower cost and C for +119% accuracy; in the table the +119% group is B. |
| CF-220 | S15-F14, S15-R33, S15-D05, S15-D14, S15-D15, S15-F02 | ambiguity | The accuracy must be greater than the threshold, or greater than or equal to it. |
| CF-221 | S15-R25, S15-R23 | ambiguity | Algorithm 2 refers to Profile "in line 4"; Profile is in the first lines of Algorithm 1, and no line of Algorithm 2 has it. |
| CF-222 | S15-C14, S15-C60 | contradiction | The one-time policy profiles the first 10 seconds; the caption of Figure 5 says 20 minutes, and its axes end at 100 and 60 seconds. |
| CF-223 | S15-C18, S15-C60, S15-C61 | contradiction | The text says Figure 5b permits a lower frame rate; the caption and plot show low accuracy at 1 fps in 5b and waste in 5a. |
| CF-224 | S15-C17, S15-C54 | contradiction | The saving is over 10x or up to 10x. |
| CF-225 | S15-C16 | ambiguity | "0.7 and 0.8, respectively" does not name the two items. |
| CF-226 | S15-C65, S15-D20, S15-C23, S15-C15 | ambiguity | T is the segment length in seconds; Figure 12 uses T for the number of segments. |
| CF-227 | S15-I05, S15-R33 | ambiguity | Profile returns the best configurations "in descending order", but Algorithm 3 sorts by resource use and keeps the cheapest k. |
| CF-228 | S15-F07, S15-F08, S15-F09, S15-F10, S15-F13 | ambiguity | n is the number of values for each knob, or the number of knobs. |
| CF-229 | S15-R39 | ambiguity | "The former but not the latter optimization" does not name the optimizations. |
| CF-230 | S15-I02, S15-C08, S15-C09, S15-C10 | contradiction | Pipeline B has four knobs in the figure (box size, classifier, resolution, frame rate) and two knobs with 20 configurations in the text. |
| CF-231 | S15-C06, S15-C20, S15-C22, S15-I01 | contradiction | Examples use 1280p, 800p and 1200p; the list of image sizes for Pipeline A stops at 960p and does not have them. |
| CF-232 | S15-C09, S15-C59 | contradiction | Pipeline B has four classifier models; the plot has five points. |
| CF-233 | S15-R36, S15-X07 | undefined | The lower default knob values are not given. |
| CF-234 | S15-F03, S15-C38, S15-C39 | undefined | No default for the window length w or the set size k is given; good values are 3-5 segments and about 5. |
| CF-235 | S15-R29, S15-R31 | undefined | The deviation limit, the number of rounds and the smallest group size are not given. |
| CF-236 | S15-D12 | undefined | "Sufficient spatial overlap" has no value. |
| CF-237 | S15-F14, S15-R23 | undefined | The result when no configuration meets the threshold is not given. |
| CF-238 | S15-F01 | undefined | The F1 score for a frame with no objects is not given. |
| CF-239 | S16-X08, S16-X10 | contradiction | Throughput does not decrease with batch size, but latency for each input is also said not to decrease; the two are opposite. |
| CF-240 | S16-C39, S16-C40 | contradiction | The throughput with features off is 2413 or 2143 req/s. |
| CF-241 | S16-F16, S16-F23, S16-F29, S16-F33 | ambiguity | The duty cycle is the sum of batch latencies, or the time to collect a batch (b/r); the merge rule needs the sum to be no more than the duty cycle. |
| CF-242 | S16-F16 | undefined | t_ij is not defined; the assignment variable is s_ij. |
| CF-243 | S16-F19, S16-F21, S16-F22 | contradiction | The function is named ScheduleResidule or ScheduleResidue. |
| CF-244 | S16-F22, S16-F26, S16-F27, S16-F28, S16-F29 | undefined | MergeNodes is called, but only described in words for two sessions. |
| CF-245 | S16-F28 | ambiguity | The limit for session S_1 is printed L_i. |
| CF-246 | S16-F30, S16-F07 | ambiguity | The query split sums single batch latencies; the session rule uses two times the batch latency as the worst case. |
| CF-247 | S16-R50, S16-R30 | undefined | "Overloaded" and "large changes in workload" have no limits. |
| CF-248 | S16-C05 | ambiguity | "A maximal request rate of over 98.7%" does not state a percentage of what. |
| CF-249 | S16-C56, S16-C63 | contradiction | The lowest gain is for mixed requests in the text; the figure gives the lowest gain for mixed SLOs with Inception. |
| CF-250 | S17-C38, S17-C39, S17-C40, S17-C42, S17-C68 | contradiction | Capacity at accuracy 0.75 in Table 2 does not match Figure 6: Uniform (Config 1, 50%) reaches 0.75 with 6 streams at 2 GPUs (table: 2), and Ekya has 0.74 with 8 streams (table: 8). The figure values are read from the plot. |
| CF-251 | S17-C47, S17-C71 | ambiguity | The text compares with baselines at 16 GPUs; the figure stops at 8 GPUs. |
| CF-252 | S17-C72 | contradiction | The setup is 4 GPUs, but the figure shows 2 to 8 GPUs. |
| CF-253 | S17-C36, S17-C52 | contradiction | The scheduler time is 9.4s or 9.5 seconds. |
| CF-254 | S17-C27, S17-R41, S17-X21 | ambiguity | The result is stated to be within one step of the optimum, but the loop stops at the first step with no gain; this holds only if accuracy always increases with resources. |
| CF-255 | S17-R26, S17-R47 | contradiction | GPU time is scaled in proportion to the allocation, or with an offline profile for sub-linear scaling. |
| CF-256 | S17-R68, S17-R69 | undefined | The result when no inference configuration meets a_MIN and the allocation is not given. |
| CF-257 | S17-R70, S17-R71, S17-I03, S17-X02 | ambiguity | PickConfigs tests only retraining configurations; the choice of no retraining (an empty configuration) is not in the algorithm. |
| CF-258 | S17-I15, S17-C32, S17-C70 | ambiguity | The second detector is named SSD or SSDLite. |
| CF-259 | S17-C30, S17-C24, S17-D17, S17-R34, S17-R50 | undefined | The dropped fraction, a value for a_MIN (only an example), the value of delta, fair_allocation() and the curve model are not given. |
