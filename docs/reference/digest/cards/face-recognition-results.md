# face-recognition-results

ArcFace accuracy tables, thresholds in ablations, inversion results. Locators: `sources/<ID>.md`.

## Data set statistics
- S3-C16: IBUG-500K composition: gender male 64.7%, female 35.3%; race Caucasian 57.6%, African 17.5%, Asian 15.1%, Indian 9.8%
- S3-C64: IBUG-500K histograms, no point values printed; peaks are approximate, read from the plots: (c) image numbers vs. yaw angle, axis -90 to 90, peak ~0; (d) image numbers vs. age, axis 10 to 90, peak ~27; (e) identity numbers vs. image numbers per identity, axis 0 to 150, highest in the first bin (~0 to 6) and decreasing
- S3-C17: LFR2019-Image: 274K images from the 5.7K LFW identities and 1.58M distractors from Flickr; LFR2019-Video: 200K videos of 10K identities, each video 1 to 30 seconds
- S3-R21: Both the LFR2019-Image dataset and the LFR2019-Video dataset are manually cleaned to ensure the unbiased evaluation of different face recognition models.

## Ablations
- S3-C26: [CASIA, ResNet50] accuracy % LFW, CFP-FP, AgeDB: ArcFace (0.4) 99.53, 95.41, 94.98; ArcFace (0.45) 99.46, 95.47, 94.93; ArcFace (0.5) 99.53, 95.56, 95.15; ArcFace (0.55) 99.41, 95.32, 95.05
- S3-C27: [CASIA, ResNet50] accuracy % LFW, CFP-FP, AgeDB: SphereFace [13] 99.42, -, -; SphereFace (1.35) 99.11, 94.38, 91.70; CosFace [14] 99.33, -, -; CosFace (0.35) 99.51, 95.44, 94.56; CM1 (1, 0.3, 0.2) 99.48, 95.12, 94.38; CM2 (0.9, 0.4, 0.15) 99.50, 95.24, 94.86
- S3-C28: [CASIA, ResNet50] accuracy % LFW, CFP-FP, AgeDB: Softmax 99.08, 94.39, 92.33; Norm-Softmax (s = 64) 98.56, 89.79, 88.72; Norm-Softmax (s = 20) 99.20, 94.61, 92.65; Norm-Softmax+Intra 99.30, 94.85, 93.58; Norm-Softmax+Inter 99.22, 94.73, 92.94; Norm-Softmax+Intra+Inter 99.31, 94.88, 93.76; Triplet (0.35) 98.98, 91.90, 89.98
- S3-C29: [CASIA, ResNet50] accuracy % LFW, CFP-FP, AgeDB: ArcFace+Intra 99.45, 95.37, 94.73; ArcFace+Inter 99.43, 95.25, 94.55; ArcFace+Intra+Inter 99.43, 95.42, 95.10; ArcFace+Triplet 99.50, 95.51, 94.40
- S3-C30: Best margins observed: ArcFace 0.5; SphereFace 1.35; CosFace 0.35
- S3-R22: The combined margin framework (eq.4, e.g. CM1 and CM2) leads to better performance than individual SphereFace and CosFace but is upper-bounded by the performance of ArcFace.
- S3-C31: Best scale for Norm-Softmax: s = 20; s = 64 gives obvious performance drops on CFP-FP and AgeDB
- S3-R23: Combining the Norm-Softmax with the intra-class loss improves the performance on CFP-FP and AgeDB.
- S3-R24: Combining the Norm-Softmax with the inter-class loss only slightly improves the accuracy.
- S3-R25: Employing a margin penalty within triplet samples is less effective than inserting a margin between samples and centers as in ArcFace.
- S3-R13: Adding Intra-loss, Inter-loss or Triplet-loss to ArcFace gives no obvious improvement.
- S3-C32: [MS1MV0, ResNet50] TPR@FPR=1e-4 % IJB-B, IJB-C: (1) K=1 87.87, 90.27; (2) K=3 91.70, 93.72; (3) K=3, softmax pooling 91.53, 93.55; (4) K=5 91.47, 93.62; (5) K=10 63.84, 67.94
- S3-C33: [MS1MV0, ResNet50] TPR@FPR=1e-4 % IJB-B, IJB-C: (6) K = 3 ↓ 1, drop > 70° 94.44, 95.91; (7) K = 3 ↓ 1, drop > 75° 94.56, 95.92; (8) K = 3 ↓ 1, drop > 80° 94.04, 95.74; (9) K = 3 ↓ 1, drop > 85° 93.33, 95.10; (10) K=3, regularizer 91.53, 93.64
- S3-C34: [MS1MV0, ResNet50] TPR@FPR=1e-4 % IJB-B, IJB-C: (11) Co-mining 91.80, 93.82; (12) NT 91.57, 93.65; (13) NR 91.58, 93.60
- S3-C35: [ResNet50] TPR@FPR=1e-4 % IJB-B, IJB-C: (14) MS1MV3, K=1 95.13, 96.50; (15) MS1MV3, K=3 94.84, 96.35; (16) MS1MV3, K = 3 ↓ 1 94.87, 96.43; (17) Celeb500K, K=1 90.96, 92.15; (18) Celeb500K, K=3 93.76, 94.90; (19) Celeb500K, K = 3 ↓ 1 95.65, 96.91
- S3-R26: The sub-center ablation uses TPR@FPR=1e-4 on IJB-C as the metric because it "is more objective and less affected by the noise within the test data".
- S3-C36: Selected number of sub-centers K = 3
- S3-R27: K = 3 is selected "considering the GPU memory consumption".
- S3-X06: Too large K undermines intra-class compactness and decreases accuracy (IJB-C from 93.72% at K=3 to 67.94% at K=10).
- S3-R29: "noise tolerance and intra-class compactness should be balanced during training" (conclusion from the accuracy decrease with too many sub-centers).
- S3-R14: Nearest sub-center assignment uses max pooling, which is slightly better than softmax pooling (93.72% vs. 93.55%) and more efficient.
- S3-C37: Selected threshold for dropping high-confident noisy samples: 75°; performance is not very sensitive to it: TPR@FPR=1e-4 on IJB-C, [MS1MV0, ResNet50], K = 3 ↓ 1: 70° 95.91%, 75° 95.92%, 80° 95.74%
- S3-C38: On MS1MV3 the 75° threshold removes 4.18% hard samples with only a slight performance decrease
- S3-R15: LFW and YTF performance is reported with the "unrestricted with labelled outside data" protocol.
- S3-C39: Accuracy saturation of margin-based softmax methods: around 99.8% on LFW and 98.0% on YTF
- S3-R16: Pose and age gaps significantly increase the angles between positive pairs, so the best threshold for face verification increases and there are more confusion regions on the histogram.

