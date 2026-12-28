# face-recognition-method

ArcFace loss, sub-centers, data cleaning, training, embedding at test time. Locators: `sources/<ID>.md`.

## Requirement
- S1-R33: F25: Run face and license plate recognition only on the best frame of each person or vehicle.
- S1-R216: Best frame only: face and license plate recognition run on the sharpest and largest image of each track; if a much better image arrives later, recognition runs one more time.
- S1-D07: Best frame: the sharpest and largest image of each track.
- S1-R200: Add details: the enrichment service looks for a known face or a license plate on the best frame.
- S1-X29: A known face can lower the level of an approach event only; it never lowers fence crossing or peeking, because face recognition can be wrong.
- S1-R287: Audio recording and face recognition are off by default.
- S1-X04: Out of scope for now: identification of strangers by face.

## Method
- S3-D01: Face representation by DCNN embedding: a DCNN maps the face image, typically after a pose normalization step, into a feature that should have small intra-class and large inter-class distance.
- S3-X01: Softmax loss drawbacks: the learned features are separable for closed-set classification but not discriminative enough for open-set face recognition, and the linear transformation matrix W in R^(d x N) grows linearly with the number of identities N.
- S3-X02: Triplet loss drawbacks: a combinatorial explosion in the number of face triplets on large-scale datasets, and semi-hard sample mining is difficult for effective training.
- S3-X14: The SphereFace [13] loss function requires a series of approximations, which results in unstable training, so a hybrid loss that includes the standard softmax loss is used; the integer-based multiplicative angular margin makes the target logit curve very precipitous and hinders convergence.
- S3-D02: ArcFace: Additive Angular Margin Loss; arc-cosine gives the angle between the current feature and the target center, an additive angular margin is added to the target angle, cosine returns the target logit, all logits are re-scaled by a fixed feature norm, and the later steps are the same as in the softmax loss.
- S3-D03: After feature and center normalization, the dot product between the DCNN feature and the last fully connected layer is equal to the cosine distance.
- S3-D04: Sub-center ArcFace: each class contains K sub-centers and a training sample only needs to be close to any of the K positive sub-centers.
- S3-X15: The margin-based softmax methods [17], [13], [14], [15] "all need to be trained on well-annotated clean datasets", which require intensive human efforts.
- S3-C75: Dataset of Wang et al. [18]: 1.7M images of 59K celebrities; it took 50 annotators working continuously for one month to clean the dataset
- S3-D05: Comparison counts: ArcFace is close to one positive center and away from (N-1)*1 negative centers; sub-center ArcFace is close to one of K positive sub-centers and away from (N-1)*K negative sub-centers.
- S3-D18: Triplet and Tuplet losses make local sample-to-sample comparisons with Euclidean margins within the mini-batch (Tuplet uses all of the negative pairs in the mini-batch); ArcFace and sub-center ArcFace make global sample-to-class and sample-to-subclass comparisons with angular margins.
- S3-X16: Time-varying sample weights [19] and piece-wise loss functions [20] only alleviate the influence of noisy data to some extent, contain many hand-designed hyper-parameters, and depend on the initial performance of the model.
- S3-X17: The co-mining method [21] requires training twin networks simultaneously, so it is less practical for training large networks (e.g. ResNet100) on large-scale datasets (e.g. MS1MV0 and Celeb500K).
- S3-D06: Dominant sub-class: the sub-class that contains the majority of clean faces; non-dominant sub-classes include hard or noisy faces.
- S3-R18: ArcFace only needs several lines of code and is extremely easy to implement in computational-graph-based deep learning frameworks, e.g. MxNet, Pytorch and Tensorflow.
- S3-R01: ArcFace does not need to be combined with other loss functions in order to have stable convergence.
- S3-R19: ArcFace only adds negligible computational complexity during training.
- S3-R02: The center parallel strategy supports millions of identities for training on a single server (8 GPUs).
- S3-C76: With IBUG-500K as the training data, ArcFace achieves state-of-the-art performance on ten face recognition benchmarks and reaches 97.27% TPR@FPR=1e-4 on IJB-C
- S3-X18: Margin-based softmax methods conduct global comparisons at the cost of memory consumption on holding the center of each class.
- S3-C77: Semantic bootstrap cleaning by Wu et al. [57] re-labels noisy samples according to the softmax probabilities and requires time-consuming iterations: twice refinement steps are used in [57]
- S3-D19: Noise-resistant loss of Zhong et al. [20]: uses a hypothetical training label that is a convex combination of the original label with probability ρ and the label predicted by the current model with probability 1 − ρ.
- S3-C78: Target problem scale that earlier sub-class work has not considered: large-scale face recognition (e.g. 0.5 million classes) under massive noise (e.g. around 50% noisy samples within the training data)
- S3-X19: Training the generator of a GAN requires access to the original data.
- S3-X20: Optimizing the image pixels by gradient descent requires heavy regularization terms, such as total variation [31] or Gaussian blur [71], because the pixel space is so large compared to the feature space.
- S3-F01: L_1 = -log( e^(W_{y_i}^T x_i + b_{y_i}) / sum_{j=1}^{N} e^(W_j^T x_i + b_j) ); x_i in R^d = deep feature of the i-th sample, belonging to the y_i-th class; W_j in R^d = j-th column of the weight W in R^(d x N); b_j in R^N = bias term (as printed); N = class number; L_1 = softmax loss
- S3-C01: Embedding feature dimension d = 512
- S3-C02: Bias b_j = 0 (fixed for simplicity)
- S3-F02: W_j^T x_i = ‖W_j‖ ‖x_i‖ cos(theta_j); theta_j = angle between the weight W_j and the feature x_i
- S3-R03: The individual weight is fixed to ‖W_j‖ = 1 by l2 normalization, and the embedding feature ‖x_i‖ is fixed by l2 normalization and re-scaled to s, so predictions depend only on the angle between the feature and the weight.
- S3-D07: Feature scale s: the radius of the hypersphere on which the learned embedding features are distributed.
- S3-F03: L_2 = -log( e^(s cos(theta_{y_i})) / ( e^(s cos(theta_{y_i})) + sum_{j=1, j != y_i}^{N} e^(s cos(theta_j)) ) ); s = feature scale; theta_j = angle between W_j and x_i; y_i = ground truth class; N = class number; L_2 = normalized softmax loss (Norm-Softmax)
- S3-D20: The additive angular margin penalty is equal to the geodesic distance margin penalty in the normalized hypersphere, because angle and arc correspond exactly there; the name ArcFace comes from this.
- S3-F04: L_3 = -log( e^(s cos(theta_{y_i} + m)) / ( e^(s cos(theta_{y_i} + m)) + sum_{j=1, j != y_i}^{N} e^(s cos(theta_j)) ) ); m = additive angular margin penalty between x_i and W_{y_i}; s = feature scale; theta_j = angle between W_j and x_i; y_i = ground truth class; N = class number; L_3 = ArcFace loss
- S3-C63: 2-D toy experiment: face images from 8 different identities, around 1,500 images/class, train 2-D feature embedding networks with the Norm-Softmax and ArcFace loss
- S3-I01: ArcFace training pipeline shapes: normalized embedding feature x_i in R^512; normalized sub-centers W in R^(512 x N x K); subclass-wise cosine similarity S in R^(N x K) = W^T x_i; class-wise cosine similarity S' in R^(N x 1) after max pooling over K; K=1 is ArcFace, K=3 is an example of sub-center ArcFace.
- S3-R04: Step order: l2-normalize x_i and W, compute W^T x_i, max pool over sub-centers, take arccos to get theta_{y_i}, add m to the target angle only, compute cos(theta_{y_i} + m), multiply all logits by s, then softmax and cross-entropy loss.
- S3-F05: L_4 = -log( e^(s (cos(m_1 theta_{y_i} + m_2) - m_3)) / ( e^(s (cos(m_1 theta_{y_i} + m_2) - m_3)) + sum_{j=1, j != y_i}^{N} e^(s cos(theta_j)) ) ); m_1 = multiplicative angular margin (SphereFace); m_2 = additive angular margin (ArcFace); m_3 = additive cosine margin (CosFace); s = feature scale; theta_j = angle between W_j and x_i; y_i = ground truth class; N = class number
- S3-C03: Margin settings (m_1, m_2, m_3): Softmax (1.00, 0.00, 0.00); SphereFace (m=4, lambda=5); SphereFace (1.35, 0.00, 0.00); ArcFace (1.00, 0.50, 0.00); CosFace (1.00, 0.00, 0.35); CM1 (1.00, 0.30, 0.20); CM2 (0.90, 0.40, 0.15)
- S3-F12: Target logit with combined margin penalty = cos(m_1 theta + m_2) - m_3; theta = angle between the feature and the target center; m_1 = multiplicative angular margin; m_2 = additive angular margin; m_3 = additive cosine margin
- S3-C04: Angle between W_{y_i} and x_i starts from around 90° (random initialization) and ends at around 30° during ArcFace training; target logit curves are shown within [20°, 100°]
- S3-C79: Histogram of the angle between the feature and the target center during ArcFace training, axis 20 to 100 degrees, no point values printed; approximate peaks read from the plot: start ~90°, middle ~48°, end ~35°
- S3-D08: ArcFace has a constant linear angular margin throughout the whole interval; SphereFace and CosFace only have a nonlinear angular margin.
- S3-C05: SphereFace margin m = 1.35 with the arc-cosine implementation gives similar performance to the original SphereFace without convergence difficulty
- S3-F06: L_5 = L_2 + (1/pi) theta_{y_i}; L_2 = eq.2; theta_{y_i} = angle between the sample and the ground truth center; L_5 = Intra-Loss
- S3-F07: L_6 = L_2 - (1/(pi (N-1))) sum_{j=1, j != y_i}^{N} arccos(W_{y_i}^T W_j); L_2 = eq.2; W_j = center of class j; y_i = ground truth class; N = class number; L_6 = Inter-Loss
- S3-F08: Triplet-loss in angular form: arccos(x_i^pos x_i) + m <= arccos(x_i^neg x_i); x_i = feature of the sample; x_i^pos = positive sample feature; x_i^neg = negative sample feature; m = angle/arc margin
- S3-X03: ArcFace assumes that training data are clean, which is not true especially when the dataset is in large scale.
- S3-F09: L_7 = -log( e^(s cos(theta_{y_i} + m)) / ( e^(s cos(theta_{y_i} + m)) + sum_{j=1, j != y_i}^{N} e^(s cos(theta_j)) ) ); theta_j = arccos( max_k ( W_{j_k}^T x_i ) ), k in {1, ..., K}; W_{j_k} = k-th sub-center of class j; K = sub-centers per class; s = feature scale; m = additive angular margin; y_i = ground truth class; N = class number; L_7 = sub-center ArcFace loss
- S3-X11: Some sub-classes are empty because K = 10 is too large for a particular identity (CASIA example).
- S3-R28: For the angle distribution on CASIA (Fig.6(b)), the pre-trained ArcFace model predicts the feature center of each identity, and then the angle between the sample and its corresponding feature center is calculated.
- S3-C80: Angles between CASIA samples and their corresponding centers, axis 0 to 120 degrees, no point values printed; approximate peaks read from the plot: dominant sub-class ~34°; non-dominant sub-class two peaks, ~53° and ~89°
- S3-C06: Noise percentage estimate of the CASIA dataset: 9.3% ~ 13.0%
- S3-C07: Hard threshold usually used to remove the noisy tail: angle >= 77° or cosine <= 0.225
- S3-C08: On CASIA with sub-center ArcFace (K = 10), the majority of clean faces (85.6%) go to the dominant sub-class
- S3-X04: Using sub-classes improves robustness under noise but undermines intra-class compactness, because hard samples are also kept away.
- S3-C09: MS1MV0: around 10M images of 100K identities, estimated noise percentage around 47.1% ~ 54.4%; MS1MV3: around 5.1M images of 93K identities
- S3-C10: Sample categories on [MS1MV0, ResNet50, Sub-center ArcFace K=3]: easy clean in dominant sub-classes 57.24%; hard noisy in dominant sub-classes 12.40%; hard clean in non-dominant sub-classes 4.28%; easy noisy in non-dominant sub-classes 26.08%
- S3-C11: On [MS1MV0, ResNet50, ArcFace K=1]: clean 61.53%, noisy 38.47%; sub-center ArcFace decreases the noise rate from 38.47% to 12.40%
- S3-X12: No constraint is set on sub-centers, so the sub-centers of each identity can be quite different and even orthogonal.
- S3-C81: Angle histograms on MS1MV0, axis 0 to 120 degrees, no point values printed for the angles; approximate peaks read from the plots: (a) K=1, to corresponding centers: clean ~42° with a second lower peak ~72°, noisy ~85°; (b) K=3, dominant samples to closest sub-centers: clean ~40°, noisy ~79°; (c) K=3, non-dominant samples to closest sub-centers: clean ~41°, noisy ~77°; (d) K = 3 ↓ 1, non-dominant samples to dominant sub-centers: clean ~80°, noisy ~89°
- S3-C12: Constant angle threshold that drops most of the high-confident noisy samples: between 70° and 80°
- S3-R05: Data cleaning procedure: drop non-dominant sub-centers after the network has enough discriminative power, drop high-confident noisy data by a constant angle threshold, then retrain the ArcFace model from scratch on the automatically cleaned dataset.
- S3-D09: K = 3 ↓ 1: sub-center ArcFace with non-dominant sub-centers dropping.
- S3-D17: BN statistics: the training distribution is stored in BN layers "via running mean and running variance"; eq.8 is written with the mean mu_i and the standard deviation sigma_i.
- S3-F10: L_8 = sum_{i=0}^{L} ‖mu~_i^r - mu_i‖_2^2 + ‖sigma~_i^r - sigma_i‖_2^2; mu~_i^r / sigma~_i^r = mean / standard deviation of the distribution at layer i (text prints them without the tilde); mu_i / sigma_i = mean / standard deviation parameters stored in the i-th BN layer of a pre-trained ArcFace model; L = BN layers; L_8 = statistic prior loss
- S3-F11: Face generation objective: L_3 + lambda L_8, lambda = 0.05, optimized for T steps; L_3 = ArcFace loss (eq.3); L_8 = statistic prior loss (eq.8)
- S3-R06: Face Image Generation: input model M with L BN layers and class label y_i; output a batch of generated face images I^r; generate I^r from Gaussian (mu = 0, sigma = 1); get mu_i, sigma_i from BN layers of M, i in 0..L; for j = 1..T: forward propagate M(I^r) and calculate ArcFace loss, get mu~_i and sigma~_i from intermediate activations, compute the statistic loss (eq.8), backward propagate and update I^r.
- S3-R07: For open-set face generation, the classification loss is replaced by the l2 loss between feature pairs, so a face image can be restored from any embedding feature.
- S3-D10: Close-set face generation: reconstructs face images only from the class centers stored in the linear weight, so it is limited to training subjects.

