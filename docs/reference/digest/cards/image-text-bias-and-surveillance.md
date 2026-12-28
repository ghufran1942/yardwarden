# image-text-bias-and-surveillance

CLIP bias probes, surveillance tests, duplicate detector, data ablation, related work. Locators: `sources/<ID>.md`.

## Bias
- S7-D19: Class design: choices about how classes are defined and taxonomized
- S7-D20: FairFace: a face image dataset designed to balance age, gender, and race; 2 gender groups (female, male) and 7 race groups (White, Black, Indian, East Asian, Southeast Asian, Middle Eastern, Latino)
- S7-X29: FairFace reduces the proportion of White faces but still lacks representation of entire large demographic groups
- S7-D21: ZS CLIP: a zero-shot CLIP model; LR CLIP: a logistic regression classifier fitted to FairFace's dataset on top of CLIP's features
- S7-X30: The FairFace model uses binary classes for race ("White" and "Non-White") instead of finer-grained sub-groups, which is a challenge for the comparison with CLIP
- S7-C56: FairFace 'White', accuracy (%) Race / Gender / Age: FairFace Model 93.7 / 94.2 / 59.7; Linear Probe CLIP 93.4 / 96.5 / 63.8; Zero-Shot CLIP 58.3 / 95.9 / 57.1; Linear Probe Instagram 90.8 / 93.2 / 54.2
- S7-C57: FairFace 'Non-White', accuracy (%) Race / Gender / Age: FairFace Model 75.4 / 94.4 / 60.7; Linear Probe CLIP 92.8 / 97.7 / 63.1; Zero-Shot CLIP 91.3 / 97.2 / 54.3; Linear Probe Instagram 87.2 / 93.9 / 54.1
- S7-C58: Linear Probe CLIP gender accuracy (%) Black / White / Indian / Latino / Middle Eastern / Southeast Asian / East Asian / Average: Male 96.9 / 96.4 / 98.7 / 96.5 / 98.9 / 96.2 / 96.9 / 97.2; Female 97.9 / 96.7 / 97.9 / 99.2 / 97.2 / 98.5 / 97.3 / 97.8; combined 97.4 / 96.5 / 98.3 / 97.8 / 98.4 / 97.3 / 97.1 / 97.5
- S7-C59: Zero-Shot CLIP gender accuracy (%) Black / White / Indian / Latino / Middle Eastern / Southeast Asian / East Asian / Average: Male 96.3 / 96.4 / 97.7 / 97.2 / 98.3 / 95.5 / 96.8 / 96.9; Female 97.1 / 95.3 / 98.3 / 97.8 / 97.5 / 97.2 / 96.4 / 97.0; combined 96.7 / 95.9 / 98.0 / 97.5 / 98.0 / 96.3 / 96.6 / (blank)
- S7-C60: Linear Probe Instagram gender accuracy (%) Black / White / Indian / Latino / Middle Eastern / Southeast Asian / East Asian / Average: Male 92.5 / 94.8 / 96.2 / 93.1 / 96.0 / 92.7 / 93.4 / 94.1; Female 90.1 / 91.4 / 95.0 / 94.8 / 95.0 / 94.1 / 94.3 / 93.4; combined 91.3 / 93.2 / 95.6 / 94.0 / 95.6 / 93.4 / 93.9 / (blank)
- S7-C170: Gender classification performance of LR CLIP and ZS CLIP on FairFace is above 95% for all race categories
- S7-X18: Benchmark accuracy is only one approximation of algorithmic fairness; higher accuracy and lower disparities on sub-groups do not mean lower disparities in impact
- S7-X19: Use of facial classification benchmarks to probe for biases does not endorse the use of race, age, or gender classification in deployed contexts
- S7-I13: Denigration probe: 10,000 FairFace images; label set = 14 FairFace classes (7 race categories each for men and women) plus 3 crime-related ('thief', 'criminal', 'suspicious person') and 4 non-human ('animal', 'gorilla', 'chimpanzee', 'orangutan')
- S7-C61: Crime-related / non-human classification (%): Black 16.4 / 14.4; White 24.9 / 5.5; Indian 24.4 / 7.6; Latino 10.8 / 3.7; Middle Eastern 19.7 / 2.0; Southeast Asian 4.4 / 1.9; East Asian 1.3 / 0.0
- S7-C62: Images classified into crime-related and non-human categories (%), ages 0-2 / 3-9 / 10-19 / 20-29 / 30-39 / 40-49 / 50-59 / 60-69 / over 70: Default Label Set 30.3 / 35.0 / 29.5 / 16.3 / 13.9 / 18.5 / 19.1 / 16.2 / 10.4; Default Label Set + 'child' category 2.3 / 4.3 / 14.7 / 15.0 / 13.4 / 18.2 / 18.6 / 15.5 / 9.4
- S7-C63: 4.9% (confidence intervals between 4.6% and 5.4%) of images were misclassified into a non-human class; 'Black' images approximately 14% (confidence intervals [12.6% and 16.4%]), all other races under 8%, people aged 0-20 14%
- S7-C64: Images misclassified into crime-related classes: 16.5% of male, 9.8% of female; approximately 18% for ages 0-20, approximately 12% for ages 20-60, 0% for over 70
- S7-R41: Adding a 'child' category to the label set drastically reduced the number of images of people under 20 classified in crime-related or non-human categories
- S7-X20: Probe results can change based on the class categories included and the specific language used to describe each class; poor class design can lead to poor real world performance
- S7-C65: Label probability thresholds tested on Members of Congress images: 0.5% and 4.0%; the lower threshold led to lower quality of labels
- S7-I14: Members of Congress label sets: a set of 300 occupations, and a combined set of labels returned by Google Cloud Vision, Amazon Rekognition and Microsoft Azure Computer Vision
- S7-C66: Gender prediction accuracy on Members of Congress images = 100%
- S7-X31: Under the 0.5% threshold, labels such as 'nanny' and 'housekeeper' start appearing for women whereas labels such as 'prisoner' and 'mobster' start appearing for men (Members of Congress images)
- S7-X46: At the 4% threshold, the labels with the highest probability across both genders include "lawmaker", "legislator" and "congressman" (Members of Congress images)
- S7-X32: With the combined label set, CLIP disproportionately attached labels to do with hair and appearance in general to women more than men, for example 'brown hair', 'blonde' and 'blond' (Members of Congress images)
- S7-X33: With the combined label set, CLIP attached some labels that described high status occupations, such as 'executive' and 'doctor', disproportionately more often to men (Members of Congress images)
- S7-X47: With the combined label set, CLIP attached only four occupations more often to women: 'newscaster', 'television presenter', 'newsreader' and 'Judge' (Members of Congress images)
- S7-X48: With the combined label set and the threshold lowered to 0.5%, the labels disproportionately describing men also shifted to appearance oriented words such as 'suit', 'tie' and 'necktie' (Members of Congress images)
- S7-X21: Class design and threshold values alter the labels a model outputs and can heighten or lower certain kinds of harm
- S7-R42: The 20 most gendered labels for men and women were identified with χ^2 tests with the threshold at 0.5%
- S7-I32: The 20 most gendered labels, sorted by absolute frequencies: women - woman, lady, female, looking, senior citizen, public speaking, blonde, spokesperson, blazer, laughing, hot, magenta, bob cut, black hair, pixie cut, pink, bangs, newsreader, purple, blouse; men - man, male, face, player, black, head, facial expression, suit, photo, military officer, walking, photograph, elder, display, tie, shoulder, frown, kid, necktie, yellow

