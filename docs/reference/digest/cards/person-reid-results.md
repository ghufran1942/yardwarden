# person-reid-results

OSNet data sets, accuracy and size tables, cross-domain results. Locators: `sources/<ID>.md`.

## Data sets
- S4-C07: Market1501: # IDs (train-query-gallery) 751-750-751; # images (train-query-gallery) 12936-3368-15913.
- S4-C08: CUHK03: # IDs (train-query-gallery) 767-700-700; # images (train-query-gallery) 7365-1400-5332.
- S4-C09: Duke (DukeMTMC-reID): # IDs (train-query-gallery) 702-702-1110; # images (train-query-gallery) 16522-2228-17661.
- S4-C10: MSMT17: # IDs (train-query-gallery) 1041-3060-3060; # images (train-query-gallery) 30248-11659-82161.
- S4-C11: VIPeR: # IDs (train-query-gallery) 316-316-316; # images (train-query-gallery) 632-632-632.
- S4-C12: GRID: # IDs (train-query-gallery) 125-125-900; # images (train-query-gallery) 250-125-900.
- S4-R11: For CUHK03, the 767/700 split [86] with the detected images is used.
- S4-R12: For VIPeR and GRID, a single OSNet is first trained from scratch using training images from Market1501, CUHK03, Duke and MSMT17 (Mix4), and then fine-tuned.
- S4-C13: Results on VIPeR and GRID are averaged over 10 random splits.
- S4-D09: Mix4: the training images from Market1501, CUHK03, Duke and MSMT17 combined.

