# pose-estimation-model

RTMPose top-down pipeline, SimCC, losses, training, skip-frame detection. Locators: `sources/<ID>.md`.

## Requirement
- S1-R83: Feature: peeking events, with head direction from a pose model.
- S1-R198: Check the head: for a person near a window, a pose model finds if the head is turned to the window.
- S1-R197: Check the rules: the event engine compares the path and the time with the approach, fence, and window rules.
- S1-C64: Peeking is true when the person is in the window area for 3 seconds, with the head turned to the window; common false alert: a gardener or a window cleaner.
- S1-C65: Peeking, head not visible, is true when the person is in the window area for 8 seconds; common false alert: a gardener or a window cleaner.

## Overview
- S9-D01: RTMPose: a high-performance real-time multi-person 2D pose estimation framework based on MMPose; name = Real-Time Models for Pose estimation (p.1 col.2).
- S9-C01: RTMPose-m achieves 75.8% AP on COCO with 90+ FPS on an Intel i7-11700 CPU and 430+ FPS on an NVIDIA GTX 1660 Ti GPU (75.8% AP is with flipping, p.2 col.1).
- S9-C02: RTMPose-x achieves 65.3% AP on COCO-WholeBody.
- S9-C03: RTMPose-s achieves 72.2% AP on COCO with 70+ FPS on a Snapdragon 865 chip.
- S9-I01: Code and models are available at https://github.com/open-mmlab/mmpose/tree/main/projects/rtmpose.
- S9-I02: Chart of COCO val2017 Keypoint AP(%) against Inference Latency(ms), BS=1 (batch size 1), for RTMPose, TinyPose, FastPose, LiteHRNet-30, MobileNetv2, HRNetw32+UDP, HRNetw48+UDP on CPU(ONNXRuntime) and GPU(TRT-FP16); circle size is the relative size of model parameters (points have no printed values).
- S9-R01: RTMPose employs a top-down approach: an off-the-shelf detector obtains bounding boxes, then the pose of each person is estimated individually.
- S9-C04: In most scenarios (within 6 persons per image) the pose estimation network is able to perform multiple forward passes for all instances in real time.
- S9-R02: RTMPose adopts CSPNeXt as the backbone; it is first designed for object detection, shows a good balance of speed and accuracy, and is deployment-friendly.
- S9-X01: Backbones designed for image classification are suboptimal for dense prediction tasks like object detection, pose estimation and semantic segmentation.
- S9-R03: RTMPose predicts keypoints using a SimCC-based algorithm that treats keypoint localization as a classification task, with two fully-connected layers for prediction.
- S9-R04: The inference pipeline uses the skip-frame detection strategy of BlazePose [3] to reduce latency, and pose Non-Maximum Suppression (NMS) and smoothing filtering in post-processing for better robustness.
- S9-I03: RTMPose models are provided in t/s/m/l/x sizes to cover different application scenarios.
- S9-I04: RTMPose is deployed and tested with inference frameworks PyTorch, ONNX Runtime, TensorRT, ncnn on hardware Intel i7-11700, GTX 1660Ti, Snapdragon 865.
- S9-C05: RTMPose-m achieves 75.8% AP (with flipping) on COCO val set with 90+ FPS on an Intel i7-11700 CPU, 430+ FPS on an NVIDIA GeForce GTX 1660 Ti GPU, and 35+ FPS on a Snapdragon 865 chip.
- S9-C06: Using the real-time object detection model RTMDet-nano in the pose estimation pipeline, RTMPose-m can achieve 73.2% AP.
- S9-I05: With the help of MMDeploy [12], RTMPose can also be deployed to backends like RKNN, OpenVINO, PPLNN.
- S9-D02: Bottom-up algorithms: detect instance-agnostic keypoints in an image and partition these keypoints to obtain the human pose.
- S9-X02: Bottom-up algorithms have a stable computational cost regardless of the number of people, but often require a large input resolution to handle various person scales, which makes it challenging to reconcile accuracy and inference speed.
- S9-D03: Top-down algorithms: use off-the-shelf detectors to provide bounding boxes and then crop the human to a uniform scale for pose estimation.
- S9-C07: Top-down algorithms outperform bottom-up algorithms in speed and accuracy in non-extreme scenarios, i.e. when the number of people in the image is no more than 6.
- S9-D04: SimCC: a scheme that formulates keypoint prediction as classification from sub-pixel bins for horizontal and vertical coordinates respectively.
- S9-X03: SimCC requires neither high-resolution intermediate representations nor costly upscaling layers, flattens the final feature map for classification instead of global pooling, and needs no extra refinement post-processing for quantization error.
- S9-I06: RTMPose architecture order: Backbone -> 7x7 conv -> FC (fully-connected layer) -> GAU (Gated Attention Unit) -> K keypoint representations -> X-Axis Coordinate Classifier and Y-Axis Coordinate Classifier.
- S9-I07: Output data shape: X-axis classifier gives (o_x^1, o_x^2, ..., o_x^k), Y-axis classifier gives (o_y^1, o_y^2, ..., o_y^k); they combine into keypoints (o_x^1, o_y^1), (o_x^2, o_y^2), ..., (o_x^k, o_y^k); o_x^i, o_y^i = horizontal and vertical location of keypoint i, k = number of keypoints.
- S9-X04: Previous transformer pose approaches with a heatmap-based representation, or with both pixel tokens and keypoint tokens, have high computation costs that make real-time inference difficult; RTMPose instead uses self-attention with a compact SimCC-based representation.