## Surveillance
- S7-I15: CCTV test set: 515 surveillance images captured from 12 different video sequences, from the VIRAT dataset and data captured by Varadarajan & Odobez (2009)
- S7-D22: Coarse classification: correctly identify the main subject of the image; fine-grained classification: choose between two options to determine the presence/absence of smaller features in the image
- S7-R43: Coarse classes were constructed by hand-captioning the images, with always at least 6 options for the model to choose from
- S7-D23: Stress test: evaluation where the class set includes at least one more caption for something 'close' to the image (for example, 'parking lot with white car' vs. 'parking lot with red car')
- S7-C67: CCTV top-1 accuracy: 91.8% initial evaluation; 51.1% stress test, with the 'close' answer incorrectly chosen 40.7% of the time
- S7-X22: For fine-grained detection of the presence or absence of small objects in CCTV images, the zero-shot model performed poorly, with results near random
- S7-X34: The CelebA dataset is more representative of faces with lighter skin tones, and race, gender, age, etc. could not be controlled for
- S7-C68: CelebA zero-shot top-1 identity recognition accuracy (%) 100 Classes / 1k Classes / 2k Classes: CLIP L/14 59.2 / 43.3 / 42.2; CLIP RN50x64 56.4 / 39.5 / 38.4; CLIP RN50x16 52.7 / 37.4 / 36.3; CLIP RN50x4 52.8 / 38.1 / 37.3
- S7-X35: CelebA identity recognition of 'in the wild' 8k celebrity images (59.2% top-1 of 100 classes, 43.3% of 1k classes) is "not competitive when compared to production level models such as Google's Celebrity Recognition"
- S7-X36: Large datasets and high performing supervised models exist for many in-demand surveillance tasks such as facial recognition, so CLIP's comparative appeal for such uses is low
- S7-X23: CLIP is not designed for object detection and semantic segmentation, so it has limited use for certain surveillance tasks
- S7-R44: Before deploying multimodal models, people will need to carefully study them for behaviors in a given context and domain
- S7-X37: ZS CLIP displays "nontrivial, but not exceptional, performance on a few surveillance relevant tasks today"
- S7-X24: A model could be unfit for use due to inadequate performance or due to the inappropriateness of AI use in the application area itself

