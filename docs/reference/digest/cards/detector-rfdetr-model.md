# detector-rfdetr-model

RF-DETR architecture, NAS knobs, training, model configurations. Locators: `sources/<ID>.md`.

## Project rules
- S1-X24: Some small accelerators run only small, converted models; RF-DETR may not run on them, so a YOLO-type model must stay available.
- S1-X25: RF-DETR sets the batch size automatically only on CUDA; the Mac worker must choose a fixed size.
- S1-I53: Model family RF-DETR, Nano to Large: license Apache 2.0; availability Version 1.0.

## Idea and terms
- S12-D01: RF-DETR: a light-weight specialist detection transformer that discovers accuracy-latency Pareto curves for any target dataset with weight-sharing neural architecture search (NAS).
- S12-I10: RF-DETR model training and inference code: https://github.com/roboflow/rf-detr
- S12-D02: Specialist detector: a closed-vocabulary object detector, for example D-FINE or RT-DETR.
- S12-X11: RF-DETR is a "scheduler-free approach": the authors highlight the limitations of hand-designed learning-rate and augmentation schedulers and advocate for an approach without them.
- S12-D03: Neural architecture search (NAS): discovery of accuracy-latency tradeoffs by exploring architectural variants within a pre-defined search space.
- S12-D04: Sub-net: a model configuration within the NAS search space.
- S12-D05: RF-DETR-Seg: RF-DETR extended with a lightweight instance segmentation head.
- S12-R01: Evaluate all model configurations with grid search on a validation set.
- S12-R02: Do not evaluate the search space until the base model has been fully trained on the target dataset.
- S12-R03: The number of decoder layers and query tokens can be modified at inference to specialize the base model without fine-tuning.
- S12-C201: The latency of LW-DETR as evaluated by D-FINE is 25% faster than originally reported (p.2: "than originally reported", LW-DETR cited as Chen et al., 2024a; p.7: "than reported by Chen et al. (2024b)").
- S12-C01: Real-time latency range claimed on COCO: latencies <= 40 ms.
- S12-R74: Earlier hardware-aware NAS methods (Cai et al., 2018b; Tan et al., 2019; Wu et al., 2019; not RF-DETR) incorporate hardware feedback directly into the search process, but "must repeat the search and training process for each new hardware platform".
- S12-C02: For RF100-VL, target latencies are selected for the N, S, M, L, XL, 2XL configurations and RF-DETR models are searched with latencies within 10% of the target.
- S12-R62: For RF100-VL, the reported result per size configuration is the average performance of the searched RF-DETR models "after fine-tuning to convergence".
- S12-R04: All points along the RF-DETR continuous Pareto curves for COCO are derived from a single training run.
- S12-D06: Non-maximum suppression (NMS): a hand-crafted component on which most YOLO models rely, which introduces additional latency and which DETR removes together with anchor boxes.

## Architecture
- S12-I01: Backbone input: image patches and positional embeddings, joined at a circled-plus node, enter the ViT backbone.
- S12-I02: ViT backbone: Block 1 to Block 4 in series; Block 1 is drawn as "Windowed Encoder Layer x 2" followed by one "Non-Windowed Encoder Layer"; the output of each of the 4 blocks goes to the Projector.
- S12-I03: Projector output goes to Query Selection, to the decoder layers (Deformable Cross Attend) and, through Bilinear Upsample, to the segmentation head.
- S12-I04: Decoder: Decoder Group 1 to Decoder Group 13, each with Layer 1 to Layer 6; Layer 1 is drawn as Self Attention, then Deformable Cross Attend, then Feed Forward.
- S12-I05: Decoder input: Query Selection output and Query Embeddings, joined at a circled-plus node.
- S12-I06: Detection Head: a Class Head and a Box Head; it receives the output of each decoder layer and of Query Selection.
- S12-I07: Segmentation Head: Depthwise Conv 1 to Depthwise Conv 6 in series on the upsampled projector output; the output of each is multiplied with the FFN-transformed output of the matching decoder layer to give masks.
- S12-R05: Interleave windowed and non-windowed attention blocks to balance accuracy and latency.
- S12-R06: The deformable cross-attention layer and the segmentation head both bilinearly interpolate the output of the projector.
- S12-R07: Apply detection and segmentation losses at all decoder layers to facilitate decoder drop out at inference.
- S12-R08: Use a DINOv2 backbone initialized with DINOv2 pre-trained weights in place of the CAEv2 backbone of LW-DETR.
- S12-C03: CAEv2 encoder: 10 layers, patch size 16.
- S12-C04: DINOv2 encoder: 12 layers.
- S12-R09: Use layer norm instead of batch norm in the multi-scale projector, to facilitate training on consumer-grade GPUs via gradient accumulation.
- S12-R10: The segmentation head bilinearly interpolates the output of the encoder and learns a lightweight projector to generate a pixel embedding map.
- S12-R11: Upsample the same low-resolution feature map for the detection and segmentation heads.
- S12-X01: Do not incorporate multi-scale backbone features in the segmentation head, to minimize latency.
- S12-F01: segmentation masks = dot product of all projected query token embeddings with the pixel embedding map; projected query token embeddings = output of each decoder layer transformed by a FFN; pixel embedding map = projected, bilinearly interpolated encoder output
- S12-D07: Segmentation prototypes: an interpretation of the pixel embeddings of the segmentation head (Bolya et al., 2019).

