# person-reid-model

OSNet architecture, training, matching distance, recipes. Locators: `sources/<ID>.md`.

## Requirement
- S1-R11: F3: Detect people and give each person a track ID.
- S1-R85: Feature: one event for one person across many cameras.
- S1-C43: Join: the engine adds the event to an open event if the same person was seen in the last 30 seconds, or on another camera.
- S1-R315: Build step 9: add events across cameras, the second alert check, known people, and other objects.

## Architecture
- S4-D01: Omni-scale features: features of both homogeneous and heterogeneous scales; defined as the combination of variable homogeneous scales and heterogeneous scales, each of which is composed of a mixture of multiple scales.
- S4-D02: OSNet (omni-scale network): a deep re-ID CNN for omni-scale feature learning, built from a residual block composed of multiple convolutional streams, each detecting features at a certain scale, fused by a unified aggregation gate.
- S4-D03: Person re-identification (re-ID): a task in distributed multi-camera surveillance that aims to match people appearing in different non-overlapping camera views; it is an instance-level recognition problem.
- S4-D04: Impostor: a false match for the query image (the caption writes "impostor/false match").
- S4-I01: Code and pre-trained models are available in Torchreid [91]: https://github.com/KaiyangZhou/deep-person-reid
- S4-D05: Scale and receptive field are used interchangeably in the paper.
- S4-R35: The feature scale that each stream focuses on is determined by the exponent, which is linearly increased across streams to ensure that various scales are captured in each block.
- S4-D06: Aggregation gate (AG): a mini-network sharing parameters across all streams that generates input-dependent channel-wise weights, by which the multi-scale feature maps are dynamically fused.
- S4-R36: Re-ID datasets are often of moderate size, due to the difficulties in collecting across-camera matched person images, so a lightweight network with a small number of parameters is less prone to overfitting.
- S4-R01: In a large-scale surveillance application (e.g. city-wide surveillance using thousands of cameras), the most practical way for re-ID is to perform feature extraction at the camera end.
- S4-R02: Instead of sending the raw videos to a central server, only the extracted features need to be sent.
- S4-R03: For on-device processing, small re-ID networks are clearly preferred.
- S4-C01: Receptive field sizes R of the four streams in the building block: R=3, R=5, R=7, R=9.
- S4-F01: Standard convolution layer: ReLU(w * x), kernel w in R^(k x k x c x c'); * = convolution, k = kernel size, c = input channel width, c' = output channel width, x in R^(h x w x c) = input tensor of height h and width w.
- S4-F02: Depthwise separable convolution (depthwise -> pointwise): ReLU((v o u) * x); depthwise kernel u in R^(k x k x 1 x c'), pointwise kernel v in R^(1 x 1 x c x c'); o = composition symbol as printed, * = convolution, k = kernel size, c = input channel width, c' = output channel width, x = input tensor.
- S4-F03: Computational cost is reduced from h · w · k^2 · c · c' to h · w · (k^2 + c) · c'; h = input height, w = input width, k = kernel size, c = input channel width, c' = output channel width.
- S4-F04: Number of parameters is reduced from k^2 · c · c' to (k^2 + c) · c'; k = kernel size, c = input channel width, c' = output channel width.
- S4-F05: Lite 3 x 3 layer: ReLU((u o v) * x), i.e. pointwise -> depthwise instead of depthwise -> pointwise; u = depthwise kernel in R^(k x k x 1 x c'), v = pointwise kernel in R^(1 x 1 x c x c'), * = convolution, x = input tensor, k = kernel size (3), c = input channel width, c' = output channel width.
- S4-I02: Standard 3 x 3 convolution layer order: Conv 3x3, BatchNorm, ReLU.
- S4-I03: Lite 3 x 3 layer order: Conv 1x1, DW Conv 3x3, BatchNorm, ReLU (DW: Depth-Wise).
- S4-R04: The pointwise -> depthwise order increases the channel width before spatial aggregation, and turns out to be more effective for omni-scale feature learning.
- S4-F06: y = x + x~, s.t. x~ = F(x); x = input, x~ = residual, y = output, F = mapping function, a Lite 3 x 3 layer that learns single-scale features (scale = 3); the 1 x 1 layers are ignored in the notation.
- S4-D07: Exponent t: a new dimension of the residual function F that represents the scale of the feature.
- S4-F07: For F^t with t > 1, t Lite 3 x 3 layers are stacked, which gives a receptive field of size (2t + 1) x (2t + 1); t = exponent, F = Lite 3 x 3 layer.
- S4-F08: x~ = sum_{t=1}^{T} F^t(x), s.t. T >= 1; x~ = residual to be learned, F^t = t stacked Lite 3 x 3 layers, x = input, T = number of streams (stream cardinality).
- S4-R05: When T = 1, Eq. 2 reduces to Eq. 1 (T = number of streams).
- S4-C02: The bottleneck is set with T = 4 (T = number of streams), i.e. the largest receptive field is 9 x 9.
- S4-R37: The shortcut connection allows features at smaller scales learned in the current layer to be preserved effectively in the next layers, thus enabling the final features to capture a whole range of spatial scales.
- S4-I04: Baseline bottleneck: input -> 1x1 -> Lite 3x3 -> 1x1 -> addition with the residual shortcut from the input -> ReLU -> output.
- S4-I05: Proposed bottleneck: input -> 1x1 -> four parallel streams of 1, 2, 3 and 4 stacked Lite 3x3 layers -> each stream multiplied by the output of the shared AG on that stream -> addition of the streams -> 1x1 -> addition with the residual shortcut from the input -> ReLU -> output.
- S4-R06: The first/last 1 x 1 layers of the bottleneck are used to reduce/restore feature dimension.
- S4-R07: Different weights are assigned to different scales according to the input image, rather than being fixed after training.
- S4-F09: x~ = sum_{t=1}^{T} G(x^t) (.) x^t, s.t. x^t := F^t(x); x~ = omni-scale residual, G = aggregation gate (AG), G(x^t) = vector with length spanning the entire channel dimension of x^t, (.) = Hadamard product, x^t = output of stream t, F^t = t stacked Lite 3 x 3 layers, x = input, T = number of streams.
- S4-I06: G (the AG) is a non-parametric global average pooling layer, then a multi-layer perceptron (MLP) with one ReLU-activated hidden layer, followed by the sigmoid activation.
- S4-C03: Reduction ratio of the hidden dimension of the AG MLP = 16.
- S4-R08: The output of the AG network G(x^t) is a vector (channel-wise weights) rather than a scalar for the t-th stream.
- S4-R09: The AG is shared for all feature streams in the same omni-scale residual block, so the number of its parameters is independent of T (number of streams).
- S4-F10: dL/dG = (dL/dx~)(dx~/dG) = (dL/dx~)(sum_{t=1}^{T} x^t), partial derivatives; L = differentiable loss function, G = shared aggregation gate, x~ = omni-scale residual, x^t = output of stream t, T = number of streams.
- S4-R38: The second term in Eq. 4 indicates that the supervision signals from all streams are gathered together to guide the learning of G (the shared aggregation gate); this desirable property disappears when each stream has its own gate.
- S4-R10: OSNet is constructed by stacking the lightweight bottleneck layer-by-layer without customising the blocks at different depths (stages) of the network.
- S4-C04: The same network architecture with standard convolutions has 6.9 million parameters and 3,384.9 million mult-add operations, 3x larger than OSNet with the Lite 3x3 layer.
- S4-D08: Width multiplier and image resolution multiplier: scaling factors used to scale the standard OSNet up or down to balance model size, computational cost and performance (named beta and gamma in p.7 table 6).
- S4-X01: A width multiplier with magnitude smaller than 1 works on all layers in OSNet except the last FC layer, whose feature dimension is fixed to 512.
- S4-C05: Input image size of the OSNet architecture: 256 x 128.
- S4-I07: conv1: 7x7 conv, stride 2, output 128x64, 64 channels; then 3x3 max pool, stride 2, output 64x32, 64 channels.
- S4-I08: conv2: bottleneck x 2, output 64x32, 256 channels.
- S4-I09: transition: 1x1 conv, output 64x32, 256 channels; then 2x2 average pool, stride 2, output 32x16, 256 channels.
- S4-I10: conv3: bottleneck x 2, output 32x16, 384 channels.
- S4-I11: transition: 1x1 conv, output 32x16, 384 channels; then 2x2 average pool, stride 2, output 16x8, 384 channels.
- S4-I12: conv4: bottleneck x 2, output 16x8, 512 channels.
- S4-I13: conv5: 1x1 conv, output 16x8, 512 channels.
- S4-I14: gap: global average pool, output 1x1, 512 channels.
- S4-I15: fc: fc, output 1x1, 512 channels.
- S4-C06: OSNet: # params 2.2M; Mult-Adds 978.9M (input 256 x 128).

## Training and matching
- S4-R13: Cumulative matching characteristics (CMC) Rank-1 accuracy (R1) and mAP are used as evaluation metrics.
- S4-I16: For training, a classification layer (linear FC + softmax) is mounted on the top of OSNet and each person identity is regarded as a unique class.
- S4-R14: Cross entropy loss with label smoothing [55] is used for supervision.
- S4-F11: Person matching is based on the l_2 distance of 512-D feature vectors extracted from the last FC layer (see Table 1).
- S4-C14: Re-ID training: batch size 64, weight decay 5e-4.
- S4-C15: Training from scratch: SGD, 350 epochs, learning rate starts from 0.065 and is decayed by 0.1 at 150, 225 and 300 epochs.
- S4-R15: Data augmentation for training from scratch: random flip, random crop and random patch.
- S4-D10: RandomPatch: (1) constructing a patch pool that stores randomly extracted image patches and (2) pasting a random patch selected from the patch pool onto an input image at random position.
- S4-C16: Fine-tuning from ImageNet pre-trained weights: AMSGrad [41], initial learning rate 0.0015, 150 epochs, learning rate decayed by 0.1 every 60 epochs.
- S4-R16: During the first 10 epochs of fine-tuning, the ImageNet pre-trained base network is frozen and only the randomly initialised classifier is open for training.
- S4-R17: Images are resized to 256 x 128.
- S4-R18: Data augmentation for fine-tuning: random flip and random erasing [87].
- S4-C17: Models with a ResNet50 backbone have more than 24 million parameters (considering their extra customised modules); OSNet has 2.2 million parameters.
- S4-R19: Model size, computations and performance are traded off by adjusting the width multiplier beta and the image resolution multiplier gamma; the shrunken OSNet has great potential for deployment in resource-constrained devices such as a surveillance camera with an AI processor.
- S4-R20: To visualise the AG, the gating vectors of the four streams in the last bottleneck are concatenated, k-means clustering is performed on test images of Mix4, and the top-15 images closest to the cluster centres are selected.
- S4-F12: Activation map = sum of absolute-valued feature maps along the channel dimension, followed by a spatial l2 normalisation; computed on the last convolutional feature maps.
- S4-X02: The face region is unreliable for re-ID due to the low resolution of surveillance images.

## Recipe from the supplement
- S4-R28: In the practitioner recipe (following [92]), the learning rate is decayed by the cosine annealing strategy [34]; this is the main difference from the conference version.
- S4-F13: In the practitioner recipe, image matching uses cosine distance.
- S4-C69: Every experiment in Supplementary B is run with 3 different random seeds and the mean and standard deviation are reported.
- S4-R29: The performance difference between ImageNet and dataset-specific pixel normalisation is subtle, so collecting dataset-specific statistics might be unnecessary; practitioners are encouraged to try both ways for their own datasets.
- S4-C70: Pixel normalisation mean & std source, Market1501 R1, mAP; Duke R1, mAP (%): ImageNet 94.6±0.1, 86.5±0.2; 88.6±0.3, 76.6±0.1. Re-ID dataset 94.4±0.0, 86.3±0.1; 88.5±0.1, 76.5±0.2.
- S4-C71: Input size, Market1501 R1, mAP; Duke R1, mAP (%): 256x128 94.6±0.1, 86.5±0.2; 88.6±0.3, 76.6±0.1. 320x160 94.9±0.1, 86.9±0.1; 88.5±0.5, 76.8±0.2.
- S4-R30: The use of 256 x 128 input is suggested, because 320 x 160 increases the flops from 978.9M to 1,529.3M and improves the performance only marginally.
- S4-F14: Loss with entropy maximisation: L_ID - lambda_e L_Entropy; L_ID = not defined in the paper, L_Entropy = entropy term that penalises confident predictions, lambda_e = balancing weight.
- S4-C72: lambda_e, Market1501 R1, mAP; Duke R1, mAP (%): 0: 94.6±0.1, 86.5±0.2; 88.6±0.3, 76.6±0.1. 0.01: 94.6±0.1, 86.4±0.1; 88.5±0.5, 76.5±0.3. 0.05: 94.5±0.1, 86.5±0.2; 88.7±0.2, 76.6±0.0. 0.1: 94.7±0.1, 86.4±0.3; 88.4±0.1, 76.7±0.2. 0.5: 94.7±0.1, 86.6±0.2; 88.3±0.2, 76.7±0.2.
- S4-R31: The entropy maximisation term, with various balancing weights, has little effect on the performance.
- S4-C73: Deep mutual learning (DML), Market1501 R1, mAP; Duke R1, mAP (%): w/o DML 94.6±0.1, 86.5±0.2; 88.6±0.3, 76.6±0.1. w/ DML model-1 94.7±0.1, 87.2±0.0; 88.4±0.4, 77.3±0.2. w/ DML model-2 94.8±0.1, 87.3±0.0; 88.5±0.8, 77.3±0.2. w/ DML model-1+2 94.9±0.1, 87.8±0.0; 88.7±0.6, 78.0±0.2.
- S4-D13: Deep mutual learning (DML): a training method [79] that trains two networks simultaneously.
- S4-R32: For a model ensemble, the features of the two networks are concatenated rather than mean-pooled; mean-pooling makes more sense for classification tasks but not for retrieval tasks where features are used.
- S4-F15: Loss with auxiliary hard example-mining triplet loss: L_ID + lambda_t L_Triplet; L_ID = not defined in the paper, L_Triplet = hard example-mining triplet loss, lambda_t = balancing weight.
- S4-C74: lambda_t, Market1501 R1, mAP; Duke R1, mAP (%): 0: 94.6±0.1, 86.5±0.2; 88.6±0.3, 76.6±0.1. 0.1: 94.7±0.4, 86.7±0.2; 88.3±0.3, 76.9±0.1. 0.5: 95.5±0.1, 87.2±0.0; 88.6±0.2, 77.3±0.1. 1.0: 94.9±0.1, 86.9±0.1; 88.4±0.1, 76.8±0.4.
- S4-R33: Practitioners are encouraged to use the cross-entropy loss as the main objective and the triplet loss as an auxiliary loss with a balancing weight, which needs to be tuned.
- S4-C75: Triplet loss + DML + ensemble, Market1501 R1, mAP; Duke R1, mAP (%): lambda_t = 0 w/o DML 94.6±0.1, 86.5±0.2; 88.6±0.3, 76.6±0.1. lambda_t = 0.5 + DML model-1 95.7±0.1, 88.1±0.2; 89.1±0.2, 78.4±0.0. lambda_t = 0.5 + DML model-2 95.5±0.2, 88.0±0.1; 89.6±0.3, 78.5±0.2. lambda_t = 0.5 + DML model-1+2 95.7±0.1, 88.7±0.1; 89.0±0.0, 79.5±0.1.
- S4-R43: The improvement from combining DML and auxiliary loss learning (with the triplet loss) is larger than that of using either technique alone (Table 12f).
- S4-R44: The best performance is obtained by fusing the two DML-trained models (Table 12f).