## SimCC
- S9-R05: SimCC divides the horizontal and vertical axes into equal-width numbered bins, discretizes continuous coordinates into integral bin labels, and trains the model to predict the bin in which the keypoint is located.
- S9-R06: The quantization error can be reduced to a subpixel level by using a large number of bins.
- S9-I08: SimCC head structure: a 1 x 1 convolution layer converts backbone features into vectorized keypoint representations, and two fully-connected layers perform classification (one per axis).
- S9-R07: SimCC replaces the one-hot label with a Gaussian distributed soft label centered at the ground-truth bin (Gaussian label smoothing).
- S9-R08: The costly upsampling layers are removed from the standard SimCC.
- S9-C08: Replacing the ResNet-50 backbone with CSPNext-m (spelled so in the source) gives a lightweight baseline of 69.7% AP.
- S9-D05: SimCC*: SimCC with the upsampling layers removed from the standard SimCC head.
- S9-C09: Repr. Size: Heatmap = 64x48; SimCC = 512+384; SimCC* = 512+384
- S9-C10: AP: Heatmap = 71.8; SimCC = 72.1; SimCC* = 71.3
- S9-C11: Total FLOPs(G): Heatmap = 5.45; SimCC = 5.50; SimCC* = 4.03
- S9-C12: Total Params(M): Heatmap = 34.00; SimCC = 36.75; SimCC* = 23.59
- S9-C13: Head FLOPs(G): Heatmap = 1.425; SimCC = 1.472; SimCC* = 0.002
- S9-C14: Head Params(M): Heatmap = 10.492; SimCC = 13.245; SimCC* = 0.079

## Training techniques
- S9-R09: The backbone is pre-trained with the heatmap-based UDP [24] method, as a default setting.
- S9-C15: UDP pre-training improves the model from 69.7% AP to 70.3% AP.
- S9-R10: Training uses Exponential Moving Average (EMA) for alleviating overfitting, and a flat cosine annealing learning rate strategy.
- S9-C16: EMA improves AP from 70.3% to 70.4%; the flat cosine annealing strategy improves it to 70.7% AP.
- S9-X05: Weight decay is inhibited on normalization layers and biases.
- S9-R11: Training uses a strong-then-weak two-stage augmentation: strong data augmentations first, then a weak strategy.
- S9-C17: Strong augmentation stage = 180 epochs; weak augmentation stage = 30 epochs.
- S9-C18: Strong stage: random scaling range = [0.6, 1.4]; random rotation factor = 80; Cutout probability = 1.
- S9-C19: Weak stage: random shift turned off; a small random rotation range (value not given); Cutout probability = 0.5.

