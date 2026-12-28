# detector-yolo26-training

YOLO26 training recipe and hyper-parameter tables. Locators: `sources/<ID>.md`.

## Recipe
- S13-C18: Unless otherwise stated, YOLO26 detection models are trained in end-to-end mode with a direct regression head (`reg_max`=1).
- S13-R21: COCO detection benchmarks use a two-stage recipe: pretrain on Objects365-v1, then fine-tune on COCO.
- S13-C19: Objects365-v1 pretraining lasts 150 epochs for all model sizes; COCO fine-tuning lasts 245/70/80/60/40 epochs for n/s/m/l/x.
- S13-C20: Global batch size is 128 across model scales in both stages.
- S13-R22: Augmentation is model-size-aware: larger models use stronger scale, mixup and copy-paste augmentation overall, and YOLO26n uses the mildest recipe.
- S13-R23: Mosaic is used during most of training in both stages and is disabled near the end through the `close_mosaic` schedule.
- S13-C21: Progressive Loss weights (one-to-many, one-to-one) are initialized as (0.8, 0.2) and linearly updated over training to (0.1, 0.9), once per training epoch.
- S13-R33: The Progressive Loss weight values (0.8, 0.2) and (0.1, 0.9) are kept fixed across experiments unless otherwise noted, and are treated as implementation choices rather than independently tuned hyperparameters.
- S13-C22: STAL defaults: three-level detection pyramid with strides [8, 16, 32]; s_min = 8; s_ref = 16; during candidate filtering only, a ground-truth width or height below 8 pixels is clamped to 16 pixels.
- S13-R34: In YOLO26, DFL is removed and direct regression with an L1 loss is used instead.
- S13-R24: A light backbone/neck refinement inserts one additional attention layer in the detection neck.

## Config fields and pipeline
- S13-I16: Config field `dfl` controls the bounding-box regression loss gain; in YOLO26 it scales the L1 regression loss gain and is retained for backward compatibility.
- S13-X07: A nonzero `dfl` value in the YOLO26 tables does not indicate that DFL is active.
- S13-I17: Tables S2-S4 and S5-S7 are transcribed from the `train_args` stored in the released Objects365-v1 pretraining and COCO checkpoints; most floating-point values are rounded to two decimals, except `lr0` and `weight_decay`; ~0 means a positive value that rounds to zero.
- S13-C67: Pretraining and COCO fine-tuning both run at 640 x 640 resolution with batch size 128.
- S13-R27: COCO checkpoints use end-to-end training, are initialized from the Objects365-v1 pretraining checkpoints, and use size-specific hyperparameters obtained by evolutionary search.
- S13-C68: All YOLOE-26 models are trained with a total batch size of 256 across multiple GPUs.
- S13-R28: YOLOE-26 training is a four-stage pipeline: TP first, then its best checkpoint initializes three parallel branches: visual prompt (VP), prompt-free (PF) and segmentation (SEG).

