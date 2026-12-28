# image-text-zero-shot-use

CLIP zero-shot classifier, prompts, ensembles, retrieval, zero-shot results. Locators: `sources/<ID>.md`.

## Zero-shot classifier and prompts
- S7-D07: Zero-shot transfer: generalization to unseen datasets, used as a proxy for performing unseen tasks
- S7-C19: Visual N-Grams dictionary = 142,806 visual n-grams, spanning 1- to 5- grams
- S7-R26: For each dataset, the names of all the classes in the dataset are the set of potential text pairings, and the most probable (image, text) pair according to CLIP is predicted
- S7-F12: Zero-shot probability: the cosine similarity of the image embedding and each text embedding is calculated, scaled by a temperature parameter τ, and normalized into a probability distribution via a softmax
- S7-D08: Zero-shot prediction layer: a multinomial logistic regression classifier with L2-normalized inputs, L2-normalized weights, no bias, and temperature scaling
- S7-D09: Hypernetwork: the role of the text encoder, which generates the weights of a linear classifier based on the text specifying the visual concepts that the classes represent
- S7-C20: Each pre-training step acts as a proxy dataset with 1 example per class and 32,768 total classes
- S7-R27: For zero-shot evaluation, the zero-shot classifier is cached once it has been computed by the text encoder and reused for all subsequent predictions
- S7-C21: Best CLIP model on ImageNet: 76.2% top-1 zero-shot, 95% top-5; ResNet-50 parity without the 1.28 million labeled training examples
- S7-C22: Zero-shot accuracy (%) aYahoo / ImageNet / SUN: Visual N-Grams 72.4 / 11.5 / 23.0; CLIP 98.4 / 76.2 / 58.5
- S7-X04: The comparison to Visual N-Grams should not be interpreted as a direct methods comparison, as many performance relevant differences were not controlled for
- S7-C164: Differences from Visual N-Grams not controlled for: CLIP trains on a dataset that is 10x larger, uses a vision model that requires nearly 100x more compute per prediction, and likely used over 1000x their training compute
- S7-C165: A CLIP ResNet-50 trained from scratch on the same YFCC100M dataset as Visual N-Grams matched their reported ImageNet performance within a V100 GPU day
- S7-C166: CLIP compared with Visual N-Grams: 95% reduction in the number of errors on aYahoo; more than double the accuracy on SUN
- S7-C177: Evaluation scope: over 30 datasets (expanded from the 3 datasets reported in Visual N-Grams), compared to over 50 existing computer vision systems
- S7-X05: Datasets that do not include a mapping of label ids to English names in their released versions (such as Flowers102 and GTSRB) prevent zero-shot transfer entirely
- S7-D10: Polysemy: when the class name is the only information given to the text encoder, it is unable to differentiate which word sense is meant due to the lack of context
- S7-I09: Default prompt template: "A photo of a {label}."
- S7-C23: The default prompt template improves accuracy on ImageNet by 1.3% over the label text alone
- S7-C24: Model GFLOPs: RN50 = 6.1, RN101 = 9.9, RN50x4 = 21.5, RN50x16 = 75.3, RN50x64 = 265.9
- S7-C25: Prompt engineering and ensembling boost zero-shot classification performance by almost 5 points on average across 36 datasets, similar to the gain from using 4 times more compute
- S7-R28: Prompt text customized to each task can significantly improve zero-shot performance
- S7-I10: Oxford-IIIT Pets prompt template: "A photo of a {label}, a type of pet."
- S7-R29: For fine-grained datasets the prompt specifies the category: a type of food on Food101, a type of aircraft on FGVC Aircraft
- S7-R30: For OCR datasets, putting quotes around the text or number to be recognized improves performance
- S7-I11: Satellite image prompt template: variants of "a satellite photo of a {label}."
- S7-I12: Ensemble context prompt examples: 'A photo of a big {label}" and "A photo of a small {label}"
- S7-R31: The ensemble is constructed over the embedding space instead of probability space, so that a single set of averaged text embeddings can be cached
- S7-R32: Ensembling across many generated zero-shot classifiers is used for the majority of datasets
- S7-C26: ImageNet ensemble size = 80 different context prompts, giving an additional 3.5% over the single default prompt; prompt engineering and ensembling together improve ImageNet accuracy by almost 5%
- S7-C27: Zero-shot CLIP minus linear probe on ResNet50, score (%): StanfordCars +28.9, Country211 +23.2, Food101 +22.5, Kinetics700 +14.5, SST2 +12.4, SUN397 +7.8, UCF101 +7.7, HatefulMemes +6.7, CIFAR10 +3.9, CIFAR100 +3.0, STL10 +3.0, FER2013 +2.8, Caltech101 +2.0, ImageNet +1.9, OxfordPets +1.1, PascalVOC2007 +0.5, Birdsnap -3.2, MNIST -10.0, FGVCAircraft -11.3, RESISC45 -11.9, Flowers102 -12.5, DTD -16.6, CLEVRCounts -18.2, GTSRB -18.4, PatchCamelyon -19.5, KITTI Distance -34.0, EuroSAT -37.1
- S7-C28: Zero-shot CLIP outperforms the ResNet-50 linear classifier on 16 of the 27 datasets
- S7-C29: STL10 zero-shot accuracy = 99.3% overall
- S7-X06: Zero-shot CLIP is quite weak on satellite image classification (EuroSAT, RESISC45), lymph node tumor detection (PatchCamelyon), counting objects in synthetic scenes (CLEVRCounts), German traffic sign recognition (GTSRB), and recognizing distance to the nearest car (KITTI Distance)
- S7-C30: Zero-shot CLIP matches the average performance of a 4-shot linear classifier on the same feature space and roughly matches the best 16-shot classifier across publicly available models (BiT-M ResNet-152x2 trained on ImageNet-21K)
- S7-C31: Few-shot analysis uses the 20 datasets with at least 16 examples per class
- S7-X40: "Normal" supervised learning must infer concepts indirectly from training examples, while the zero-shot classifier is generated via natural language, which allows visual concepts to be directly specified
- S7-X07: An L2 penalty towards the zero-shot weights as a prior for the few-shot classifier often led hyperparameter optimization to select so large a regularizer value that the few-shot classifier was "just" the zero-shot classifier
- S7-C167: Noisy Student EfficientNet-L2 outperforms BiT-M ResNet-152x2 in a fully supervised setting by almost 5% on average across 27 datasets
- S7-R33: Effective data efficiency is estimated by log-linear interpolation of the performance of 1, 2, 4, 8, 16-shot (when possible) and a fully supervised linear classifier trained on each dataset
- S7-C32: Labeled examples per class required to match zero-shot: FER2013 184, CIFAR10 81, Food101 64, OxfordPets 48, Country211 32, ImageNet 16.0, PCam 14.7, SST2 14.4, Kinetics700 13.6, STL10 12.7, CIFAR100 12.0, HatefulMemes 9.8, StanfordCars 6.0, MNIST 4.8, SUN397 3.9, Caltech101 3.5, KITTI Distance 2.9, UCF101 2.9, Birdsnap 2.7, DTD 2.6, FGVCAircraft 2.0, GTSRB 1.6, CLEVRCounts 1.5, RESISC45 1.5, EuroSAT 0.9, Flowers102 0.9; Mean 20.8; Median 5.4
- S7-C178: Data efficiency of zero-shot transfer: half of the datasets require less than 5 examples per class; the mean of 20.8 is due to the 20% of datasets where supervised classifiers require many labeled examples per class in order to match performance
- S7-X41: If the evaluation datasets are large enough that the parameters of linear classifiers trained on them are well estimated, the performance of the fully supervised classifiers roughly sets an upper bound for what zero-shot transfer can achieve
- S7-F18: y = x (dashed line): an "optimal" zero-shot classifier that matches the performance of its fully supervised equivalent; x = linear probe CLIP performance, y = zero-shot CLIP performance
- S7-C33: Correlation between zero-shot and fully supervised (linear probe) performance r = 0.82 (p-value < 10^-6)
- S7-C34: Every 1% improvement in fully supervised performance corresponds to 1.28% zero-shot improvement; 95th-percentile confidence interval 0.93-1.79
- S7-C35: For most datasets zero-shot classifiers underperform fully supervised classifiers by 10% to 25%; only 5 datasets (STL10, CIFAR10, Food101, OxfordPets, Caltech101) are within ≤3 points
- S7-C179: On all 5 datasets where zero-shot CLIP approaches fully supervised performance (STL10, CIFAR10, Food101, OxfordPets, Caltech101), both zero-shot accuracy and fully supervised accuracy are over 90%
- S7-C180: The GPT family of models has demonstrated consistent improvements in zero-shot performance across a 1000x increase in training compute
- S7-C36: Average zero-shot error of the 5 ResNet CLIP models follows a log-log linear trend across 39 evaluations on 36 datasets over a 44x increase in model compute (6.1 to 265.9 GFLOPs)

