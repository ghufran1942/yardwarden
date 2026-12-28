# detector-yolo26-model

YOLO26 heads, losses, label assignment, segmentation, pose, OBB, export. Locators: `sources/<ID>.md`.

## Project rules
- S1-I32: Detections use one format: label, score, and a box in values from 0 to 1.
- S1-X43: The full repository uses AGPL-3.0, because YOLO is a built-in option; Ultralytics requires projects that use its models to be AGPL-3.0 or to buy a license.
- S1-I52: Model family YOLO26: license AGPL-3.0; availability Version 1.0.

## Overview
- S13-I01: Code and models are available at https://github.com/ultralytics/ultralytics.
- S13-C01: YOLO26 achieves 40.9-57.5 mAP on COCO at 1.7-11.8 ms T4 TensorRT latency across all scales (n/s/m/l/x).
- S13-C02: YOLOE-26x reaches 40.6 AP on LVIS minival under text prompting.
- S13-C03: Figure 1 accuracy-latency plot: y axis COCO mAP^{50-95}_{val}, x axis Latency T4 TensorRT10 FP16 (ms/img), measured on COCO val2017 on an NVIDIA T4 GPU with TensorRT FP16.
- S13-C04: YOLO11n with DFL has 2.6M parameters and 6.5 GFLOPs; removing DFL reduces these to 2.3M parameters and 5.2 GFLOPs (12% parameter and 20% FLOP reduction).
- S13-C05: DFL imposes a finite regression range of (K-1) x stride pixels per side; K = number of bins (typically K=16); DFL expands box regression from 4 scalars to 4K logits per spatial location.
- S13-C06: Standard SGD recipes require roughly 600 epochs to reach competitive COCO accuracy.
- S13-C176: Recent work on the Muon optimizer demonstrated roughly 2x computational efficiency over AdamW in large language model training.
- S13-D01: TAL (Task-Aligned Learning): label-assignment strategy that selects candidate anchors based on geometric containment within ground-truth boxes.
- S13-D02: MuSGD: a hybrid Muon-SGD optimizer.
- S13-D03: Progressive Loss: training loss weighting that gradually shifts supervision toward the inference-time one-to-one head.
- S13-D04: STAL (Small-Target-Aware Label Assignment): label assignment that guarantees positive candidate coverage for tiny objects under TAL.
- S13-D05: DFL (Distribution Focal Loss): module adopted since YOLOv8 that predicts each box side as a discrete distribution over K bins.
- S13-I02: The family has five size variants (n, s, m, l, x) and supports object detection, instance segmentation, image classification, pose estimation and oriented bounding box (OBB) detection.
- S13-C07: Gains of YOLO26 over YOLO11 across scales: up to +3.7 mask AP on COCO instance segmentation, +7.2 pose AP on COCO keypoints, +3.4 mAP on DOTA-v1.0 OBB detection.
- S13-C08: At matched scales, YOLO26 improves COCO AP over YOLO11 by 1.6-2.8 points.
- S13-D06: YOLOE-26: open-vocabulary extension that instantiates the YOLOE formulation on the YOLO26 detector, with text-prompted, visual-prompted and prompt-free inference modes.
- S13-R31: YOLOv8 and YOLO11 OBB heads have a dedicated angle branch trained via ProbIoU.