## Benchmarks
- S3-C40: Accuracy % LFW, YTF (#Image): IBUG500K, R100, BroadFace (11.96M) 99.83, 98.03; MS1MV3, R100, ArcFace (5.1M) 99.83, 98.02; IBUG500K, R100, ArcFace (11.96M) 99.83, 98.01
- S3-C41: Accuracy % LFW, YTF (#Image): DeepID (0.2M) 99.47, 93.20; Deep Face (4.4M) 97.35, 91.4; VGG Face (2.6M) 98.95, 97.30; FaceNet (200M) 99.63, 95.10; Baidu (1.3M) 99.13, -; Center Loss (0.7M) 99.28, 94.9; Range Loss (5M) 99.52, 93.70; Marginal Loss (3.8M) 99.48, 95.98; SphereFace (0.5M) 99.42, 95.0; SphereFace+ (0.5M) 99.47, -; CosFace (5M) 99.73, 97.6; RegularFace (3.1M) 99.61, 96.7; UniformFace (6.1M) 99.8, 97.7; DAL (0.5M) 99.47, -; FTL (5M) 99.55, -; Fair Loss (0.5M) 99.57, 96.2; Unequal-training (0.55M) 99.53, 96.04; Noise-Tolerant (1M noisy) 99.72, 97.36; AdaptiveFace (5M) 99.62, -; AFRN (3.1M) 99.85, 97.1; PFE (4.4M) 99.82, 97.36; DUL (3.6M) 99.78, 96.78; RDCFace (1.7M) 99.80, 97.10; HPDA (5M) 99.80, -; URFace (5M) 99.78, -; CircleLoss (3.6M) 99.73, 96.38; GroupFace (5.8M) 99.85, 97.8; BioMetricNet (3.8M) 99.80, 98.06; BroadFace (5.8M) 99.85, 98.0
- S3-C42: Accuracy % CFP-FP, CPLFW, AgeDB, CALFW: MS1MV3, R100, ArcFace 98.79, 93.21, 98.23, 96.02; IBUG500K, R100, ArcFace 98.87, 93.43, 98.38, 96.10
- S3-C43: Accuracy % CFP-FP, CPLFW, AgeDB, CALFW: Center Loss -, 77.48, -, 85.48; SphereFace -, 81.40, -, 90.30; VGGFace2 -, 84.00, -, 90.57; MV-Softmax 98.28, 92.83, 97.95, 96.10; Search-Softmax 95.64, 89.50, 97.75, 95.40; FaceGraph 96.90, 92.27, 97.92, 95.67; CurricularFace 98.36, 93.13, 98.37, 96.05
- S3-C44: Angle histograms for [IBUG-500K, ResNet100, ArcFace], axis 0 to 120 degrees, no numeric threshold printed; approximate peaks read from the plots: LFW positive ~43°, negative ~90°; YTF positive ~50°, negative ~90°; CFP-FP positive ~55°, negative ~89°; CPLFW positive ~54°, negative ~88°; AgeDB positive ~54°, negative ~90°; CALFW positive ~50°, negative ~88°
- S3-C65: Second cluster of positive pairs inside the negative distribution, approximate values read from the plots: CPLFW from a minimum at ~78° to ~99° (few pairs above ~96°), highest ~86° at ~37 pairs per bin; CALFW from a minimum at ~74-75° to ~99°, highest ~88° at ~25 pairs per bin; the main mass of the negative pairs of both datasets lies at ~73° to ~100°, with isolated negative bins from ~62° (CPLFW) and ~69° (CALFW) up to ~104-105°
- S3-C45: MegaFace: gallery set 1M images of 690K individuals; probe set 100K photos of 530 unique individuals from FaceScrub
- S3-D13: MegaFace large protocol: the training set contains more than 0.5M images.
- S3-D14: "R" refers to data refinement on both probe set and 1M distractors of MegaFace, made after a manual check found many face images with wrong labels.
- S3-C66: MegaFace large protocol: ArcFace trained on IBUG-500K surpasses ArcFace trained on MS1MV3 by 0.47% on identification (refined "R" rows, 98.98 vs. 98.51)
- S3-C67: MegaFace curves, no point values printed: (a) CMC, identification rate 70 to 100% vs. rank 10^0 to 10^6; (b) ROC, true positive rate 90 to 100% vs. false positive rate 10^-6 to 10^0; six curves: [CASIA, ResNet50, ArcFace], [MS1MV3, ResNet100, ArcFace] and [IBUG500K, ResNet100, ArcFace], each on original and refined MegaFace
- S3-D15: "Id" refers to the rank-1 face identification accuracy with 1M distractors, and "Ver" refers to the face verification TPR at 10^-6 FPR.
- S3-C46: MegaFace % Id, Ver: CASIA, R50, ArcFace 77.42, 91.69; CASIA, R50, ArcFace, R 91.12, 93.56; MS1MV3, R100, ArcFace 80.71, 97.46; MS1MV3, R100, ArcFace, R 98.51, 98.74; IBUG-500K, R100, ArcFace 81.43, 97.63; IBUG-500K, R100, ArcFace, R 98.98, 99.08
- S3-C47: MegaFace % Id, Ver: Softmax 54.85, 65.92; Contrastive Loss 65.21, 78.86; Triplet 64.79, 78.32; Center Loss 65.49, 80.14; SphereFace 72.729, 85.561; CosFace 77.11, 89.88; AM-Softmax 72.47, 84.44; SphereFace+ 73.03, -; RegularFace 70.23, 84.07
- S3-C48: MegaFace % Id, Ver: FaceNet 70.49, 86.47; CosFace 82.72, 96.65; UniformFace 79.98, 95.36; RegularFace 75.61, 91.13; AdaptiveFace, R 95.02, 95.61; MV-Softmax, R 98.00, 98.31; P2SGrad, R 97.25, -; Adocos, R 97.41, -; PFE 78.95, 92.51; Fair Loss 77.45, 92.87; Search-Softmax, R 96.97, 97.84; Domain Balancing, R 96.35, 96.56; URFace 78.60, 95.04; DUL, R 98.60, -; CircleLoss, R 98.50, 98.73; CurricularFace, R 98.25, 98.44; GroupFace, R 98.74, 98.79; MC-FaceGraph, R 99.02, 98.94; SST, R 96.27, 96.96; BroadFace, R 98.70, 98.95
- S3-C82: Identification results on MegaFace are saturated (around 99%), so the performance gap of 0.04% on identification to MC-FaceGraph (99.02 vs. 98.98, refined "R" rows) is called negligible
- S3-C49: IJB-B: 1,845 subjects, 21.8K still images, 55K frames from 7,011 videos; IJB-C: 3,531 subjects, 31.3K still images, 117.5K frames from 11,779 videos
- S3-C50: 1:1 verification protocol: IJB-B 12,115 templates, 10,270 genuine matches, 8M impostor matches; IJB-C 23,124 templates, 19,557 genuine matches, 15,639K impostor matches
- S3-C51: TPR@FPR=1e-4 % IJB-B, IJB-C: VGG2, R50, ArcFace 89.8, 92.79; MS1MV3, R100, ArcFace 95.42, 96.83; IBUG-500K, R100, ArcFace 96.02, 97.27
- S3-C52: TPR@FPR=1e-4 % IJB-B, IJB-C: ResNet50 78.4, 82.5; SENet50 80.0, 84.0; MN-vc 83.1, 86.2; DCN 84.9, 88.5; Crystal Loss -, 92.29; AIM -, 89.5; P2SGrad -, 92.25; Adocos -, 92.4; PFE -, 93.3; MV-Softmax 93.6, 95.2; AFRN 88.5, 93.1; PFE (second row) -, 93.25; DUL -, 94.61; URFace -, 96.6; CircleLoss -, 93.95; CurricularFace 94.86, 96.15; GroupFace 94.93, 96.26; BroadFace 94.61, 96.03
- S3-C68: ROC curves of the 1:1 verification protocol, no point values printed, [Dataset*, ResNet100, ArcFace] for VGG2, MS1MV3 and IBUG500K, false positive rate 10^-6 to 10^-1: (a) IJB-B, true positive rate axis 0.3 to 1.0; (b) IJB-C, true positive rate axis 0.70 to 1.00
- S3-C53: TPR@FPR=1e-4: [IBUG-500K, ResNet100, ArcFace] decreases the error rate by 22.57% on IJB-B and 29.09% on IJB-C compared to CurricularFace; [VGG2, ResNet50, ArcFace] improves the performance on both IJB-B and IJB-C by about 3 ~ 5% compared to the softmax loss
- S3-C54: [Dataset*, ResNet100, ArcFace] IJB-B Ver. % (TPR@FPR=1e-5), IJB-B Id. % (Rank-1), IJB-C Ver. %, IJB-C Id. %: CASIA 62.42, 86.70, 69.61, 88.05; IMDB-Face 64.87, 93.41, 66.85, 94.52; VGG2 41.64, 93.20, 59.33, 94.44; MS1MV1 80.27, 92.19, 88.16, 93.54; MS1MV2 89.33, 94.50, 93.15, 95.72; MC-FaceGraph 92.82, 95.76, 95.62, 96.93; MS1MV3 91.27, 95.04, 95.56, 96.94; IBUG-500K 93.48, 95.94, 96.07, 97.21
- S3-C69: MC-FaceGraph: 18.8M face images of 636.2K identities, cleaned from one million celebrities (87.0M face images) by a global-local graph convolutional network
- S3-C70: At TPR@FPR=1e-5, the ArcFace model trained on IBUG-500K surpasses the counterpart trained on MC-FaceGraph by 0.66% on IJB-B and 0.45% on IJB-C
- S3-C55: 1:N end-to-end mixed protocol: IJB-B 10,270 probe templates containing 60,758 still images and video frames; IJB-C 19,593 probe templates containing 127,152 still images and video frames
- S3-X07: LFR Challenge limits: computational complexity < 1.0 GFlops, and all participants must use MS1MV3 as the training data.
- S3-C56: Main evaluation metric: LFR2019-Image TPR@FPR=1e-8 (trillion-level pairs between gallery and probe set); LFR2019-Video TPR@FPR=1e-4 (billion-level pairs between all videos)
- S3-C57: % LFR2019-Image, LFR2019-Video: YMJ 88.78, -; count 88.42, -; NothingLC 88.14, - (image track, 3rd) and -, 63.23 (video track, 1st); Rhapsody -, 61.87; xfr -, 61.05; Our Method 88.65, 63.60; MS1MV3, EfficientNet-B0, ArcFace 86.44, 61.47; MS1MV3, R100, ArcFace 92.75, 64.89
- S3-C71: ROC curves of the 1:1 verification protocol, no point values printed, [MS1MV3, EfficientNet-B0, ArcFace]: (a) LFR2019-Image, true positive rate axis 0.88 to 1.00 vs. false positive rate 10^-8 to 10^0, curves Our Method, YMJ, count, NothingLC; (b) LFR2019-Video, true positive rate axis 0.60 to 1.00 vs. false positive rate 10^-4 to 10^0, curves Our Method, NothingLC, Rhapsody, xfr
- S3-R17: Lightweight model: EfficientNet-B0 backbone, trained by knowledge distillation from a [MS1MV3, ResNet100, ArcFace] teacher by minimizing the ArcFace loss, the l2 regression loss between 512-D features of teacher and student, and the KL loss between class-wise similarities predicted by teacher and student.
- S3-C58: Distillation weights: l2 regression loss 1.0, KL loss 0.1
- S3-C72: The lightweight model with knowledge distillation surpasses the champion of the LFR2019-Video track by 0.37%

## Inversion
- S3-C59: Close-set inversion, FID, cosine similarity: Softmax 75.59, 0.5612; SphereFace (1.35) 73.18, 0.5919; CosFace (0.35) 71.64, 0.6176; ArcFace (0.5) 70.39, 0.6248
- S3-C60: Open-set inversion, FID, cosine similarity, LFW accuracy %: Softmax 77.85, 0.5504, 90.14; SphereFace (1.35) 75.16, 0.5687, 92.05; CosFace (0.35) 74.02, 0.5762, 92.69; ArcFace (0.5) 73.16, 0.5849, 93.30
- S3-C61: Inversion settings: 256 face images of different identities at 112 x 112 in one mini-batch on one NVIDIA V100 GPU; Adam optimizer, learning rate 0.25, 20K steps; regularization parameters total variance 1e-3, l2 norm 1e-4; inverted model [MS1MV3, ResNet50, ArcFace]
- S3-D16: Inversion metrics: Frechet Inception Distance (FID), cosine similarity from a third-party model ([IBUG-500K, ResNet100, ArcFace]), and face verification accuracy on LFW for open-set experiments.
- S3-C73: Close-set inversion synthesizes training identities by using 5K randomly selected class indexes for each model
- S3-X13: There are many grey images in MS1MV3 and this statistic information is also stored in the BN parameters, thus some generated faces are not colorful.
- S3-C74: Open-set inversion generates faces constrained through an l2 loss to the embedding features of 13,233 face images from LFW
- S3-C62: [MS1MV3, ResNet50, ArcFace] LFW verification accuracy: 99.81% on real faces, 97.75% on faces generated from their embedding features and tested by the same model
- S3-X08: ArcFace inversion shows confusions (e.g. gender) that human eyes distinguish easily but that have high similarity from the view of the machine.
- S3-X09: Without the BN constraints, the generated face images lack natural image statistics and can be quite easily identified as unnatural.
- S3-X10: Facial poses and expressions are not controllable in ArcFace inversion, and making the model not invertible to protect privacy is stated as future work.