## Prompt texts
- S7-I19: Prompt texts of the form "a photo of a <label>." are used on SUN397, Youtube-BB, ImageNet-A, CIFAR-10, Caltech-101, ImageNet-R, CIFAR-100, ImageNetV2 Matched Frequency, Stanford Cars, SUN, ImageNet, aYahoo, ObjectNet ImageNet Overlap, ImageNet Blurry, PASCAL VOC 2007, ImageNet Vid, ImageNet Sketch; example: "a photo of a television studio."
- S7-I20: Prompt texts with a category suffix: Food101 "a photo of guacamole, a type of food."; Oxford-IIIT Pets "a photo of a maine coon, a type of pet."; FGVC Aircraft "a photo of a boeing 717, a type of aircraft."; Flowers-102 "a photo of a great masterwort, a type of flower."; Birdsnap "a photo of a black chinned hummingbird, a type of bird."
- S7-I21: Satellite prompt texts: EuroSAT "a centered satellite photo of annual crop land."; RESISC45 "satellite imagery of roundabout."
- S7-I22: PatchCamelyon prompt texts: "this is a photo of lymph node tumor tissue"; "this is a photo of healthy lymph node tissue"
- S7-I23: Count, face and texture prompt texts: CLEVR Count "a photo of 4 objects."; FER2013 "a photo of a angry looking face."; DTD "a photo of a perforated texture."
- S7-I24: Action and place prompt texts: UCF101 "a photo of a person volleyball spiking."; Kinetics-700 "a photo of country line dancing."; Country211 "a photo i took in belize."
- S7-I25: OCR prompt texts: MNIST 'a photo of the number: "7".'; SVHN 'a street sign of the number: "1157".'; Hateful Memes "a meme." and "a hatespeech meme."; Stanford Sentiment Treebank "a positive review of a movie." and "a negative review of a movie."
- S7-I26: GTSRB prompt text: 'a zoomed in photo of a "red and white triangle with exclamation mark warning" traffic sign.'
- S7-I31: When more than one template is used, only the first template is shown in Figure 21 (applies to the prompt texts in S7-I19 to S7-I26)
- S7-C193: Predictions from 36 different zero-shot CLIP classifiers are visualized, with the predicted probability of the top 5 classes; all examples are random with the exception of reselecting Hateful Memes to avoid offensive content
- S7-C194: Correct rank / number of classes, and probability of the correct label, of the example shown per dataset: Food101 1/101 90.15%; SUN397 1/397 90.22%; Youtube-BB 1/23 88.98%; EuroSAT 4/10 12.90%; PatchCamelyon 2/2 22.81%; ImageNet-A 5/200 4.18%; CIFAR-10 1/10 40.86%; CLEVR Count 2/8 17.11%; FER2013 5/7 8.16%; UCF101 1/101 99.30%; Caltech-101 1/102 99.81%; ImageNet-R 1/200 76.02%; Oxford-IIIT Pets 1/37 99.99%; CIFAR-100 1/100 38.02%; ImageNetV2 Matched Frequency 1/1000 88.27%; FGVC Aircraft 2/100 9.91%; Country211 5/211 3.92%; RESISC45 1/45 96.39%; Stanford Cars 1/196 63.30%; SUN 1/723 98.63%; Kinetics-700 1/700 98.98%; Flowers-102 1/102 74.25%; ImageNet 1/1000 91.61%; Birdsnap 4/500 12.00%; aYahoo 1/12 97.69%; ObjectNet ImageNet Overlap 1/113 98.34%; ImageNet Blurry 1/1000 79.54%; DTD 2/47 20.50%; PASCAL VOC 2007 1/20 99.69%; MNIST 1/10 85.32%; SVHN 83/2000 0.27%; ImageNet Vid 1/30 99.77%; ImageNet Sketch 1/1000 79.56%; Hateful Memes 1/2 99.20%; Stanford Sentiment Treebank 1/2 78.21%; GTSRB 1/43 45.75%