## Objects365 pretraining
- S13-C69: `optimizer` (Objects365-v1 pretraining): YOLO26n MuSGD, YOLO26s MuSGD, YOLO26m MuSGD, YOLO26l MuSGD, YOLO26x MuSGD
- S13-C70: `end2end` (Objects365-v1 pretraining): YOLO26n -, YOLO26s -, YOLO26m -, YOLO26l -, YOLO26x -
- S13-C71: `imgsz` (Objects365-v1 pretraining): YOLO26n 640, YOLO26s 640, YOLO26m 640, YOLO26l 640, YOLO26x 640
- S13-C72: `batch` (Objects365-v1 pretraining): YOLO26n 128, YOLO26s 128, YOLO26m 128, YOLO26l 128, YOLO26x 128
- S13-C73: `epochs` (Objects365-v1 pretraining): YOLO26n 150, YOLO26s 150, YOLO26m 150, YOLO26l 150, YOLO26x 150
- S13-C74: `lr0` (Objects365-v1 pretraining): YOLO26n 0.01, YOLO26s 0.01, YOLO26m 0.01, YOLO26l 0.01, YOLO26x 0.01
- S13-C75: `lrf` (Objects365-v1 pretraining): YOLO26n 0.01, YOLO26s 0.01, YOLO26m 0.01, YOLO26l 0.01, YOLO26x 0.01
- S13-C76: `momentum` (Objects365-v1 pretraining): YOLO26n 0.94, YOLO26s 0.94, YOLO26m 0.94, YOLO26l 0.94, YOLO26x 0.94
- S13-C77: `weight_decay` (Objects365-v1 pretraining): YOLO26n 0.0005, YOLO26s 0.0005, YOLO26m 0.0005, YOLO26l 0.0005, YOLO26x 0.0005
- S13-C78: `warmup_epochs` (Objects365-v1 pretraining): YOLO26n 1, YOLO26s 1, YOLO26m 1, YOLO26l 1, YOLO26x 2
- S13-C79: `close_mosaic` (Objects365-v1 pretraining): YOLO26n 8, YOLO26s 8, YOLO26m 8, YOLO26l 8, YOLO26x 8
- S13-C80: `box` (Objects365-v1 pretraining): YOLO26n 7.50, YOLO26s 7.50, YOLO26m 7.50, YOLO26l 7.50, YOLO26x 7.50
- S13-C81: `cls` (Objects365-v1 pretraining): YOLO26n 0.50, YOLO26s 0.50, YOLO26m 0.50, YOLO26l 0.50, YOLO26x 0.50
- S13-C82: `dfl` (Objects365-v1 pretraining): YOLO26n 6.00, YOLO26s 6.00, YOLO26m 6.00, YOLO26l 6.00, YOLO26x 6.00
- S13-C83: `mosaic` (Objects365-v1 pretraining augmentation): YOLO26n 1.00, YOLO26s 1.00, YOLO26m 1.00, YOLO26l 1.00, YOLO26x 1.00
- S13-C84: `mixup` (Objects365-v1 pretraining augmentation): YOLO26n 0.00, YOLO26s 0.05, YOLO26m 0.15, YOLO26l 0.15, YOLO26x 0.20
- S13-C85: `copy_paste` (Objects365-v1 pretraining augmentation): YOLO26n 0.10, YOLO26s 0.15, YOLO26m 0.40, YOLO26l 0.50, YOLO26x 0.60
- S13-C86: `scale` (Objects365-v1 pretraining augmentation): YOLO26n 0.50, YOLO26s 0.90, YOLO26m 0.90, YOLO26l 0.90, YOLO26x 0.90
- S13-C87: `fliplr` (Objects365-v1 pretraining augmentation): YOLO26n 0.50, YOLO26s 0.50, YOLO26m 0.50, YOLO26l 0.50, YOLO26x 0.50
- S13-C88: `degrees` (Objects365-v1 pretraining augmentation): YOLO26n 0.00, YOLO26s 0.00, YOLO26m 0.00, YOLO26l 0.00, YOLO26x 0.00
- S13-C89: `shear` (Objects365-v1 pretraining augmentation): YOLO26n 0.00, YOLO26s 0.00, YOLO26m 0.00, YOLO26l 0.00, YOLO26x 0.00
- S13-C90: `translate` (Objects365-v1 pretraining augmentation): YOLO26n 0.10, YOLO26s 0.10, YOLO26m 0.10, YOLO26l 0.10, YOLO26x 0.10
- S13-C91: `hsv_h` (Objects365-v1 pretraining augmentation): YOLO26n 0.02, YOLO26s 0.02, YOLO26m 0.02, YOLO26l 0.02, YOLO26x 0.02
- S13-C92: `hsv_s` (Objects365-v1 pretraining augmentation): YOLO26n 0.70, YOLO26s 0.70, YOLO26m 0.70, YOLO26l 0.70, YOLO26x 0.70
- S13-C93: `hsv_v` (Objects365-v1 pretraining augmentation): YOLO26n 0.40, YOLO26s 0.40, YOLO26m 0.40, YOLO26l 0.40, YOLO26x 0.40
- S13-C94: `bgr` (Objects365-v1 pretraining augmentation): YOLO26n 0.00, YOLO26s 0.00, YOLO26m 0.00, YOLO26l 0.00, YOLO26x 0.00