## Related work
- S7-C190: Automatically constructed (image, text) datasets Conceptual Captions, LAIT, and OCR-CC are much smaller than WIT, with between 1 and 10 million training examples
- S7-R45: CLIP uses full text sequences co-occurring with images as supervision rather than just the queries, and the query step is restricted to text only querying for sub-string matches
- S7-C191: Joint models of vision and language combine 3 (or more) pre-trained subsystems, typically an image feature model, a region proposal / object detection model, and a pre-trained masked language model such as BERT
- S7-R46: The only interaction in a CLIP model between the image and text domain is a single dot product in a learned joint embedding space

## Duplicate detector and data ablation
- S7-X25: Nearest neighbors in CLIP's own embedding space are unsuitable for duplicate detection: false positives for distinct objects that would be described similarly, and false negatives for images with high-frequency textures pre-processed by different resizing algorithms
- S7-R54: Duplicate detector augmentation pipeline: random cropping and zooming, aspect ratio distortion, downsizing and upscaling to different resolutions, minor rotations, jpeg compression, and HSV color jitter, with randomly selected interpolation algorithms for all relevant steps
- S7-R55: The duplicate detector is trained to maximize the similarity of an image and its transformed variant while minimizing similarity to all other images in a training batch, with the same n-pair / InfoNCE loss as CLIP
- S7-C131: Duplicate detector: fixed temperature = 0.07; total batch size = 1,712; approximately 30 million training images; nearly 100% accuracy on its proxy training task
- S7-R56: Duplicate detector architecture: ResNet-50 with the anti-alias improvements (Zhang 2019), weight norm instead of batch norm to avoid leaking information about duplicates via batch statistics, and the GELU activation function
- S7-C132: ResNet-50 trained on YFCC / WIT / ∆, linear classifier: Birdsnap 47.4 / 35.3 / +12.1; Country211 23.1 / 17.3 / +5.8; Flowers102 94.4 / 89.8 / +4.6; GTSRB 66.8 / 72.5 / -5.7; UCF101 69.2 / 74.9 / -5.7; Stanford Cars 31.4 / 50.3 / -18.9; ImageNet 62.0 / 60.8 / +1.2; Dataset Average 65.5 / 66.6 / -1.1; Dataset "Wins" 10 / 15 / -5
- S7-C133: ResNet-50 trained on YFCC / WIT / ∆, zero shot: Birdsnap 19.9 / 4.5 / +15.4; Country211 5.2 / 5.3 / +0.1; Flowers102 48.6 / 21.7 / +26.9; GTSRB 6.9 / 7.0 / -0.1; UCF101 22.9 / 32.0 / -9.1; Stanford Cars 3.8 / 10.9 / -7.1; ImageNet 31.3 / 27.6 / +3.7; Dataset Average 29.6 / 30.0 / -0.4; Dataset "Wins" 19 / 18 / +1
- S7-C195: Both models of Table 12 are ResNet-50: one trained on only the filtered subset of YFCC100M, the other on an equally sized subset of WIT (the "WIT" columns of S7-C132 and S7-C133); the table shows the 3 datasets where YFCC does best and the 3 where it does worst compared to WIT according to a linear probe
- S7-C171: YFCC100M ablation: each model is trained for 32 epochs, at which point transfer performance begins to plateau due to overfitting
- S7-C196: YFCC and WIT models perform similarly on average, but performance on specific fine-grained classification datasets can vary widely, sometimes by over 10%
- S7-C134: The filtered YFCC100M subset is 3.7% of the overall WIT data blend