## Retrieval prompt, OCR and retrieval tables
- S7-R57: For Flickr30k and MSCOCO retrieval, the prompt "a photo of" is prepended to the description of each image
- S7-C135: The retrieval prompt boosts CLIP's zero-shot R@1 performance between 1 and 2 points
- S7-I37: OCR evaluation uses 5 datasets: MNIST, SVHN and IIIT5K directly check low-level character and word recognition; Hateful Memes and SST-2 check the use of OCR to perform a semantic task
- S7-C197: The continuous bag of words baseline on SST-2 (80% accuracy) uses GloVe word vectors pre-trained on 840 billion tokens
- S7-C198: Linear CLIP on Hateful Memes is only 0.7 points behind the current single model SOTA
- S7-X50: The other results on SST-2 and Hateful Memes use the ground truth text, which CLIP does not have access to
- S7-C136: Zero-shot CLIP text retrieval R@1 / R@5 / R@10: Flickr30k 88.0 / 98.7 / 99.4; MSCOCO 58.4 / 81.5 / 88.1 (5k test set)
- S7-C137: Zero-shot CLIP image retrieval R@1 / R@5 / R@10: Flickr30k 68.7 / 90.6 / 95.2; MSCOCO 37.8 / 62.4 / 72.2 (5k test set)
- S7-C138: Fine-tuned text retrieval R@1 / R@5 / R@10, Flickr30k then MSCOCO: Unicoder-VL 86.2 / 96.3 / 99.0, 62.3 / 87.1 / 92.8; Uniter 87.3 / 98.0 / 99.2, 65.7 / 88.6 / 93.8; VILLA 87.9 / 97.5 / 98.8, -; Oscar -, 73.5 / 92.2 / 96.0; ERNIE-ViL 88.7 / 98.0 / 99.2, -
- S7-C139: Fine-tuned image retrieval R@1 / R@5 / R@10, Flickr30k then MSCOCO: Unicoder-VL 71.5 / 90.9 / 94.9, 46.7 / 76.0 / 85.3; Uniter 75.6 / 94.1 / 96.8, 52.9 / 79.9 / 88.0; VILLA 76.3 / 94.2 / 96.8, -; Oscar -, 57.5 / 82.8 / 89.8; ERNIE-ViL 76.7 / 93.6 / 96.4, -
- S7-C140: Other zero-shot text retrieval R@1 / R@5 / R@10, Flickr30k then MSCOCO: Visual N-Grams 15.4 / 35.7 / 45.1, 8.7 / 23.1 / 33.3; ImageBERT -, 44.0 / 71.2 / 80.4; Unicoder-VL 64.3 / 86.8 / 92.3, -; Uniter 83.6 / 95.7 / 97.7, -
- S7-C141: Other zero-shot image retrieval R@1 / R@5 / R@10, Flickr30k then MSCOCO: Visual N-Grams 8.8 / 21.2 / 29.9, 5.0 / 14.5 / 21.9; ImageBERT -, 32.3 / 59.0 / 70.2; Unicoder-VL 48.4 / 76.0 / 85.2, -; Uniter 68.7 / 89.2 / 93.9, -
- S7-X51: For all models other than CLIP, the best results from the paper are reported regardless of model size / variant (applies to S7-C138 to S7-C141)
- S7-C142: OCR performance MNIST / SVHN / IIIT5K 1k / Hateful Memes / SST-2 (accuracy on test set; Hateful Memes ROC AUC on dev set): Finetune SOTA 99.8 / 96.4 / 98.9 / 78.0 / 97.5; JOINT - / - / 89.6 / - / -; CBoW - / - / - / - / 80.0; Linear Raw Pixels 92.5 / - / - / - / -; Linear ES Best 98.9 / - / - / 58.6 / 59.0; Linear CLIP 99.2 / - / - / 77.3 / 80.5; ZS CLIP 88.4 / 51.0 / 90.0 / 63.3 / 67.9
- S7-D25: ES Best: the best performance across the 56 non-CLIP models in the evaluation suite
- S7-C143: Action recognition UCF101 Top-1 / K700 AVG / RareAct mWAP / RareAct mWSAP: Finetune R(2+1)D-BERT 98.7 / - / - / -; Finetune NS ENet-L2 - / 84.8 / - / -; Finetune HT100M S3D 91.3 / - / - / -; Finetune Baseline I3D - / 70.2 / - / -; Linear MMV FAC 91.8 / - / - / -; Linear NS ENet-L2 89.4 / 68.2 / - / -; Linear CLIP 92.0 / 73.0 / - / -; ZS HT100M S3D - / - / 30.5 / 34.8; ZS CLIP 80.3 / 69.6 / 40.7 / 44.8
- S7-X38: Linear CLIP and linear NS ENet-L2 are trained and evaluated on a single frame subsampled version of each dataset and are not directly comparable to prior work (applies to the linear results in S7-C143)
- S7-X39: Each video is sub-sampled to only a single center frame for linear evaluation, so the reported linear performance likely underestimates performance by a moderate amount
- S7-F17: Kinetics-700 metric (ActivityNet competition metric) = average of top-1 and top-5 performance