## NAS knobs
- S12-I08: NAS search space, five knobs: (a) patch size, (b) number of decoder layers, (c) number of queries, (d) image resolution, (e) number of windows per attention block.
- S12-R12: Direction of each knob: smaller patches, more decoder layers, more queries, higher resolution and fewer windows are more accurate; the opposite direction is faster.
- S12-I09: Patch embedding interpolation example shown: 8 x 8 to 32 x 32.
- S12-R13: Pre-train RF-DETR-Seg on Objects-365 pseudo-labeled with SAM2 instance masks.
- S12-R14: At every training iteration, uniformly sample a random model configuration and perform a gradient update.
- S12-D08: Architecture augmentation: the regularizing effect of weight-sharing NAS during training.
- S12-R15: Use a FlexiVIT-style transformation to interpolate between patch sizes during training.
- S12-R16: Apply a regression loss to the output of all decoder layers during training.
- S12-R17: Any or all decoder blocks can be dropped during inference; removing the entire decoder turns RF-DETR into a single-stage detector.
- S12-R18: Truncating the decoder also shrinks the segmentation branch.
- S12-F02: query token rank = maximum sigmoid of the corresponding class logit per token at the output of the encoder; query tokens are dropped in this order at test time
- S12-R19: Drop query tokens at test time to vary the maximum number of detections and reduce inference latency.
- S12-R63: The Pareto-optimal number of query tokens implicitly encodes dataset statistics about the average number of objects per image in the target dataset.
- S12-F03: N = largest image resolution / smallest patch size; N = number of pre-allocated positional embeddings
- S12-R20: Interpolate the pre-allocated positional embeddings for smaller resolutions or larger patch sizes.
- S12-D09: Window attention: self-attention restricted to a fixed number of neighboring tokens.
- S12-R21: Windows per block can be added or removed to balance accuracy, global information mixing and computational efficiency.
- S12-R22: At inference time, pick a specific model configuration to select an operating point on the accuracy-latency Pareto curve.
- S12-R23: Different model configurations may have similar parameter counts but significantly different latencies.
- S12-C05: Hypothesis of the authors ("We posit that"): RF-DETR on RF100-VL benefits from additional fine-tuning because the "architecture augmentation" regularization requires more than 100 epochs to converge on small datasets.
- S12-R24: Fine-tuning NAS-mined models gives little benefit on COCO and modest improvements on RF100-VL.

## Schedulers and training
- S12-X02: Cosine schedules assume a known (fixed) optimization horizon, which is impractical for diverse target datasets.
- S12-X03: VerticalFlip may negatively bias predictions in safety-critical domains; a person detector in a self-driving vehicle should not be trained with VerticalFlip, to avoid false positive detections from reflections in puddles.
- S12-X04: Limit augmentations to horizontal flips and random crops.
- S12-R64: The per-image random resize of LW-DETR pads each image to match the largest image in the batch, which introduces window artifacts and wastes computation on padded regions.
- S12-R25: Resize images at the batch level, not per image, to minimize the number of padded pixels per batch and to make all positional encoding resolutions equally likely at train time.
- S12-R41: Pseudo-label Objects365 with SAM2 so that the segmentation and detection heads are pre-trained on the same data.
- S12-C86: Learning rate: 1e-4 (LW-DETR uses 4e-4).
- S12-C87: Batch size: 128 (LW-DETR uses the same).
- S12-R42: Use an EMA scheduler (as in DINOv3); this is necessary for proper function of EMA.
- S12-X09: Omit learning-rate warm-up (unlike DINOv3).
- S12-C88: Gradient clipping: clip all gradients greater than 0.1.
- S12-C89: Per-layer multiplicative decay: 0.8, to preserve information (especially the earlier layers) in the DINOv2 backbone.
- S12-C90: Window attention blocks are placed between layers {0, 1, 3, 4, 6, 7, 9, 10} in RF-DETR; LW-DETR uses {0, 1, 3, 6, 7, 9}.
- S12-R43: Contiguous windowed blocks do not require an additional reshape operation.
- S12-C91: Multi-scale training resolutions: 0.5 to 1.5 scale (LW-DETR: 0.7 to 1.4 scale), symmetric around the default scale.