## Heads and losses
- S13-X01: Text prompts are ill-suited for objects that resist concise linguistic description, such as novel industrial defects or fine-grained biological specimens.
- S13-R01: YOLO26 exposes a dual-head design that supports both end-to-end NMS-free decoding and conventional dense prediction.
- S13-I03: Component Dual head: implementation name in the Ultralytics repository `Detect`; role: E2E and NMS paths.
- S13-I04: Component Direct regression: implementation name in the Ultralytics repository `reg_max=1`; role: DFL-free boxes.
- S13-I05: Component STAL: implementation name in the Ultralytics repository `TaskAlignedAssigner`; role: Tiny-object coverage.
- S13-I06: Component Progressive Loss: implementation name in the Ultralytics repository `E2ELoss`; role: Branch reweighting.
- S13-I07: Component Optimizer: implementation name in the Ultralytics repository `MuSGD`; role: Faster convergence.
- S13-I08: Training pipeline: Backbone + Neck (multi-scale feature extractor) -> One-to-Many Branch (dense training supervision, TAL topk = 10) and One-to-One Branch (end-to-end supervision, TAL topk = 7, topk2 = 1) -> Task-Aligned Assignment (TaskAlignedAssigner, classification-IoU matching) -> One-to-Many Loss and One-to-One Loss (box and class terms each) -> Progressive Loss Weighting (decays one-to-many gain from 0.8 to 0.1) -> MuSGD Optimizer (hybrid Muon + SGD updates).
- S13-R02: The one-to-one head is the default and produces a fixed-size set of predictions without requiring NMS.
- S13-I09: One-to-one head output shape (N, 300, 6); N = batch size.
- S13-C09: The one-to-one head outputs at most 300 detections per image.
- S13-R03: The dual heads are trained with consistent dual-path label assignment based on TAL: both heads use the same TAL formulation but with different matching cardinalities.
- S13-C10: One-to-one path assignment: TAL candidate set with topk = 7, then a secondary topk2 = 1 filter, yielding a unique end-to-end assignment per ground-truth instance.
- S13-C11: One-to-many head uses TAL with topk = 10 during training.
- S13-I10: One-to-many head output shape (N, n_c + 4, 8400); N = batch size; n_c = number of classes.
- S13-R04: The one-to-many head uses NMS at inference and typically yields slightly higher accuracy at the cost of additional post-processing overhead.
- S13-R05: Head choice: the one-to-one head prioritizes simplicity and speed (NMS-free, fixed output); the one-to-many head targets maximum accuracy when NMS overhead is acceptable.
- S13-F01: d = sum_{i=0}^{K-1} i * softmax(z)_i, z in R^K; d = decoded box-side distance (DFL, not used in YOLO26), K = number of bins (typically K=16), z = logits of one box side, i = bin index
- S13-F02: Maximum per-side distance with DFL = (K-1)s pixels, so width/height are bounded by approx. 2(K-1)s at a given feature level; d in [0, K-1] before multiplying by stride s; with K=16 this is approx. 30s (e.g., ~960 pixels at s=32); K = number of bins, s = stride in pixels
- S13-X02: YOLO26 removes the DFL module from the detection head.
- S13-R06: Removing DFL simplifies export and improves compatibility with constrained runtimes and accelerators that favor standard operators and minimal decoding overhead.
- S13-R07: Training order: optimize the one-to-many and one-to-one heads jointly, apply STAL during label assignment, combine the two branch losses through Progressive Loss, then update parameters with MuSGD.
- S13-R32: YOLO26 adopts MuSGD, a hybrid optimizer that combines Muon with standard SGD-momentum.
- S13-R08: MuSGD applies a weighted mixture of the Muon update and the SGD update to multi-dimensional parameters (e.g., convolution kernels and linear weights).
- S13-R09: MuSGD uses pure SGD for 1D parameters such as biases and normalization scales.
- S13-D07: Muon: optimizer that applies momentum updates followed by a lightweight orthogonalization of the momentum-derived update via a few Newton-Schulz iterations.
- S13-F03: L_total = alpha(t) * L_one2many + (1 - alpha(t)) * L_one2one; L_total = total detection loss, L_one2many and L_one2one = losses of the one-to-many and one-to-one branches, t = current epoch, alpha(t) = one-to-many weight
- S13-F04: alpha(t) = max(1 - t / max(E - 1, 1), 0) * (alpha_init - alpha_final) + alpha_final; t = current epoch, E = total number of training epochs, alpha_init = initial one-to-many weight, alpha_final = final one-to-many weight
- S13-F05: g~_i = (x_i, y_i, w~_i, h~_i); g~_i = STAL assignment surrogate of ground-truth box g_i = (x_i, y_i, w_i, h_i), w~_i and h~_i = adjusted width and height from eq.5
- S13-F06: d~_i = s_ref if d_i < s_min; d~_i = d_i otherwise; d_i in {w_i, h_i}; s_min = smallest feature-pyramid stride, s_ref = fixed reference size derived from the feature pyramid (second pyramid stride when available), w_i and h_i = ground-truth width and height; each dimension adjusted independently
- S13-F07: M_ij = 1 if anchor center a_j lies inside g~_i; M_ij = 0 otherwise; M_ij = binary candidate mask for ground-truth object i and anchor j, a_j = j-th anchor center, g~_i = STAL surrogate box of eq.4
- S13-X03: STAL modifies only the candidate-selection mask; the original box g_i is preserved for task-aligned scoring, final target assignment, and box regression.
- S13-I11: YOLO26 classification variants reuse the standard Ultralytics `Classify` head on the shared backbone.
- S13-F08: M^_i = sum_{k=1}^{K} c_ik * P_k; M^_i in R^{H x W} = mask logit for instance i, P in R^{K x H x W} = prototype tensor, P_k in R^{H x W} = k-th prototype map, c_i in R^K = instance-specific coefficients (c_ik = k-th element), K = number of prototype maps
- S13-F09: F_proto = X_1 + sum_{l=2}^{L} U(phi_l(X_l)); F_proto = fused proto feature, X_l = segmentation feature at pyramid level l (l = 1..L), X_1 = highest-resolution feature, phi_l = learnable 1x1 projection, U = upsampling to the spatial resolution of X_1
- S13-F10: P = G~(F_proto); P = shared prototype tensor, G~ = prototype-generation stack applied to the fused feature, F_proto = fused proto feature of eq.8
- S13-R10: A training-only semantic segmentation branch is attached to F_proto and predicts dense per-class logits before prototype generation; its target is a semantic mask made by merging instance mask pixels according to their class labels.
- S13-R11: The auxiliary semantic segmentation branch is supervised with a balanced BCE+Dice objective.
- S13-X04: The auxiliary semantic segmentation branch is inactive at evaluation time and is explicitly removed during model fusion, so it adds no inference-time cost.
- S13-I26: Pose head outputs: in prior YOLO pose models the pose head directly regresses the keypoint coordinates (x, y) and visibility scores; in YOLO26, in addition to coordinate outputs, a parallel sigma branch predicts per-axis uncertainty sigma = (sigma_x, sigma_y) in (0,1)^2 for each joint.
- S13-F11: eps = (x^ - x*) / sigma; eps = normalized coordinate residual, x^ = predicted joint location, x* = ground truth, sigma = (sigma_x, sigma_y) in (0,1)^2 = per-axis uncertainty predicted for each joint by a parallel sigma branch
- S13-R12: A shared RealNVP normalizing flow estimates log phi(eps), the log-density of the normalized residual under a learned distribution.
- S13-F12: L_RLE = log sigma - log phi(eps) + L_q(sigma, eps) = log sigma - log phi(eps) + log(2 sigma) + |eps|; log(2 sigma) + |eps| = -log Laplace(x^; x*, sigma); L_q = explicit base (e.g., Laplace) negative log-likelihood term, sigma = per-axis uncertainty, eps = normalized residual of eq.10, phi = density estimated by the RealNVP flow, x^ = predicted and x* = ground-truth joint location
- S13-D08: OKS (Object Keypoint Similarity)-based loss: pose loss that normalizes keypoint localization error by person scale and per-keypoint OKS constants.
- S13-D09: RLE (Residual Log-Likelihood Estimation): keypoint regression scheme for per-joint uncertainty modeling.
- S13-R13: Joints with higher predicted sigma (e.g., occluded or inherently ambiguous keypoints) are down-weighted without discarding any predictions.
- S13-C12: Previous YOLO OBB versions follow the OpenCV convention: angle = acute angle between the box width and the positive x-axis, range (0, 90 deg]; width and height are not strictly fixed.
- S13-C13: YOLO26 OBB uses the long-edge angle definition following MMRotate: angle range [-45 deg, 135 deg), with the width constrained to be larger than the height.
- S13-F13: theta^ = (sigma(z) - 0.25) * pi; angle decoding of previous OBB models; theta^ = predicted angle, z = oriented angle logit, sigma = sigmoid
- S13-F14: theta^ = z; YOLO26 angle decoding; theta^ = predicted angle, z = direct angle output of the network
- S13-X12: For square or near-square objects, the ProbIoU loss used in YOLO11 models becomes insensitive to angle variations because the Gaussian representation is nearly invariant to rotation when width is approximately equal to height, making angle prediction ambiguous and unstable.
- S13-F15: dtheta_i = theta^_i - theta*_i; dtheta~_i = dtheta_i - round(dtheta_i / pi) * pi; theta^_i = predicted angle, theta*_i = target angle, dtheta_i = angular difference, dtheta~_i = angular residual modulo pi
- S13-F16: L_angle = (1/S) * sum_{i in F} q_i * omega_i * sin^2(2 * dtheta~_i); S = max(sum_{i in F} q_i, 1); omega_i = exp(-log^2(w*_i / h*_i) / lambda^2); F = foreground assignments, q_i = assignment weight produced by TAL, S = normalization factor, omega_i = aspect-ratio-aware factor, w*_i and h*_i = target box dimensions, lambda = hyper-parameter, dtheta~_i = angular residual of eq.14
- S13-R14: The double-angle penalty is auxiliary supervision for square and near-square boxes; elongated boxes receive smaller omega_i and remain primarily constrained by the rotated IoU loss.