## Internal parameters and COCO fine-tuning
- S13-C100: `muon_w` (Objects365-v1 pretraining internal parameter): YOLO26n 0.45, YOLO26s 0.50, YOLO26m 0.45, YOLO26l 0.45, YOLO26x 0.50
- S13-C101: `sgd_w` (Objects365-v1 pretraining internal parameter): YOLO26n 0.55, YOLO26s 0.50, YOLO26m 0.55, YOLO26l 0.55, YOLO26x 0.60
- S13-C102: `cls_w` (Objects365-v1 pretraining internal parameter): YOLO26n 1.00, YOLO26s 1.00, YOLO26m 1.00, YOLO26l 1.00, YOLO26x 1.00
- S13-C103: `o2m` (Objects365-v1 pretraining internal parameter): YOLO26n 0.10, YOLO26s 0.10, YOLO26m 0.10, YOLO26l 1.00, YOLO26x 1.00
- S13-C104: `optimizer` (COCO fine-tuning): YOLO26n MuSGD, YOLO26s MuSGD, YOLO26m MuSGD, YOLO26l MuSGD, YOLO26x MuSGD
- S13-C105: `end2end` (COCO fine-tuning): YOLO26n True, YOLO26s True, YOLO26m True, YOLO26l True, YOLO26x True
- S13-C106: `imgsz` (COCO fine-tuning): YOLO26n 640, YOLO26s 640, YOLO26m 640, YOLO26l 640, YOLO26x 640
- S13-C107: `batch` (COCO fine-tuning): YOLO26n 128, YOLO26s 128, YOLO26m 128, YOLO26l 128, YOLO26x 128
- S13-C108: `epochs` (COCO fine-tuning): YOLO26n 245, YOLO26s 70, YOLO26m 80, YOLO26l 60, YOLO26x 40
- S13-C109: `lr0` (COCO fine-tuning): YOLO26n 0.0054, YOLO26s 0.00038, YOLO26m 0.00038, YOLO26l 0.00038, YOLO26x 0.00038
- S13-C110: `lrf` (COCO fine-tuning): YOLO26n 0.05, YOLO26s 0.88, YOLO26m 0.88, YOLO26l 0.88, YOLO26x 0.88
- S13-C111: `momentum` (COCO fine-tuning): YOLO26n 0.95, YOLO26s 0.95, YOLO26m 0.95, YOLO26l 0.95, YOLO26x 0.95
- S13-C112: `weight_decay` (COCO fine-tuning): YOLO26n 0.00064, YOLO26s 0.00027, YOLO26m 0.00027, YOLO26l 0.00027, YOLO26x 0.00027
- S13-C113: `warmup_epochs` (COCO fine-tuning): YOLO26n 0.98, YOLO26s 0.99, YOLO26m 0.99, YOLO26l 0.99, YOLO26x 0.99
- S13-C114: `close_mosaic` (COCO fine-tuning): YOLO26n 10, YOLO26s 10, YOLO26m 10, YOLO26l 10, YOLO26x 10
- S13-C115: `box` (COCO fine-tuning): YOLO26n 5.63, YOLO26s 9.83, YOLO26m 9.83, YOLO26l 9.83, YOLO26x 9.83
- S13-C116: `cls` (COCO fine-tuning): YOLO26n 0.56, YOLO26s 0.65, YOLO26m 0.65, YOLO26l 0.65, YOLO26x 0.65
- S13-C117: `dfl` (COCO fine-tuning): YOLO26n 9.04, YOLO26s 0.96, YOLO26m 0.96, YOLO26l 0.96, YOLO26x 0.96
- S13-C118: `mosaic` (COCO fine-tuning augmentation): YOLO26n 0.91, YOLO26s 0.99, YOLO26m 0.99, YOLO26l 0.99, YOLO26x 0.99
- S13-C119: `mixup` (COCO fine-tuning augmentation): YOLO26n 0.01, YOLO26s 0.05, YOLO26m 0.43, YOLO26l 0.43, YOLO26x 0.43
- S13-C120: `copy_paste` (COCO fine-tuning augmentation): YOLO26n 0.08, YOLO26s 0.40, YOLO26m 0.30, YOLO26l 0.40, YOLO26x 0.40
- S13-C121: `scale` (COCO fine-tuning augmentation): YOLO26n 0.56, YOLO26s 0.90, YOLO26m 0.95, YOLO26l 0.95, YOLO26x 0.95
- S13-C122: `fliplr` (COCO fine-tuning augmentation): YOLO26n 0.61, YOLO26s 0.30, YOLO26m 0.30, YOLO26l 0.30, YOLO26x 0.30
- S13-C123: `degrees` (COCO fine-tuning augmentation): YOLO26n 1.11, YOLO26s ~0, YOLO26m ~0, YOLO26l ~0, YOLO26x ~0
- S13-C124: `shear` (COCO fine-tuning augmentation): YOLO26n 1.46, YOLO26s ~0, YOLO26m ~0, YOLO26l ~0, YOLO26x ~0
- S13-C125: `translate` (COCO fine-tuning augmentation): YOLO26n 0.07, YOLO26s 0.27, YOLO26m 0.27, YOLO26l 0.27, YOLO26x 0.27
- S13-C126: `hsv_h` (COCO fine-tuning augmentation): YOLO26n 0.01, YOLO26s 0.01, YOLO26m 0.01, YOLO26l 0.01, YOLO26x 0.01
- S13-C127: `hsv_s` (COCO fine-tuning augmentation): YOLO26n 0.64, YOLO26s 0.35, YOLO26m 0.35, YOLO26l 0.35, YOLO26x 0.35
- S13-C128: `hsv_v` (COCO fine-tuning augmentation): YOLO26n 0.57, YOLO26s 0.19, YOLO26m 0.19, YOLO26l 0.19, YOLO26x 0.19
- S13-C129: `bgr` (COCO fine-tuning augmentation): YOLO26n 0.11, YOLO26s 0.00, YOLO26m 0.00, YOLO26l 0.00, YOLO26x 0.00
- S13-C130: `muon_w` (COCO fine-tuning internal parameter): YOLO26n 0.53, YOLO26s 0.44, YOLO26m 0.44, YOLO26l 0.44, YOLO26x 0.44
- S13-C131: `sgd_w` (COCO fine-tuning internal parameter): YOLO26n 0.67, YOLO26s 0.48, YOLO26m 0.48, YOLO26l 0.48, YOLO26x 0.48
- S13-C132: `cls_w` (COCO fine-tuning internal parameter): YOLO26n 2.74, YOLO26s 3.48, YOLO26m 3.48, YOLO26l 3.48, YOLO26x 3.48
- S13-C133: `o2m` (COCO fine-tuning internal parameter): YOLO26n 1.00, YOLO26s 0.71, YOLO26m 0.71, YOLO26l 0.71, YOLO26x 0.71
- S13-C134: `topk` (COCO fine-tuning internal parameter): YOLO26n 8, YOLO26s 5, YOLO26m 5, YOLO26l 5, YOLO26x 5