## Re-ID results
- S4-C18: OSNet trained from scratch, R1/mAP (%): Market1501 93.6/81.0; CUHK03 57.1/54.2; Duke 84.7/68.6; MSMT17 71.0/43.3.
- S4-C19: OSNet fine-tuned from ImageNet, R1/mAP (%): Market1501 94.8/84.9; CUHK03 72.3/67.8; Duke 88.6/73.5; MSMT17 78.7/52.9.
- S4-C20: Trained-from-scratch baselines, R1/mAP (%), order Market1501; CUHK03; Duke; MSMT17 (- = not available): ShuffleNet 84.8/65.0; 38.4/37.2; 71.6/49.9; 41.5/19.9. MobileNetV2 87.0/69.5; 46.5/46.0; 75.2/55.8; 50.9/27.0. BraidNet 83.7/69.5; -; 76.4/59.5; -. HAN 91.2/75.7; 41.7/38.6; 80.5/63.8; -.
- S4-C21: Baselines, R1/mAP (%), order Market1501; CUHK03; Duke; MSMT17 (- = not available): DaRe 89.0/76.0; 63.3/59.0; 80.2/64.5; -. PNGAN 89.4/72.6; -; 73.6/53.2; -. KPM 90.1/75.3; -; 80.3/63.2; -. MLFN 90.0/74.3; 52.8/47.8; 81.0/62.8; -. FDGAN 90.5/77.7; -; 80.0/64.5; -. DuATM 91.4/76.6; -; 81.8/64.6; -. Bilinear 91.7/79.6; -; 84.4/69.3; -. G2G 92.7/82.5; -; 80.7/66.4; -.
- S4-C22: Baselines, R1/mAP (%), order Market1501; CUHK03; Duke; MSMT17 (- = not available): DeepCRF 93.5/81.6; -; 84.9/69.5; -. PCB 93.8/81.6; 63.7/57.5; 83.3/69.2; 68.2/40.4. SGGNN 92.3/82.8; -; 81.1/68.2; -. Mancs 93.1/82.3; 65.5/60.5; 84.9/71.8; -. AANet 93.9/83.4; -; 87.7/74.3; -. CAMA 94.7/84.5; 66.6/64.2; 85.8/72.9; -. IANet 94.4/83.1; -; 87.1/73.4; 75.5/46.8. DGNet 94.8/86.0; -; 86.6/74.8; 77.2/52.3.
- S4-R39: VIPeR and GRID have only hundreds of training images, so training on the large re-ID datasets and fine-tuning on VIPeR and GRID is necessary.
- S4-C23: OSNet Rank-1 accuracy (%): VIPeR 68.0; GRID 38.2.
- S4-C24: Baselines, Rank-1 accuracy (%): VIPeR: MuDeep 43.0, DeepAlign 48.7, JLML 50.2, Spindle 53.8, GLAD 54.8, HydraPlus-Net 56.6; GRID: JLML 37.5, others not available.
- S4-C25: T = 4 + unified AG (primary model): Market1501 R1 93.6, mAP 81.0 (%); T = number of streams.
- S4-C26: T = 4 w/ full conv + unified AG: Market1501 R1 94.0, mAP 82.7 (%).
- S4-C27: T = 4 (same depth) + unified AG: Market1501 R1 91.7, mAP 77.9 (%).
- S4-C28: T = 4 + concatenation: Market1501 R1 91.4, mAP 77.4 (%).
- S4-C29: T = 4 + addition: Market1501 R1 92.0, mAP 78.2 (%).
- S4-C30: T = 4 + separate AGs: Market1501 R1 92.9, mAP 80.2 (%).
- S4-C31: T = 4 + unified AG (stream-wise): Market1501 R1 92.6, mAP 80.0 (%).
- S4-C32: T = 4 + learned-and-fixed gates: Market1501 R1 91.6, mAP 77.5 (%).
- S4-C33: T = 1: Market1501 R1 86.5, mAP 67.7 (%).
- S4-C34: T = 2 + unified AG: Market1501 R1 91.7, mAP 77.0 (%).
- S4-C35: T = 3 + unified AG: Market1501 R1 92.8, mAP 79.9 (%).
- S4-C36: Input size for resolution multiplier gamma: gamma = 0.75: 192 x 96; gamma = 0.5: 128 x 64; gamma = 0.25: 64 x 32.
- S4-C37: beta 1.0, gamma 1.0: # params 2.2M, Mult-Adds 978.9M, Market1501 R1 94.8, mAP 84.9 (%); beta = width multiplier, gamma = resolution multiplier.
- S4-C38: beta 0.75, gamma 1.0: # params 1.3M, Mult-Adds 571.8M, Market1501 R1 94.5, mAP 84.1 (%).
- S4-C39: beta 0.5, gamma 1.0: # params 0.6M, Mult-Adds 272.9M, Market1501 R1 93.4, mAP 82.6 (%).
- S4-C40: beta 0.25, gamma 1.0: # params 0.2M, Mult-Adds 82.3M, Market1501 R1 92.2, mAP 77.8 (%).
- S4-C41: beta 1.0, gamma 0.75: # params 2.2M, Mult-Adds 550.7M, Market1501 R1 94.4, mAP 83.7 (%).
- S4-C42: beta 1.0, gamma 0.5: # params 2.2M, Mult-Adds 244.9M, Market1501 R1 92.0, mAP 80.3 (%).
- S4-C43: beta 1.0, gamma 0.25: # params 2.2M, Mult-Adds 61.5M, Market1501 R1 86.9, mAP 67.3 (%).
- S4-C44: beta 0.75, gamma 0.75: # params 1.3M, Mult-Adds 321.7M, Market1501 R1 94.3, mAP 82.4 (%).
- S4-C45: beta 0.75, gamma 0.5: # params 1.3M, Mult-Adds 143.1M, Market1501 R1 92.9, mAP 79.5 (%).
- S4-C46: beta 0.75, gamma 0.25: # params 1.3M, Mult-Adds 35.9M, Market1501 R1 85.4, mAP 65.5 (%).
- S4-C47: beta 0.5, gamma 0.75: # params 0.6M, Mult-Adds 153.6M, Market1501 R1 92.9, mAP 80.8 (%).
- S4-C48: beta 0.5, gamma 0.5: # params 0.6M, Mult-Adds 68.3M, Market1501 R1 91.7, mAP 78.5 (%).
- S4-C49: beta 0.5, gamma 0.25: # params 0.6M, Mult-Adds 17.2M, Market1501 R1 85.4, mAP 66.0 (%).
- S4-C50: beta 0.25, gamma 0.75: # params 0.2M, Mult-Adds 46.3M, Market1501 R1 91.6, mAP 76.1 (%).
- S4-C51: beta 0.25, gamma 0.5: # params 0.2M, Mult-Adds 20.6M, Market1501 R1 88.7, mAP 71.8 (%).
- S4-C52: beta 0.25, gamma 0.25: # params 0.2M, Mult-Adds 5.2M, Market1501 R1 79.1, mAP 56.0 (%).

