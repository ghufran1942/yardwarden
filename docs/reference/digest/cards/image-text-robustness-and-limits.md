# image-text-robustness-and-limits

CLIP representation quality, distribution shift, human comparison, data overlap, limits, bias, surveillance. Locators: `sources/<ID>.md`.

## Representation and robustness
- S7-D11: Linear probe: fitting a linear classifier on a representation extracted from the model and measuring its performance on various datasets
- S7-R34: Representation quality is evaluated with linear classifiers instead of end-to-end fine-tuning
- S7-C37: Evaluation size: 66 models on 27 datasets = 1782 evaluations
- S7-C38: CLIP vision transformers are about 3x more compute efficient than CLIP ResNets
- S7-C39: Best overall model ViT-L/14 at 336 pixels outperforms the best existing model by an average of 2.6% on the 12 dataset suite and 5% on the 27 dataset suite
- S7-C168: On the 27 dataset evaluation suite, all CLIP models, regardless of scale, outperform all evaluated systems in terms of compute efficiency
- S7-C40: Logistic regression on CLIP minus EfficientNet L2 NS, score (%): SST2 +23.6, Country211 +22.7, HatefulMemes +18.8, StanfordCars +15.9, GTSRB +14.7, SUN397 +6.5, Kinetics700 +6.2, RESISC45 +5.1, FER2013 +4.5, Food101 +3.9, FGVCAircraft +3.2, UCF101 +3.1, KITTI Distance +2.3, Birdsnap +1.4, Flowers102 +1.4, Caltech101 +1.3, EuroSAT +0.9, MNIST +0.6, DTD +0.5, VOC2007 +0.5, STL10 +0.0, OxfordPets -0.5, CIFAR10 -0.8, PatchCamelyon -1.2, CIFAR100 -1.7, CLEVRCounts -2.4, ImageNet -3.0
- S7-C41: CLIP features outperform Noisy Student EfficientNet-L2 on 21 of the 27 datasets
- S7-C181: ImageNet-1K has only a single label for all traffic and street signs
- S7-X26: Noisy Student EfficientNet-L2 slightly outperforms CLIP on low-resolution datasets such as CIFAR10 and CIFAR100, which the authors suspect is at least partly due to the lack of scale-based data augmentation in CLIP
- S7-D12: Natural distribution shift datasets (7): ImageNetV2, ImageNet Sketch, Youtube-BB, ImageNet-Vid, ObjectNet, ImageNet Adversarial, ImageNet Rendition; all consist of novel images collected from a variety of sources
- S7-D13: Synthetic distribution shift: shifts created by perturbing existing images in various ways, such as ImageNet-C, Stylized ImageNet, or adversarial attacks
- S7-R35: Robustness is reported as average accuracy across all 7 natural distribution shift datasets and average accuracy across the corresponding class subsets of ImageNet unless otherwise specified
- S7-F13: Youtube-BB and ImageNet-Vid accuracy = average of pm-0 and pm-10 accuracy; pm-0, pm-10 = the two evaluation settings of these datasets
- S7-C42: A ResNet-101 makes 5 times as many mistakes on the natural distribution shifts as on the ImageNet validation set
- S7-F14: Accuracy under distribution shift is well modeled as a linear function of logit-transformed (ImageNet) accuracy
- S7-D14: Effective robustness: improvements in accuracy under distribution shift above what is predicted by the documented relationship between in-distribution and out-of-distribution accuracy
- S7-D15: Relative robustness: any improvement in out-of-distribution accuracy
- S7-R60: Robustness analysis should distinguish between effective and relative robustness, and robustness techniques should aim to improve both (Taori et al. 2020)
- S7-C182: Task shift comparison (transfer score against ImageNet score, %): linear probe average over the 12 datasets of Kornblith et al. (left) and linear probe average over 26 datasets (right)
- S7-X08: A zero-shot model can still exploit spurious correlations that are shared between the pre-training and evaluation distributions
- S7-X42: A zero-shot model should not be able to exploit spurious correlations or patterns that hold only on a specific distribution, since it is not trained on that distribution
- S7-C43: Zero-shot CLIP models reduce the gap between ImageNet accuracy and accuracy under distribution shift by up to 75%
- S7-C44: Adapting CLIP to ImageNet with an L2 regularized logistic regression classifier on CLIP features, change from zero-shot ImageNet classifier accuracy (%): ImageNet +9.2 (to 85.4% overall), ImageNetV2 +5.8, Youtube-BB +0.6, ImageNet Vid -0.5, ImageNet-A -1.9, ImageNet Sketch -2.8, ObjectNet -3.8, ImageNet-R -4.7
- S7-C183: The 9.2% increase in ImageNet accuracy from supervised adaptation corresponds to roughly 3 years of improvement in SOTA; the resulting 85.4% ties the accuracy of the 2018 SOTA from Mahajan et al. (2018)
- S7-F19: Ideal robust model (y = x); x = average on class subsampled ImageNet (top-1, %), y = average on 7 natural distribution shift datasets (top-1, %)
- S7-C184: Linear fits on logit transformed values are shown with bootstrap estimated 95% confidence intervals
- S7-C45: ImageNet ResNet101 / zero-shot CLIP / Δ score: ImageNet 76.2 / 76.2 / 0%; ImageNetV2 64.3 / 70.1 / +5.8%; ImageNet-R 37.7 / 88.9 / +51.2%; ObjectNet 32.6 / 72.3 / +39.7%; ImageNet Sketch 25.2 / 60.2 / +35.0%; ImageNet-A 2.7 / 77.1 / +74.4%
- S7-C185: The example class of Figure 13, bananas, is shared across 5 of the 7 natural distribution shift datasets
- S7-X43: Two of the 7 transfer datasets, Youtube-BB and ImageNet-Vid, consist of superclasses of ImageNet, which presents a problem when trying to use the fixed 1000-way classifier of an ImageNet model to make predictions
- S7-R36: A custom zero-shot classifier is generated for each dataset directly based on its class names, instead of max-pooling predictions across sub-classes according to the ImageNet class hierarchy
- S7-C46: Dataset-specific zero-shot classifiers (adapt to class shift) improve average effective robustness by 5%; change (%): Youtube-BB +26.9, ImageNet Vid +8.3, ObjectNet +2.3, ImageNet Sketch 0, ImageNet-R 0, ImageNet-A 0, ImageNetV2 0, ImageNet 0
- S7-X09: Few-shot and fully supervised adaptation reduces effective robustness: the benefit is mostly gone for the fully supervised model, and zero-shot CLIP is more robust than a few-shot model with equivalent ImageNet performance
- S7-C186: Robustness continuum of logistic regression classifiers on the best CLIP model's features: 0-shot, 1-shot, 2-shot, 4-shot ..., 128-shot, and fully supervised (points labeled 0, 1, 2, 4, 8, 16, 32, 64, 128, all in Fig.15); 16-shot matches zero-shot CLIP on ImageNet but is less robust
- S7-C47: Human study: five humans looked at each of 3669 images in the Oxford IIT Pets test split and selected from 37 cat or dog breeds or 'I don't know', with zero, one or two sample images per breed
- S7-X44: In the zero-shot case of the human study, the humans were given no examples of the breeds and labeled them without an internet search
- S7-X45: The human few-shot tasks and the model's few-shot performance do not correspond perfectly, since the model cannot refer to sample images in the way that the humans can
- S7-C48: Human worker checks: 94% accuracy on STL-10 and 97-100% on the subset of attention check images
- S7-C49: Accuracy / majority vote on full dataset / accuracy on guesses / majority vote accuracy on guesses (average per-class accuracy, %): Zero-shot human 53.7 / 57.0 / 69.7 / 63.9; Zero-shot CLIP 93.5 / 93.5 / 93.5 / 93.5; One-shot human 75.7 / 80.3 / 78.5 / 81.2; Two-shot human 75.7 / 85.0 / 79.2 / 86.1
- S7-D16: Guesses: restricting the dataset to where participants selected an answer other than "I don't know"
- S7-D17: Majority vote: taking the most frequent (exclusive of ties) answer per image
- S7-C187: Humans went from a performance average of 54% to 76% with just one training example per class, and the marginal gain from an additional training example is minimal

