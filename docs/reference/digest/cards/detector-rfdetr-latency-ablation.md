# detector-rfdetr-latency-ablation

RF-DETR latency method, NAS and backbone ablations, decoder and query trade-offs, FLOPs method. Locators: `sources/<ID>.md`.

## Metrics and latency method
- S12-R26: Group models of similar latency into the same size bucket rather than by parameter count.
- S12-R27: Use pycocotools to report mAP, AP50, AP75, APSmall, APMedium and APLarge.
- S12-R28: Measure efficiency by GFLOPs, number of parameters and inference latency.
- S12-C06: Latency hardware and software: NVIDIA T4 GPU, Tensor-RT 10.4, CUDA 12.4.
- S12-R29: YOLO-based models often omit NMS when computing latency, which leads to unfair comparisons with end-to-end detectors.
- S12-C07: Latency benchmark: buffer (pause) for 200ms between consecutive forward passes, to mitigate GPU power throttling and overheating.
- S12-X05: The 200ms-buffer benchmark is not designed to measure sustained throughput; it ensures reproducible latency measurements.
- S12-C08: NMS-tuned confidence threshold used for YOLOv8 and YOLOv11: 0.01.
- S12-R30: Report latency and accuracy using the same model artifact.
- S12-X06: Do not pair FP16 latency with FP32 accuracy: naive FP16 quantization can drop performance to near 0 AP.
- S12-R31: Export D-FINE with ONNX opset 17 to fix the FP16 accuracy loss (0.5 AP when quantized naively).
- S12-R32: YOLOv8 and YOLOv11 reported mAP is not reproduced in TensorRT, likely because they evaluate with multi-class NMS but use only single-class NMS in inference.
- S12-C09: YOLOv8 (M): reported AP50:95 50.2, latency 5.86 ms; buffering FP-32 AP50:95 49.3, latency 14.8 ms; buffering FP-16 AP50:95 47.3, latency 5.4 ms.
- S12-C10: YOLOv11 (M): reported AP50:95 51.5, latency 4.7 ms; buffering FP-32 AP50:95 49.7, latency 18.7 ms; buffering FP-16 AP50:95 48.3, latency 5.2 ms.
- S12-C11: RT-DETR (R18): reported AP50:95 49.0, latency 4.61 ms; buffering FP-32 AP50:95 49.0, latency 12.2 ms; buffering FP-16 AP50:95 49.0, latency 4.4 ms.
- S12-C12: LW-DETR (M): reported AP50:95 52.5, latency 5.6 ms; buffering FP-32 AP50:95 52.6, latency 26.8 ms; buffering FP-16 AP50:95 52.6, latency 4.4 ms.
- S12-C13: D-FINE (M): reported AP50:95 55.1, latency 5.62 ms; buffering FP-32 AP50:95 55.1, latency 13.9 ms; buffering FP-16 AP50:95 55.0 (0.5* before the export fix), latency 5.4 ms.
- S12-C14: RF-DETR (M): reported AP50:95 -, latency -; buffering FP-32 AP50:95 54.8, latency 20.5 ms; buffering FP-16 AP50:95 54.7, latency 4.4 ms.
- S12-R33: YOLO-based segmentation models measure the latency of generating prototype predictions instead of directly usable per-object masks, which biases the measurement.
- S12-I11: Stand-alone latency benchmarking tool: https://github.com/roboflow/single_artifact_benchmarking
- S12-C85: Latency measurements have a variance of up to 0.1ms because of non-deterministic TensorRT compilation.
- S12-R39: Recompiling the same ONNX artifact with TensorRT can produce different latency results.
- S12-R40: Report latencies with only one digit after the decimal place.
- S12-R44: Measure detection accuracy and latency using the same artifact.
- S12-R45: Employ CUDA graphs in TensorRT, which pre-queue all kernels rather than requiring the CPU to launch them serially; RT-DETR, LW-DETR and RF-DETR benefit, D-FINE does not.