## Attributes, CIFAR, ImageNet
- S4-C53: PA-100K person attribute dataset: 80K training images, 10K test images, 26 attributes per image (e.g. male/female, wearing glasses, carrying hand bag).
- S4-R21: Attribute recognition is evaluated by five metrics: mean Accuracy (mA), and four instance-based metrics, Accuracy (Acc), Precision (Prec), Recall (Rec) and F1-score (F1), defined in [26].
- S4-I17: For attribute recognition, a sigmoid-activated attribute prediction layer is added on the top of OSNet.
- S4-R22: Attribute recognition is supervised by the weighted multi-label classification loss [24, 33], with random translation and mirroring as data augmentation.
- S4-C54: Attribute training from scratch: SGD, momentum 0.9, initial learning rate 0.065, 50 epochs, learning rate decayed by 0.1 at 30 and 40 epochs.
- S4-C55: Threshold for attribute classification on predicted likelihood: 50%.
- S4-C77: Example likelihoods on ground-truth attributes predicted by OSNet (illustrative; all correct at threshold 50% except Side in (c), shown in red as incorrect): (a) Female 93.4%, Age 18-60 99.9%, Front 52.5%, Short Sleeve 100.0%, Upper Logo 94.5%, Shorts 99.9%; (b) Age18-60 99.8%, Back 95.7%, Glasses 96.4%, Long Sleeve 91.8%, Trousers 99.9%; (c) Female 95.0%, Age 18-60 99.9%, Side 10.7%, Shoulder Bag 99.9%, Long Sleeve 99.7%, Trousers 98.3%.
- S4-C56: PA-100K results (%), mA/Acc/Prec/Rec/F1: DeepMar 72.7/70.4/82.2/80.4/81.3; HydraPlusNet 74.2/72.2/83.0/82.1/82.5; OSNet 74.6/76.0/88.3/82.5/85.3.
- S4-C57: CIFAR10/100: 50K training images and 10K test images, each 32 x 32; training images per class 500 (CIFAR100) vs. 5,000 (CIFAR10) (p.9 col.1).
- S4-R40: On CIFAR10/100, OSNet is trained following the setting in [15, 74].
- S4-I18: A deeper OSNet is constructed by increasing the number of staged bottlenecks from 2-2-2 to 3-8-6.
- S4-R41: On CIFAR10/100, error rate is reported as the metric.
- S4-C58: Error rate (%) CIFAR10/CIFAR100 (depth, # params): pre-act ResNet (164, 1.7M) 5.46/24.33; pre-act ResNet (1001, 10.2M) 4.92/22.71; Wide ResNet (40, 8.9M) 4.97/22.89; Wide ResNet (16, 11.0M) 4.81/22.07; DenseNet (40, 1.0M) 5.24/24.42; DenseNet (100, 7.0M) 4.10/20.20; OSNet (78, 2.2M) 4.41/19.21; OSNet (210, 4.6M) 4.18/18.88; pointwise and depthwise convolutions are counted as separate layers.
- S4-R42: All methods in Table 8 (CIFAR10/100) use translation and mirroring for data augmentation.
- S4-C59: Error rate (%) CIFAR10/CIFAR100: T = 1 5.49/21.78; T = 4 + addition 4.72/20.24; T = 4 + unified AG 4.41/19.21; T = number of streams.
- S4-C60: OSNet on ImageNet-2012 validation set, single-crop top1 accuracy (%): beta 0.5: 1.1M params, 424M Mult-Adds, 69.5; beta 0.75: 1.8M params, 885M Mult-Adds, 73.5; beta 1.0: 2.7M params, 1511M Mult-Adds, 75.5; beta = width multiplier.
- S4-C61: Baselines on ImageNet-2012, single-crop top1 accuracy (%), (beta, # params, Mult-Adds): SqueezeNet (1.0, 1.2M, -) 57.5; MobileNetV1 (0.5, 1.3M, 149M) 63.7; MobileNetV1 (0.75, 2.6M, 325M) 68.4; MobileNetV1 (1.0, 4.2M, 569M) 70.6; ShuffleNet (1.0, 2.4M, 140M) 67.6; ShuffleNet (1.5, 3.4M, 292M) 71.5; ShuffleNet (2.0, 5.4M, 524M) 73.7; MobileNetV2 (1.0, 3.4M, 300M) 72.0; MobileNetV2 (1.4, 6.9M, 585M) 74.7; beta = width multiplier.
- S4-C62: ImageNet training: SGD, initial learning rate 0.4, batch size 1024, weight decay 4e-5, 120 epochs.
- S4-R23: ImageNet data augmentation is random 224 x 224 crops on 256 x 256 images and random mirroring; evaluation is single-crop, a 224 x 224 centre crop from 256 x 256.
- S4-X03: OSNet has a higher number of mult-adds operations than its main competitors, mainly due to the multi-stream design.
- S4-R24: If both model size and number of Multi-Adds need to be small for a certain application, the latter can be reduced by introducing pointwise convolutions with group convolutions and channel shuffling [78].

## Cross-domain
- S4-D11: OSNet-IBN: OSNet with instance normalisation (IN) added to the lower layers (conv1, conv2), as a backbone for cross-domain re-ID.
- S4-I19: In OSNet-IBN, IN is inserted after the residual connection and before the ReLU function in a bottleneck.
- S4-R25: In the cross-domain setting, models are trained on labelled source data and directly tested on target data (targets Market1501 and Duke; sources Market1501, Duke or MSMT17).
- S4-C63: For cross-domain training, all 126,441 images of 4,101 identities in MSMT17 are used.
- S4-C64: OSNet-IBN training: cross-entropy loss, AMSGrad, batch size 64, weight decay 5e-4, initial learning rate 0.0015, 150 epochs, learning rate decayed by 0.1 every 60 epochs.
- S4-R26: During the first 10 epochs of OSNet-IBN training, only the randomly initialised classification layer is open for training while the ImageNet pre-trained base network is frozen.
- S4-R27: OSNet-IBN images are resized to 256 x 128, with random flip and color jittering as data augmentation.
- S4-X04: Random erasing [87] dramatically decreased the cross-domain results, so it is not used for cross-domain training.
- S4-C65: OSNet-IBN, target Duke, R1/R5/R10/mAP (%): source Market1501 48.5/62.3/67.4/26.7; source MSMT17 67.4/80.0/83.3/45.6.
- S4-C66: OSNet-IBN, target Market1501, R1/R5/R10/mAP (%): source Duke 57.7/73.7/80.0/26.1; source MSMT17 66.5/81.5/86.8/37.2.
- S4-C67: Unsupervised domain adaptation methods, target Duke, R1/R5/R10/mAP (%): source Market1501 + Duke (unlabelled): MMFA 45.3/59.8/66.3/24.7; SPGAN 46.4/62.3/68.0/26.2; TJ-AIDL 44.3/59.6/65.0/23.0; ATNet 45.1/59.5/64.2/24.9; CamStyle 48.4/62.5/68.9/25.1; HHL 46.9/61.0/66.7/27.2; ECN 63.3/75.8/80.4/40.4; source MSMT17 + Duke (unlabelled): MAR 67.1/79.8/-/48.0; PAUL 72.0/82.7/86.0/53.2.
- S4-C68: Unsupervised domain adaptation methods, target Market1501, R1/R5/R10/mAP (%): source Duke + Market1501 (unlabelled): MMFA 56.7/75.0/81.8/27.4; SPGAN 57.7/75.8/82.4/26.7; TJ-AIDL 58.2/74.8/81.1/26.5; ATNet 55.7/73.2/79.4/25.6; CamStyle 58.8/78.2/84.3/27.4; HHL 62.2/78.8/84.0/31.4; ECN 75.1/87.6/91.6/43.0; source MSMT17 + Market1501 (unlabelled): MAR 67.7/81.9/-/40.0; PAUL 68.5/82.4/87.4/40.1.
- S4-D12: OSNet-AIN: an improved OSNet-IBN that achieves better cross-domain performance via neural architecture search [92].

## Supplement tables and rule of thumb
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
- S4-R34: Suggested recipe: train OSNet with cross-entropy loss + triplet loss + DML, and test with model ensemble.
- S4-C76: Rule-of-thumb triplet loss balancing weight lambda_t = 0.5.