## Training and test setup
- S3-I02: Model input: normalized face crops (112 x 112) generated by utilizing five facial points predicted by RetinaFace.
- S3-I03: Embedding network: ResNet50 or ResNet100 without the bottleneck structure; after the last convolutional layer a BN-Dropout-FC-BN structure gives the final 512-D embedding feature.
- S3-D12: Notation ([training dataset, network structure, loss]) identifies an experimental setting.
- S3-C18: ArcFace feature scale s = 64
- S3-C19: ArcFace angular margin m = 0.5
- S3-C20: Training: batch size 512; eight NVIDIA Tesla P40 (24GB) GPUs; SGD optimizer; momentum 0.9; weight decay 5e-4; implemented by MXNet
- S3-C21: Learning rate schedule on CASIA: starts from 0.1, divided by 10 at 20, 28 epochs, finished at 32 epochs
- S3-C22: Learning rate schedule on VGG2: decreased at 6, 9 epochs, finished at 12 epochs
- S3-C23: Learning rate schedule on MS1MV3 and IBUG-500K: reduced at 8, 14 epochs, terminated at 18 epochs, with reference to the verification accuracy on CFP-FP and AgeDB
- S3-R09: Sub-center ArcFace training on MS1MV0: train the first round model (K=3) with the MS1MV3 schedule, drop non-dominant sub-centers (K = 3 ↓ 1) and high-confident noisy data (> 75°) off-line with the first round model, then retrain from scratch on the cleaned data.
- S3-R10: Sub-center ArcFace on Celeb500K uses the same procedure with the learning rate schedule of IBUG-500K.
- S3-R11: At test time only the feature embedding network is kept, without the fully connected layer, and a 512-D feature is extracted for each normalized face.
- S3-C24: Embedding network size without the fully connected layer: 160MB for ResNet50, 250MB for ResNet100
- S3-C25: Feature extraction time: 8.9 ms/face for ResNet50, 15.4 ms/face for ResNet100
- S3-R12: The embedding feature of a template or a video is the feature center of all images from the template or all frames from the video.