## NAS and backbone ablation
- S12-D11: Gentler Hyperparameters: the ablation setting that, compared to LW-DETR, uses a lower learning rate, layer normalization in place of batch normalization, and a different batch size ("larger batch size" on p.8, "smaller batch size" in the p.9 Table 5 caption).
- S12-R35: Replacing batch normalization with layer normalization hurts performance but is necessary to train on consumer hardware.
- S12-R36: The lower learning rate helps preserve the pre-trained knowledge of DINOv2; additional epochs of Objects-365 pre-training compensate for the slower optimization.
- S12-C204: Backbone ablation, claim as printed in the text: "DINOv2 achieves the best performance, outperforming CAEv2 by 2%".
- S12-R37: SAM2 Hiera-S is considerably slower than SigLIPv2 despite fewer parameters; Hiera does not explore latency with kernels such as Flash Attention, which are highly optimized in TensorRT.
- S12-X07: Patch size 14 is not in the NAS search space.
- S12-C70: NAS ablation, cumulative steps: LW-DETR (M): # Params. 28.2M; GFLOPS 83.7; Latency 4.4 ms; AP 52.6; AP50 72.0; AP75 56.6; APS 32.5; APM 57.6; APL 70.5.
- S12-C71: NAS ablation, cumulative steps: + Gentler Hyperparameters: # Params. 28.2M; GFLOPS 83.7; Latency 4.4 ms; AP 51.6; AP50 71.1; AP75 55.5; APS 31.7; APM 56.4; APL 69.4.
- S12-C72: NAS ablation, cumulative steps: + DINOv2 Backbone: # Params. 32.3M; GFLOPS 78.2; Latency 4.7 ms; AP 53.6; AP50 72.7; AP75 58.0; APS 34.3; APM 58.3; APL 72.4.
- S12-C73: NAS ablation, cumulative steps: + Additional O365 Pre-Training: # Params. 32.3M; GFLOPS 78.2; Latency 4.7 ms; AP 54.3; AP50 73.4; AP75 58.8; APS 35.8; APM 59.2; APL 72.3.
- S12-C74: NAS ablation, cumulative steps: + Weight Sharing NAS: # Params. 32.3M; GFLOPS 78.2; Latency 4.7 ms; AP 54.6; AP50 73.4; AP75 59.3; APS 36.3; APM 59.3; APL 72.1.
- S12-C75: NAS ablation, cumulative steps: + Patch Size 14 -> 16, Res 560 -> 640: # Params. 32.3M; GFLOPS 78.5; Latency 4.7 ms; AP 54.4; AP50 73.2; AP75 59.1; APS 35.9; APM 59.2; APL 72.1.
- S12-C76: NAS ablation, cumulative steps: + Image Resolution 640 -> 576: # Params. 32.2M; GFLOPS 64.2; Latency 4.0 ms; AP 53.6; AP50 72.4; AP75 58.2; APS 34.8; APM 58.6; APL 72.0.
- S12-C77: NAS ablation, cumulative steps: + # Windows per Block 4 -> 2: # Params. 32.2M; GFLOPS 63.7; Latency 4.3 ms; AP 54.3; AP50 73.3; AP75 58.8; APS 35.6; APM 59.4; APL 73.2.
- S12-C78: NAS ablation, cumulative steps: + # Decoder Layers 3 -> 4: # Params. 33.7M; GFLOPS 64.8; Latency 4.4 ms; AP 54.6; AP50 73.5; AP75 59.1; APS 36.0; APM 59.8; APL 73.7.
- S12-C79: NAS ablation, cumulative steps: + # Query Tokens 300 -> 300: # Params. 33.7M; GFLOPS 64.8; Latency 4.4 ms; AP 54.6; AP50 73.5; AP75 59.1; APS 36.0; APM 59.8; APL 73.7.
- S12-R38: Relying only on the validation set for both model selection and evaluation can lead to overfitting; evaluate also on datasets with public validation and test splits such as RF100-VL.
- S12-C205: Backbone ablation, claim as printed in the caption: "DINOv2 achieves the highest performance, outperforming CAEv2 by 2.4%".
- S12-C80: Backbone ablation: all models are pretrained with 60 epochs of Objects365 and the "Gentler Hyperparameters" setting.
- S12-X08: SAM2 and SigLIPv2 backbones perform poorly when evaluated in FP16.
- S12-C81: Backbone ablation, LW-DETR (M) + Gentler Hyperparameters: w/ CAEv2 ViT/S-16-Truncated Backbone: # Params. 28.3M; GFLOPS 83.7; Latency 4.4 ms; AP 52.3; AP50 71.4; AP75 56.3; APS 32.3; APM 56.4; APL 70.0.
- S12-C82: Backbone ablation, LW-DETR (M) + Gentler Hyperparameters: w/ DINOv2 ViT/S-14 Backbone: # Params. 32.3M; GFLOPS 78.2; Latency 4.7 ms; AP 54.3; AP50 73.4; AP75 58.8; APS 35.8; APM 59.2; APL 72.3.
- S12-C83: Backbone ablation, LW-DETR (M) + Gentler Hyperparameters: w/ SigLIPv2 ViT/B-32 Backbone: # Params. 105.1M; GFLOPS 81.6; Latency 4.8 ms; AP 50.4; AP50 70.4; AP75 53.7; APS 28.0; APM 55.3; APL 73.0 (FP16 TensorRT latency with FP32 ONNX accuracy).
- S12-C84: Backbone ablation, LW-DETR (M) + Gentler Hyperparameters: w/ SAM2 Hiera-S Backbone: # Params. 44.0M; GFLOPS 109.1; Latency 11.2 ms; AP 53.6; AP50 72.4; AP75 57.9; APS 33.3; APM 58.3; APL 71.0 (FP16 TensorRT latency with FP32 ONNX accuracy).