## Architecture and loss
- S9-R12: A fully connected layer expands the 1D keypoint representations to a desired dimension controlled by a hyper-parameter.
- S9-C40: Keypoint representation dimension = 256; accuracy is improved from 71.2% AP to 71.4% AP.
- S9-R13: The keypoint representations are refined with a self-attention module, the transformer variant Gated Attention Unit (GAU) [23].
- S9-D06: GAU (Gated Attention Unit): improves the Feed-Forward Networks (FFN) in the transformer layer with Gated Linear Unit (GLU) and integrates the attention mechanism.
- S9-F01: U = phi_u(X W_u); V = phi_v(X W_v); O = (U ⊙ A V) W_o; ⊙ = pairwise multiplication (Hadamard product); phi = activation function; A = attention of eq.2; X, W_u, W_v, W_o are not defined in the text (input and weight matrices by position)
- S9-F02: A = (1/n) * relu^2( Q(X) K(Z)^T / sqrt(s) ), Z = phi_z(X W_z); s = 128; Q and K = simple linear transformations; relu^2(.) = ReLU then squared; phi_z = activation function; n, X, W_z are not defined in the text
- S9-C41: s = 128 (scaling constant in eq.2).
- S9-C42: The self-attention module brings a 0.5% AP improvement (71.9%).
- S9-R14: Coordinate classification is treated as an ordinal regression task and follows the soft label encoding proposed in SORD [16].
- S9-F03: y_i = e^{phi(r_t, r_i)} / sum_{k=1}^{K} e^{phi(r_t, r_k)}; y_i = soft label of rank r_i; phi(r_t, r_i) = metric loss function that penalizes how far the true metric value of r_t is from the rank r_i ∈ Y (this phi is not the activation of eq.1); K = upper limit of the sum, not defined in the text
- S9-F04: phi(r_t, r_i) = e^{ -(r_t - r_i)^2 / (2 sigma^2) }; unnormalized Gaussian distribution as the inter-class distance metric; r_t = true metric value; r_i = rank i, r_i ∈ Y; sigma = value of eq.6
- S9-R15: Temperatures are added in the Softmax operation for both model outputs and soft labels to adjust the normalized distribution shape.
- S9-F05: y_i = e^{phi(r_t, r_i)/tau} / sum_{k=1}^{K} e^{phi(r_t, r_l)/tau}; tau = temperature = 0.1; phi = metric of eq.4; r_t, r_i as in eq.3; the denominator index is printed r_l while the sum runs over k
- S9-C43: tau = 0.1 improves the performance from 71.9% to 72.7%.
- S9-R16: Separate sigma values are set for the horizontal and vertical labels (SimCC uses the same sigma for both).
- S9-F06: sigma = sqrt(W_S / 16); W_S = bin number in the horizontal and vertical directions respectively; sigma = Gaussian width of eq.4, one value per axis
- S9-C44: Separate sigma improves the accuracy from 72.7% to 72.8%.
- S9-C45: Last convolutional layer kernel size = 7 x 7, which achieves 73.3% AP.

## Epochs, data, inference pipeline
- S9-C55: Training 270 and 420 epochs reaches 73.5% AP and 73.7% AP respectively.
- S9-R17: COCO and AI Challenger datasets are combined for pre-training and fine-tuning, with a balanced sampling ratio.
- S9-C56: Combined COCO and AI Challenger training achieves 75.3% AP.
- S9-R18: Skip-frame detection: human detection is performed every K frames, and in the interval frames the bounding boxes are generated from the last pose estimation results (value of K not given).
- S9-R19: The post-processing stage uses OKS-based pose NMS and the OneEuro [9] filter to achieve smooth prediction over frames (NMS threshold and filter parameters not given).
- S9-I09: Frame with detection: Frame 1 -> Detection -> ROI 1..n -> Pose -> Post-processing -> ROI 1..m -> Output 1.
- S9-I10: Frame without detection: the ROI 1..m of the previous frame are shared as input: Frame 2 -> ROI 1..m -> Pose -> Post-processing -> ROI 1..k -> Output 2.
- S9-R20: Heatmap-based pre-training follows the same training strategies used in the fine-tuning except for shorter epochs.

## Training settings (Table 7)
- S9-C118: Training setting for RTMPose models: optimizer = AdamW
- S9-C119: Training setting for RTMPose models: base learning rate = 0.004
- S9-C120: Training setting for RTMPose models: learning rate schedule = Flat-Cosine
- S9-C121: Training setting for RTMPose models: batch size = 1024
- S9-C122: Training setting for RTMPose models: warm-up iterations = 1000
- S9-C123: Training setting for RTMPose models: weight decay = 0.05 (RTMPose-m/l); 0 (RTMPose-t/s)
- S9-C124: Training setting for RTMPose models: EMA decay = 0.9998 (RTMPose-s/m/l); no EMA (RTMPose-t)
- S9-C125: Training setting for RTMPose models: training epochs = 210 (pre-train); 420 (fine-tune)
- S9-D09: OneEuro filter (1€ filter): a simple speed-based low-pass filter for noisy input in interactive systems.