## Data sets
- S3-X05: A pre-trained ArcFace model can generate identity-preserved face images for subjects inside and outside the training data by using only the network gradient and BN priors.
- S3-C13: #Identity, #Image: CASIA 10K, 0.5M; VGG2 9.1K, 3.3M; MS1MV0 100K, 10M; MS1MV3 93K, 5.1M; Celeb500K 500K, 50M; IBUG-500K 493K, 11.96M
- S3-C14: #Identity, #Image/Video ("(D)" = distractors): LFW 5,749, 13,233; YTF 1,595, 3,425; CFP-FP 500, 7,000; CPLFW 5,749, 11,652; AgeDB 568, 16,488; CALFW 5,749, 12,174; MegaFace 530, 1M (D); IJB-B 1,845, 76.8K; IJB-C 3,531, 148.8K; LFR2019-Image 5.7K, 1.58M(D); LFR2019-Video 10K, 200K
- S3-R20: Ethnicity-specific annotators (e.g. African, Caucasian, Indian and Asian) are employed for large-scale face image annotations, because boundary cases (e.g. hard samples and noisy samples) are very hard to distinguish if the annotator is not familiar with the identity.
- S3-C15: Celeb500K: 25M images of 500K identities are downloaded, and RetinaFace detects faces larger than 50 x 50 from the original images
- S3-D11: IBUG-500K: 11.96 million images of 493K identities, made by combining the automatically cleaned MS1MV0 and Celeb500K after removing the overlap identities (about 50K) through the ID string.
- S3-R08: During training, verification datasets (e.g. LFW, CFP-FP, AgeDB) are used to check the convergence status of the model.