## Model configurations
- S12-C92: RF-DETR COCO detection config, model size N: Resolution 384; Patch Size 16; Windows 2; Decoder Layers 2; Queries 300; Backbone DINOv2-S.
- S12-C93: RF-DETR COCO detection config, model size S: Resolution 512; Patch Size 16; Windows 2; Decoder Layers 3; Queries 300; Backbone DINOv2-S.
- S12-C94: RF-DETR COCO detection config, model size M: Resolution 576; Patch Size 16; Windows 2; Decoder Layers 4; Queries 300; Backbone DINOv2-S.
- S12-C95: RF-DETR COCO detection config, model size L: Resolution 704; Patch Size 16; Windows 2; Decoder Layers 4; Queries 300; Backbone DINOv2-S.
- S12-C96: RF-DETR COCO detection config, model size XL: Resolution 700; Patch Size 20; Windows 1; Decoder Layers 5; Queries 300; Backbone DINOv2-B.
- S12-C97: RF-DETR COCO detection config, model size 2XL: Resolution 880; Patch Size 20; Windows 2; Decoder Layers 5; Queries 300; Backbone DINOv2-B.
- S12-C98: RF-DETR COCO detection config, model size Max: Resolution 828; Patch Size 12; Windows 1; Decoder Layers 6; Queries 300; Backbone DINOv2-B.
- S12-C99: RF-DETR-Seg COCO segmentation config, model size N: Resolution 312; Patch Size 12; Windows 1; Decoder Layers 4; Queries 100; Backbone DINOv2-S.
- S12-C100: RF-DETR-Seg COCO segmentation config, model size S: Resolution 384; Patch Size 12; Windows 2; Decoder Layers 4; Queries 100; Backbone DINOv2-S.
- S12-C101: RF-DETR-Seg COCO segmentation config, model size M: Resolution 432; Patch Size 12; Windows 2; Decoder Layers 5; Queries 200; Backbone DINOv2-S.
- S12-C102: RF-DETR-Seg COCO segmentation config, model size L: Resolution 504; Patch Size 12; Windows 2; Decoder Layers 5; Queries 300; Backbone DINOv2-S.
- S12-C103: RF-DETR-Seg COCO segmentation config, model size XL: Resolution 624; Patch Size 12; Windows 2; Decoder Layers 6; Queries 300; Backbone DINOv2-S.
- S12-C104: RF-DETR-Seg COCO segmentation config, model size 2XL: Resolution 768; Patch Size 12; Windows 2; Decoder Layers 6; Queries 300; Backbone DINOv2-S.
- S12-C105: RF-DETR-Seg COCO segmentation config, model size Max: Resolution 890; Patch Size 10; Windows 1; Decoder Layers 6; Queries 300; Backbone DINOv2-S.
- S12-C106: RF-DETR (nano) is trained with 300 object queries.
- S12-R46: Drop queries at test time without re-training by discarding the lowest-confidence queries, ordered by the confidence of the corresponding token at the output of the encoder.
- S12-R47: With all decoder layers removed, detection relies solely on the initial query proposals of the two-stage DETR pipeline, with no cross-attention to encoder states and no self-attention between queries; no NMS is used.
- S12-C107: Eliminating the final decoder layer reduces latency by 10% with a 2 mAP drop in performance (RF-DETR nano, Figure 4).
- S12-C108: Dropping the 100 lowest confidence queries does not significantly reduce performance and modestly improves latency for all decoder layers (RF-DETR nano).

## Class tokens and larger backbones
- S12-R59: Duplicate the class token for each window to make windowed attention compatible with class tokens.
- S12-R60: During global attention, window-level class tokens attend to one another, while all other tokens attend to all class tokens.
- S12-R72: Duplicating class tokens for additional windows reduces runtime efficiency.
- S12-R73: The CAEv2 backbone of LW-DETR omits the class token, while the DINOv2 backbone of RF-DETR relies on it as a key part of pre-training.
- S12-C199: RF-DETR (nano), (small) and (medium) all use 2 windows; LW-DETR performs best with 4 windows; RF-DETR does not benefit from scaling to 4.
- S12-R61: To generate the DINOv2-B model, double the width of all layers in the model (ViT-S to ViT-B scaling strategy).
- S12-X10: Do not use higher resolution feature maps from the backbone for larger variants (unlike LW-DETR).