## Decoder layers and queries
- S12-C109: RF-DETR (nano), 0 decoder layers, mAP@50:95 @ latency in ms for 50; 100; 200; 300 queries: 43.4 @ 1.97; 43.6 @ 1.97; 43.6 @ 1.96; 43.6 @ 1.99 (approximate, read from the plot).
- S12-C110: RF-DETR (nano), 1 decoder layers, mAP@50:95 @ latency in ms for 50; 100; 200; 300 queries: below 41 (off the plot); 42.0 @ 2.14; 45.1 @ 2.16; 45.3 @ 2.20 (approximate, read from the plot).
- S12-C111: RF-DETR (nano), 2 decoder layers, mAP@50:95 @ latency in ms for 50; 100; 200; 300 queries: 46.5 @ 2.23; 47.5 @ 2.24; 47.8 @ 2.26; 48.1 @ 2.34 (approximate, read from the plot).
- S12-C112: RF-DETR (nano), 3 decoder layers, mAP@50:95 @ latency in ms for 50; 100; 200; 300 queries: 47.8 @ 2.29; 48.5 @ 2.33; 48.8 @ 2.38; 48.9 @ 2.47 (approximate, read from the plot).
- S12-C113: RF-DETR (nano), 4 decoder layers, mAP@50:95 @ latency in ms for 50; 100; 200; 300 queries: 48.1 @ 2.38; 48.9 @ 2.44; 49.2 @ 2.49; 49.3 @ 2.60 (approximate, read from the plot).
- S12-C114: RF-DETR (nano), 5 decoder layers, mAP@50:95 @ latency in ms for 50; 100; 200; 300 queries: 48.1 @ 2.44; 48.9 @ 2.53; 49.3 @ 2.60; 49.4 @ 2.71 (approximate, read from the plot).
- S12-C115: RF-DETR (nano), 6 decoder layers, mAP@50:95 @ latency in ms for 50; 100; 200; 300 queries: 47.9 @ 2.54; 48.9 @ 2.64; 49.4 @ 2.71; 49.5 @ 2.85 (approximate, read from the plot).

## FLOPs, class names, larger variants
- S12-R48: Benchmark FLOPs with PyTorch FlopCounterMode; it gives more reliable results than CalFLOPs.
- S12-R66: PyTorch FlopCounterMode is used to benchmark FLOPs for RF-DETR, GroundingDINO and YOLO-E.
- S12-I12: FlopCounterMode source: https://github.com/pytorch/pytorch/blob/baee623691a38433d10843d5bb9bc0ef6a0feeef/torch/utils/flop_counter.py#L596
- S12-C200: The FLOPs count of LW-DETR is roughly twice the originally reported result (Table 9); the authors posit that LW-DETR reports MACs instead of FLOPs.
- S12-R49: FLOPs counts for YOLOv11, YOLOv8, D-FINE and RT-DETR are the officially reported ones.
- S12-C116: FLOPs, D-FINE size S: Reported 25.2 M; CalFLOPs 25.2 M; FlopCounterMode 25.5 M.
- S12-C117: FLOPs, LW-DETR size S: Reported 16.6 M; CalFLOPs 22.9 M; FlopCounterMode 31.8 M.
- S12-C118: FLOPs, YOLO11 size S: Reported 21.5 M; CalFLOPs 23.9 M; FlopCounterMode 21.6 M.
- S12-R50: Fine-tuning GroundingDINO on RF100-VL with class names or with class indices gives nearly identical performance.
- S12-C119: RF100-VL, class-name ablation: GroundingDINO w/ Standard Class Names, size T: # Params. 173.0M; GFLOPS 1008.3; Latency 309.9 ms (PyTorch latency; TensorRT execution not supported); AP 62.3; AP50 88.8; AP75 67.8; APS 39.2; APM 57.7; APL 69.5.
- S12-C120: RF100-VL, class-name ablation: GroundingDINO w/ Class Index Names, size T: # Params. 173.0M; GFLOPS 1008.3; Latency 309.9 ms (PyTorch latency; TensorRT execution not supported); AP 62.5; AP50 88.2; AP75 68.3; APS 40.0; APM 58.4; APL 70.3.
- S12-R51: Higher-latency RF-DETR variants can be sampled from the same NAS search without re-training.
- S12-C121: RF-DETR Max variant: maximum performance with latency less than 100ms.
- S12-R67: Selection rule for Table 11: for each RF-DETR backbone, select the highest accuracy Pareto-optimal NAS-mined model with latency up to that of the corresponding D-FINE variant.
- S12-R68: D-FINE (nano) is excluded from Table 11 because it was not pretrained on Objects-365 and is therefore not expected to follow similar scaling trends.
- S12-R69: None of the RF-DETR models for COCO are finetuned.
- S12-C122: mAP@50:95 gap of RF-DETR (DINOv2-S) vs D-FINE at similar latency, COCO: S +2.3; M +0.9; L -0.4; XL -1.1.
- S12-C123: mAP@50:95 gap of RF-DETR (DINOv2-B) vs D-FINE at similar latency, COCO: S -3.1; M -1.3; L -1.2; XL -0.7.