## Data overlap
- S7-D26: Difficulty of an image category for CLIP: measured as probability of the correct label
- S7-R37: Overlap analysis: run a duplicate detector on each evaluation dataset's examples, manually inspect the found nearest neighbors, and set a per dataset threshold to keep high precision while maximizing recall
- S7-D18: Overlap: subset containing all examples which have a similarity to a training example above the threshold; Clean: all examples below this threshold; All: the unaltered full dataset
- S7-F15: degree of data contamination = (number of examples in Overlap) / (size of All); Overlap = examples above the similarity threshold, All = full dataset
- S7-F16: main metric = All - Clean; difference between the zero-shot accuracy of CLIP RN50x64 on All and on Clean; positive = estimate of how much the overall reported accuracy was inflated by over-fitting to overlapping data
- S7-R38: Run a binomial significance test using the accuracy on Clean as the null hypothesis and compute the one-tailed (greater) p-value for the Overlap subset
- S7-C50: Confidence interval check: 99.5% Clopper-Pearson confidence intervals on Dirty
- S7-C51: Of 35 datasets studied, 9 have no detected overlap; median overlap 2.2%, average overlap 3.2%; accuracy is shifted by more than 0.1% on only 7 datasets, of which 2 are statistically significant after Bonferroni correction
- S7-C52: Max detected improvement 0.6% on Birdsnap (overlap 12.1%); largest overlap Country211 at 21.5% with a 0.2% increase in accuracy
- S7-C53: Only 5 datasets out of 35 have 99.5% Clopper-Pearson confidence intervals that exclude a 0% accuracy difference (2 of them do worse on overlapping data); for only 6 datasets are accuracy improvements statistically significant with a one-sided binomial test
- S7-C188: Several datasets have up to ±20% apparent differences in zero-shot accuracy on detected overlapping vs clean examples
- S7-C189: Significance classes of the overall accuracy change due to overlap: p < 1e-3 CIFAR-100, SUN397; p < 0.05 Birdsnap, FER2013, SUN, Stanford Cars; p > 0.05 Country211 and all unlabeled datasets
- S7-X10: The detector's recall cannot be tractably checked across 400 million examples, and the data distribution may shift between the Overlap and Clean subsets
- S7-C169: Kinetics-700 has an apparent 20% accuracy drop on Overlap, because many "overlaps" are in fact all black transition frames