## Export
- S13-I12: Each variant supports training, validation, inference, and native PyTorch checkpoints.
- S13-I13: 19 export targets beyond PyTorch: TorchScript, ONNX, OpenVINO, TensorRT, CoreML, TensorFlow SavedModel, TensorFlow GraphDef, TensorFlow Lite, TensorFlow Edge TPU, TensorFlow.js, PaddlePaddle, MNN, NCNN, IMX, RKNN, ExecuTorch, Axelera AI, DEEPX, Qualcomm QNN.
- S13-R15: After training, the same model can be executed through the default one-to-one NMS-free path or the optional one-to-many path with NMS.
- S13-X05: Some runtimes that do not support the top-K operations required by end-to-end decoding automatically fall back to the non-end-to-end branch during export.
- S13-C14: Up to 43% faster CPU inference than previous YOLO versions (YOLO26n vs. YOLO11n in ONNX format, Intel Xeon CPU @ 2.00 GHz).

## Architecture figures
- S13-I18: Backbone, in order: Input 640 x 640 x 3 -> Conv 64, 3x3 / 2 (P1/2) -> Conv 128, 3x3 / 2 (P2/4) -> C3k2 x2 256, e=0.25 -> Conv 256, 3x3 / 2 (P3/8) -> C3k2 x2 512, e=0.25 -> Conv 512, 3x3 / 2 (P4/16) -> C3k2 x2 512, C3k -> Conv 1024, 3x3 / 2 (P5/32) -> C3k2 x2 1024, C3k -> SPPF 1024, k=5 -> C2PSA x2 1024.
- S13-I19: Neck top-down path: C2PSA output -> Upsample x2 -> Concat P5 + P4 (with the P4 `C3k2 x2 512, C3k` output) -> C3k2 x2 512 -> Upsample x2 -> Concat P4 + P3 (with the P3 `C3k2 x2 512, e=0.25` output) -> C3k2 x2 256 -> Detect head.
- S13-I20: Neck bottom-up path: C3k2 x2 256 -> Conv 256, 3x3 / 2 -> Concat P3 + P4 (with the neck C3k2 x2 512 output) -> C3k2 x2 512 -> Detect head; then Conv 512, 3x3 / 2 -> Concat P4 + P5 (with the C2PSA output) -> C3k2 1024, e=0.5, attn=True -> Detect head.
- S13-I21: C3k2 block: Input -> 1x1 Conv (2c channels) -> Chunk -> one part direct, one part through [ Bottleneck or C3k or Bottleneck + PSABlock ] x n (set per stage) -> Concat -> 1x1 Conv.
- S13-I22: C2PSA block: Input -> 1x1 Conv (2c channels) -> Split -> one part direct, one part through PSABlock x n (Attention + FFN) -> Concat -> 1x1 Conv.
- S13-I23: SPPF block: Input -> 1x1 Conv -> MaxPool -> MaxPool -> MaxPool; Concat of the 1x1 Conv output and the three MaxPool outputs -> 1x1 Conv.
- S13-I24: Detect Head: Input (from neck) -> Split -> One2many and One2one, each with Box branch (Conv -> Conv -> 1x1) and Cls branch ((DWConv + Conv) x2 -> 1x1); One2many labelled train-only (topk=10), One2one labelled inference (topk=1, NMS-free).