## Observations on optimal models
- S12-R52: For datasets that need more than 100 epochs to converge, reducing the number of NAS configurations during training, or training for more than 100 epochs with weight-sharing NAS, can improve performance (authors posit).
- S12-R53: Removing the NAS regularization during fine-tuning leads to overfitting when models are pre-trained with strong regularization.
- S12-R54: A fixed architecture optimized for COCO transfers to RF100-VL without dataset-specific NAS; dataset-specific NAS gives significant additional gains.
- S12-C168: Optimal patch size: 16 for RF-DETR with DINOv2-S; 20 for RF-DETR with DINOv2-B; 12 for RF-DETR-Seg with DINOv2-S (Max variants excluded).
- S12-R55: Patch size, number of windows and resolution change encoder compute; number of decoder layers and number of queries change decoder compute; for RF-DETR-Seg, resolution also changes the segmentation head.
- S12-C169: Using 2 windows is typically optimal in the encoder.
- S12-R56: On COCO the detection family keeps queries constant and scales decoder layers only; the segmentation family scales both.
- S12-R70: The segmentation head may need a certain minimum number of layers (tied to the number of decoder layers) to produce viable masks, so smaller segmentation models reduce the number of queries instead to get lower latency.
- S12-R71: The object detector evaluated on COCO prefers a "wide and shallow" decoder; the segmentation model prefers a "thin and deep" decoder (fewer queries reduce the width of the decoder).
- S12-F04: number of spatial locations = resolution / patch size; examples: 576/16 = 36 (RF-DETR medium), 432/12 = 36 (RF-DETR-Seg medium)
- S12-R57: RF-DETR detection performance depends on the number of spatial locations rather than on resolution or patch size individually; this does not hold for RF-DETR-Seg (p.21).
- S12-C176: Alternative family at fixed resolution 640: patch size 27 (nano), 21 (small), 18 (medium), with results nearly identical to the Pareto-optimal family; patch sizes 27 and 18 were unseen during training.
- S12-F05: segmentation head resolution = 1/4 * input image resolution; segmentation head features are always upsampled to this scale
- S12-C195: RF-DETR-Seg (nano): resolution 312, patch size 12, segmentation head resolution 78, 26 spatial locations.
- S12-C196: RF-DETR-Seg (small): resolution 384, patch size 12, segmentation head resolution 96, 32 spatial locations.
- S12-C197: RF-DETR-Seg (medium): resolution 432, patch size 12, segmentation head resolution 108, 36 spatial locations.
- S12-C198: Patch size 16 at resolution 576 keeps spatial locations fixed (36) and increases segmentation head resolution to 144.
- S12-R58: On RF100-VL, optimal lower-latency models tend to use fewer queries than COCO models of equivalent latency, which always use 300; each query is able to find a single object.
- S12-R59: Duplicate the class token for each window to make windowed attention compatible with class tokens.
- S12-R60: During global attention, window-level class tokens attend to one another, while all other tokens attend to all class tokens.
- S12-R72: Duplicating class tokens for additional windows reduces runtime efficiency.
- S12-R73: The CAEv2 backbone of LW-DETR omits the class token, while the DINOv2 backbone of RF-DETR relies on it as a key part of pre-training.
- S12-C199: RF-DETR (nano), (small) and (medium) all use 2 windows; LW-DETR performs best with 4 windows; RF-DETR does not benefit from scaling to 4.
