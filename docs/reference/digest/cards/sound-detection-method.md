# sound-detection-method

PANNs front end, CNN14, Wavegram, loss, augmentation, transfer strategies. Locators: `sources/<ID>.md`.

## Requirement
- S1-R93: Feature: sound detection.
- S1-R287: Audio recording and face recognition are off by default.
- S1-I02: Analysis group: Detection service (Runs the chosen model), Event engine (Tracks and intrusion rules), Enrichment service (Faces, plates, and sound).
- S1-R317: Build step 11: add text search, license plates, sound detection, autotracking, event summaries, two-way talk, guest access, evidence export, and the learned routine.

## Architectures
- S5-D01: PANNs (pretrained audio neural networks): neural networks trained on the large-scale AudioSet dataset for audio pattern recognition.
- S5-D02: Audio pattern recognition contains several tasks such as audio tagging, acoustic scene classification, music classification, speech emotion classification and sound event detection.
- S5-I01: Source code and pretrained models of PANNs are released at https://github.com/qiuqiangkong/audioset_tagging_cnn
- S5-C103: AudioSet: a dataset containing over 5,000 hours of audio recordings with 527 sound classes.
- S5-C01: Best PANN system (Wavegram-Logmel-CNN) mAP = 0.439 on AudioSet tagging; best previous system mAP = 0.392; Google's system mAP = 0.314.
- S5-C02: PANNs are trained on AudioSet with 1.9 million audio clips with an ontology of 527 sound classes.
- S5-D03: Audio tagging: the task of predicting the presence or absence of audio tags in an audio clip.
- S5-R01: Log mel spectrogram extraction: apply short time Fourier transforms (STFTs) to the time-domain waveform to calculate spectrograms, then apply mel filter banks to the spectrograms, then apply a logarithmic operation.
- S5-R02: PANN CNNs have an extra fully-connected layer added to the penultimate layer to further increase the representation ability.
- S5-C03: The 6-layer CNN consists of 4 convolutional layers with a kernel size of 5 × 5, based on AlexNet.
- S5-C04: The 10- and 14-layer CNNs consist of 4 and 6 convolutional layers, respectively, inspired by the VGG-like CNNs; each convolutional block consists of 2 convolutional layers with a kernel size of 3 × 3.
- S5-R03: Batch normalization is applied between each convolutional layer, and the ReLU nonlinearity is used.
- S5-R04: Average pooling of size 2 × 2 is applied to each convolutional block for downsampling, as 2 × 2 average pooling has been shown to outperform 2 × 2 max pooling.
- S5-R05: Global pooling is applied after the last convolutional layer to summarize the feature maps into a fixed-length vector; the averaged and maximized vectors are summed.
- S5-R06: An extra fully-connected layer is added to the fixed length vectors to extract embedding features.
- S5-R07: For a particular audio pattern recognition task, a linear classifier is applied to the embedding features, followed by a softmax nonlinearity for classification tasks or a sigmoid nonlinearity for tagging tasks.
- S5-R08: Dropout is applied after each downsampling operation and fully connected layers to prevent systems from overfitting.
- S5-D04: Table notation: the number after the "@" symbol is the number of feature maps; MP is max pooling; "Pooling 2×2" is average pooling with size of 2×2.
- S5-R09: The CNN6, CNN10 and CNN14 systems apply an entire audio clip for training without cutting the audio clip into segments.
- S5-X01: Splitting an audio clip into 1-second segments that each inherit the label of the clip (as in VGGish [13]) may lead to incorrect labels.
- S5-I02: VGGish: input log-mel spectrogram 96 frames × 64 mel bins; 3 × 3 @ 64, ReLU; MP 2 × 2; 3 × 3 @ 128, ReLU; MP 2 × 2; (3 × 3 @ 256, ReLU) × 2; MP 2 × 2; (3 × 3 @ 512, ReLU) × 2; MP 2 × 2; Flatten; (FC 4096, ReLU) × 2; FC 527, Sigmoid.
- S5-I03: CNN6: input log-mel spectrogram 1000 frames × 64 mel bins; 5 × 5 @ 64, BN, ReLU; Pooling 2 × 2; 5 × 5 @ 128, BN, ReLU; Pooling 2 × 2; 5 × 5 @ 256, BN, ReLU; Pooling 2 × 2; 5 × 5 @ 512, BN, ReLU; Global pooling; FC 512, ReLU; FC 527, Sigmoid.
- S5-I04: CNN10: input log-mel spectrogram 1000 frames × 64 mel bins; (3 × 3 @ 64, BN, ReLU) × 2; Pooling 2 × 2; (3 × 3 @ 128, BN, ReLU) × 2; Pooling 2 × 2; (3 × 3 @ 256, BN, ReLU) × 2; Pooling 2 × 2; (3 × 3 @ 512, BN, ReLU) × 2; Global pooling; FC 512, ReLU; FC 527, Sigmoid.
- S5-I05: CNN14: input log-mel spectrogram 1000 frames × 64 mel bins; (3 × 3 @ 64, BN, ReLU) × 2; Pooling 2 × 2; (3 × 3 @ 128, BN, ReLU) × 2; Pooling 2 × 2; (3 × 3 @ 256, BN, ReLU) × 2; Pooling 2 × 2; (3 × 3 @ 512, BN, ReLU) × 2; Pooling 2 × 2; (3 × 3 @ 1024, BN, ReLU) × 2; Pooling 2 × 2; (3 × 3 @ 2048, BN, ReLU) × 2; Global pooling; FC 2048, ReLU; FC 527, Sigmoid.
- S5-I06: ResNet22: input log mel spectrogram 1000 frames ×64 mel bins; (3 × 3 @ 512, BN, ReLU) × 2; Pooling 2 × 2; (BasicB @ 64) × 2; Pooling 2 × 2; (BasicB @ 128) × 2; Pooling 2 × 2; (BasicB @ 256) × 2; Pooling 2 × 2; (BasicB @ 512) × 2; Pooling 2 × 2; (3 × 3 @ 2048, BN, ReLU) × 2; Global pooling; FC 2048, ReLU; FC 527, Sigmoid.
- S5-I07: ResNet38: input log mel spectrogram 1000 frames ×64 mel bins; (3 × 3 @ 512, BN, ReLU) × 2; Pooling 2 × 2; (BasicB @ 64) × 3; Pooling 2 × 2; (BasicB @ 128) × 4; Pooling 2 × 2; (BasicB @ 256) × 6; Pooling 2 × 2; (BasicB @ 512) × 3; Pooling 2 × 2; (3 × 3 @ 2048, BN, ReLU) × 2; Global pooling; FC 2048, ReLU; FC 527, Sigmoid.
- S5-I08: ResNet54: input log mel spectrogram 1000 frames ×64 mel bins; (3 × 3 @ 512, BN, ReLU) × 2; Pooling 2 × 2; (BottleneckB @ 64) × 3; Pooling 2 × 2; (BottleneckB @ 128) × 4; Pooling 2 × 2; (BottleneckB @ 256) × 6; Pooling 2 × 2; (BottleneckB @ 512) × 3; Pooling 2 × 2; (3 × 3 @ 2048, BN, ReLU) × 2; Global pooling; FC 2048, ReLU; FC 527, Sigmoid.
- S5-I09: MobileNetV1: 3 × 3 @ 32, BN, ReLU; Pooling 2 × 2; V1Block @ 64; V1Block @ 128; Pooling 2 × 2; V1Block @ 128; V1Block @ 256; Pooling 2 × 2; V1Block @ 256; V1Block @ 512; Pooling 2 × 2; (V1Block @ 512) × 5; V1Block @ 1024; Pooling 2 × 2; V1Block @ 1024; Global pooling; FC, 1024, ReLU; FC, 527, Sigmoid.
- S5-I10: MobileNetV2: 3 × 3 @ 32, BN, ReLU; Pooling 2 × 2; V2Block, t=1 @ 16; (V2Block, t=6 @ 24) × 2; Pooling 2 × 2; (V2Block, t=6 @ 32) × 3; Pooling 2 × 2; (V2Block, t=6 @ 64) × 4; Pooling 2 × 2; (V2Block, t=6 @ 96) × 3; Pooling 2 × 2; (V2Block, t=6 @ 160) × 3; (V2Block, t=6 @ 320) × 1; Global pooling; FC, 1024, ReLU; FC, 527, Sigmoid.
- S5-I11: PANN output: f(x_n) ∈ [0, 1]^K, the presence probabilities of K sound classes; x_n = waveform of an audio clip; n = index of audio clips; label y_n ∈ {0, 1}^K.
- S5-F01: l = − Σ_{n=1}^{N} (y_n · ln f(x_n) + (1 − y_n) · ln(1 − f(x_n)), [parentheses as printed]; l = binary cross-entropy loss; N = number of training clips in AudioSet; x_n = waveform of audio clip n; y_n ∈ {0, 1}^K = label of x_n; f(x_n) ∈ [0, 1]^K = PANN output, presence probabilities; K = number of sound classes.
- S5-R10: In training, the parameters of f(·) are optimized by using gradient descent methods to minimize the loss function l.
- S5-D05: ResNet basic block (BasicB): two convolutional layers with a kernel size of 3 × 3, and a shortcut connection between input and output.
- S5-D06: ResNet bottleneck block (BottleneckB): three convolutional layers with a network-in-network architecture that can be used instead of the basic blocks in a ResNet.
- S5-R11: For the adapted ResNets, two convolutional layers and a downsampling layer are applied on the log mel spectrogram first, to reduce the input log mel spectrogram size.
- S5-C05: ResNet depths: 22-layer ResNet with 8 basic blocks; 38-layer ResNet with 16 basic blocks; 54-layer ResNet with 16 residual blocks.
- S5-D07: Depthwise separable convolution (MobileNets): factorizes a standard convolution into a depthwise convolution and a 1 × 1 pointwise convolution, to reduce the number of parameters and multiply-add operations.
- S5-D08: V1Block and V2Block: MobileNet convolutional blocks of MobileNetV1 and MobileNetV2, consisting of two and three convolutional layers, respectively.
- S5-C06: DaiNet: first-layer kernels of length 80 and stride 4 on the input waveform, a maximum operation on the first convolutional layer, then one-dimensional convolutional blocks with kernel size 3 and stride 4; 18 layers with four convolutional layers in each convolutional block.
- S5-C07: LeeNet: small kernels with length 3 on the waveforms; several one dimensional convolutional layers, each followed by a downsampling layer of size 2; the original LeeNet consists of 11 layers.
- S5-C08: LeeNet24: LeeNet extended to 24 layers by replacing each convolutional layer with a convolutional block that consists of two convolutional layers.
- S5-C09: Res1dNet: LeeNet convolutional blocks replaced with residual blocks; each residual block has two convolutional layers with kernel size 3 and dilations of 1 and 2, respectively; downsampling is applied after each residual block.
- S5-C10: 14 and 24 residual blocks give Res1dNet31 and Res1dNet51 with 31 and 51 layers, respectively.
- S5-X02: One-dimensional CNN systems without a frequency axis can not capture frequency patterns of a sound event with different pitch shifts.
- S5-D09: Wavegram: a feature similar to log mel spectrogram, but learnt using a neural network from the time-domain waveform; it has a time axis and a frequency axis.
- S5-D10: Wavegram-CNN: a time-domain audio tagging system in which the Wavegram replaces the log mel spectrogram as input feature.
- S5-C11: Wavegram front end: a one-dimensional convolutional layer with filter length 11 and stride 5 (Conv1D, k=11, s=5), then three convolutional blocks, each of two convolutional layers with dilations of 1 and 2, each block followed by a downsampling layer with stride 4 (MaxPooling1D, s=4).
- S5-F02: 32,000/5/4/4/4 = 100 frames of features per second; 32,000 = sampling rate in Hz (32 kHz recording); 5 = stride of the first convolutional layer; 4 = stride of each of the three downsampling layers.
- S5-F03: Wavegram reshape: T × C → T × F × C/F, by splitting C channels into C/F groups, each group with F frequency bins; T = number of frames; C = number of channels; F = number of frequency bins.
- S5-R12: CNN14 is applied as a backbone architecture on the extracted Wavegram.
- S5-I12: Wavegram-Logmel-CNN data flow: Waveform → branch 1 [Conv1D, k=11, s=5 → (Conv1D block → MaxPooling1D, s=4) × 3 → Reshape to (N, C, T, F) → Wavegram]; Waveform → branch 2 [Logmel → Conv2D block → Feature maps]; both → Concat → 2D CNN layers → Prediction.
- S5-R13: The Wavegram and the log mel spectrogram are combined along the channel dimension.

## Training data and augmentation
- S5-D11: Data balancing: a technique used to train neural networks on a highly unbalanced dataset.
- S5-D12: Data augmentation: a technique used to augment the dataset, to prevent systems from overfitting during training.
- S5-C12: AudioSet class imbalance: over 900,000 audio clips belong to the categories "Speech" and "Music"; only tens of audio clips belong to the category "Toothbrush".
- S5-X03: Uniform sampling from AudioSet without a data balancing strategy will cause the PANN to overfit to sound classes with more training clips and underfit to sound classes with fewer training clips.
- S5-R14: Balanced sampling: audio clips are approximately equally sampled from all sound classes to constitute a mini-batch ("approximately" because an audio clip may contain more than one tag).
- S5-R40: Mixup [44] and SpecAugment [45] are applied to augment data during training of PANNs.
- S5-D13: Mixup: a way to augment a dataset by interpolating both the input and target of two audio clips from a dataset.
- S5-F04: x = λx_1 + (1 − λ)x_2; y = λy_1 + (1 − λ)y_2; x_1, x_2 = inputs of two audio clips; y_1, y_2 = their targets; x, y = augmented input and target; λ is sampled from a Beta distribution.
- S5-R15: By default, mixup is applied on the log mel spectrogram.
- S5-F05: SpecAugment frequency masking: f consecutive mel frequency bins [f_0, f_0 + f] are masked; f is chosen from a uniform distribution from 0 to a frequency mask parameter f′; f_0 is chosen from [0, F − f]; F = number of mel frequency bins.
- S5-R16: There can be more than one frequency mask in each log mel spectrogram.
- S5-R17: SpecAugment time masking is similar to frequency masking, but is applied in the time domain.
- S5-R18: Transfer strategy "train from scratch": all parameters are randomly initialized; systems are similar to PANNs except for the final fully-connected layer, which depends on the task dependent number of outputs; used as the baseline.
- S5-R19: Transfer strategy "feature extractor": embedding features are calculated by the PANN and used as input to a classifier; the parameters of the PANN are frozen and not trained; only the parameters of the classifier are trained.
- S5-R20: Transfer strategy "fine-tune": all parameters are initialized from the PANN, except the final fully-connected layer which is randomly initialized; all parameters are fine-tuned on D_NewTask (the new task dataset).

## Input processing, training, metrics
- S5-C13: AudioSet: 527 sound classes; training set 2,063,839 audio clips, including a "balanced subset" of 22,160 audio clips with at least 50 audio clips for each sound class; evaluation set 20,371 audio clips.
- S5-C14: Downloaded AudioSet clips (Dec. 2018): 1,934,187 (94%) of the full training set, including 20,550 (93%) of the balanced training set; 18,887 of the evaluation dataset.
- S5-R21: Audio clips shorter than 10 seconds are padded to 10 seconds with silence.
- S5-R22: All audio clips are converted to monophonic and resampled to 32 kHz.
- S5-C15: STFT: Hamming window of size 1024 and a hop size of 320 samples, on 32 kHz audio; leads to 100 frames per second.
- S5-C16: 64 mel filter banks; lower cut-off frequency 50 Hz, upper cut-off frequency 14 kHz, to remove low frequency noise and the aliasing effects.
- S5-I13: The log mel spectrogram of a 10-second audio clip has a shape of 1001 × 64; the extra one frame is caused by applying the "centre" argument when calculating STFT.
- S5-I14: Log mel spectrogram extraction is built into PANNs with torchlibrosa, a PyTorch implementation of functions of librosa: https://github.com/qiuqiangkong/torchlibrosa
- S5-C17: Training: batch size of 32; Adam optimizer with a learning rate of 0.001; 600 k iterations; around 3 days from scratch on a single card Tesla-V100-PCIE-32GB.
- S5-D14: Average precision (AP): the area under the recall and precision curve; it does not depend on the number of true negatives.
- S5-D15: AUC: the area under the false positive rate and true positive rate (recall), which reflects the influence of the true negatives.
- S5-D16: d-prime: a metric that can be calculated directly from AUC (no formula given; cites [1]).
- S5-R23: Metrics mAP, mAUC and d-prime are calculated on individual classes, and then averaged across all classes (macro metrics).
- S5-C18: Training clips per class, ranked 1st to 10th: Music (937,780); Speech (937,432); Vehicle (122,231); Musical (112,337); Inside, small (70,159); Guitar (49,200); Plucked string (42,509); Car (39,503); Singing (39,469); Animal (37,857).
- S5-C19: Training clips per class, ranked 250th to 260th: Canidae, dogs, (1,592); Traditional (1,579); Tabla (1,575); Sad music (1,572); Ska (1,563); Chant (1,559); Scary music (1,539); Liquid (1,533); Traffic noise, (1,523); Carnatic music (1,516).
- S5-C20: Training clips per class, ranked 517th to 527th: Wheeze (114); Hoot (106); Crushing (101); Finger snapping (98); Squawk (96); Pulleys (88); Splinter (88); Creak (87); Gargling (69); Toothbrush (61).

## Transfer
- S5-R32: For transfer to other tasks, all audio recordings are resampled to 32 kHz and converted to monophonic, to be consistent with the PANNs trained on AudioSet.
- S5-D21: Freeze_L1 ("Freeze + 1 layers") and Freeze_L3 ("Freeze + 3 layers"): a PANN as the feature extractor with a classifier of one and three fully-connected layers, respectively, on the embedding features.
- S5-R33: The CNN14 system is adopted for transfer learning.
- S5-R36: For variable-length recordings (DCASE 2018 Task 2), in training break or pad audio recordings into 4-second audio segments; in inference, average the predictions of those segments to obtain the prediction of an audio recording.
- S5-R38: The parameters of a PANN need be fine-tuned to achieve good performance on the RAVDESS classification task, whose recordings may have different distributions of the AudioSet dataset.
- S5-R39: Fine-tuned PANNs always outperform PANNs trained from scratch on new tasks.