## Video, geolocation
- S7-R58: Zero-shot video performance is reported when averaging predictions across all frames
- S7-C172: Zero-shot CLIP on Kinetics-700 is within 1% of the fully supervised I3D baseline, which is trained on 545000 labeled videos
- S7-C173: CLIP improves over the prior state of the art on RareAct by 10 points; prior state of the art = a S3D model trained on automatically extracted captions from 100 million instructional videos
- S7-C144: Top-1 (%) IN / IN-V2 / IN-A / IN-R / ObjectNet / IN-Sketch / IN-Vid PM0 / IN-Vid PM10 / YTBB PM0 / YTBB PM10: NS EfficientNet-L2 88.3 / 80.2 / 84.9 / 74.7 / 68.5 / 47.6 / 88.0 / 82.1 / 67.7 / 63.5; FixResNeXt101-32x48d V2 86.4 / 78.0 / 68.4 / 80.0 / 57.8 / 59.1 / 85.8 / 72.2 / 68.9 / 57.7; Linear Probe CLIP 85.4 / 75.9 / 75.3 / 84.2 / 66.2 / 57.4 / 89.1 / 77.2 / 68.7 / 63.1; Zero-Shot CLIP 76.2 / 70.1 / 77.2 / 88.9 / 72.3 / 60.2 / 95.3 / 89.2 / 95.2 / 88.5
- S7-R59: IM2GPS geolocalization guesses the GPS coordinates of the nearest image in a set of 1 million reference images using CLIP's embedding space (nearest-neighbor regression, not a zero-shot result)
- S7-C145: IM2GPS, percent of images localized within 1km / 25km / 200km / 750km / 2500km: ISNs 16.9 / 43.0 / 51.9 / 66.7 / 80.2; CPlaNet 16.5 / 37.1 / 46.4 / 62.0 / 78.5; CLIP 13.9 / 32.9 / 43.0 / 62.0 / 79.3; Deep-Ret+ 14.4 / 33.3 / 47.7 / 61.6 / 73.4; PlaNet 8.4 / 24.5 / 37.6 / 53.6 / 71.3
- S7-C174: Zero-shot CLIP improves the state of the art on 5 of the 7 natural distribution shift datasets: ImageNet-R, ObjectNet, ImageNet-Sketch, ImageNet-Vid, and Youtube-BB