## Limits
- S7-C54: Around a 1000x increase in compute is estimated to be required for zero-shot CLIP to reach overall state-of-the-art performance
- S7-X11: Zero-shot CLIP performs poorly on several types of fine-grained classification (models of cars, species of flowers, variants of aircraft) and on abstract and systematic tasks such as counting the number of objects in an image
- S7-X12: For novel tasks unlikely to be in the pre-training dataset, such as classifying the distance to the nearest car in a photo, CLIP's performance can be near random
- S7-X13: Zero-shot CLIP generalizes poorly to data that is truly out-of-distribution for it: 88% accuracy on MNIST, below logistic regression on raw pixels
- S7-X14: CLIP is limited to choosing from only those concepts in a given zero-shot classifier and cannot generate novel outputs
- S7-C55: 12.8 billion images are seen over 32 training epochs (405 years at one image per second)
- S7-X15: CLIP's development repeatedly queried performance on full validation sets, which is unrealistic for true zero-shot scenarios, and the 27 dataset collection is co-adapted with the development of CLIP
- S7-X16: The image-text pairs are unfiltered and uncurated and result in CLIP models learning many social biases
- S7-X27: Many complex tasks and visual concepts can be difficult to specify just through text
- S7-X17: CLIP does not optimize for few-shot performance directly, and performance drops when transitioning from a zero-shot to a few-shot setting
- S7-X28: Classifying shoplifters in images taken in a department store is "a task with significant social implications and for which AI may be unfit"
- S7-R39: CLIP's performance and fitness for purpose need to be evaluated, and its broader impacts analyzed in context
- S7-R40: CLIP and models like it need to be analyzed in relation to their specific deployments to understand how bias manifests and identify potential interventions
- S7-R61: Further community exploration will be required to develop broader, more contextual, and more robust testing schemes so that AI developers can better characterize biases in general purpose computer vision models
