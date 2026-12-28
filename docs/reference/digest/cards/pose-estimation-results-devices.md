# pose-estimation-results-devices

RTMPose data sets AP-10K, CrowdPose, MPII; phone, CPU and GPU latency tables. Locators: `sources/<ID>.md`.

## Speed test method
- S9-I13: RTMPose is also evaluated on the AP-10K, CrowdPose and MPII datasets, with ImageNet pre-training for comparison with baselines and with COCO + AI Challenger (AIC) pre-training for higher accuracy.
- S9-R21: Export, deployment, inference and testing of models for inference speed are done by MMDeploy [12].
- S9-C126: RTMPose-RTMDet: printed COCO val2017 SinglePerson Keypoints AP(%) labels, in order of increasing GFLOPs = 72.1, 77.1, 82.4, 83.5
- S9-C127: TinyPose-PicoDet: printed COCO val2017 SinglePerson Keypoints AP(%) labels, in order of increasing GFLOPs = 58.6, 69.4
- S9-C128: MoveNet: printed COCO val2017 SinglePerson Keypoints AP(%) labels, in order of increasing GFLOPs = 66.3, 77.4
- S9-C129: FastPose-YOLOv3: printed COCO val2017 SinglePerson Keypoints AP(%) labels, in order of increasing GFLOPs = 78, 78, 78.5
- S9-I14: Chart of COCO val2017 Keypoints AP(%) against GFLOPs for RTMPose, PP-TinyPose and AlphaPose with YOLOv3, Faster-RCNN and Pipeline detectors (RTMDet-n for RTMPose, PicoDet-s for PP-TinyPose); points have no printed values.
- S9-R22: Mobile speed test: Snapdragon 865 chip with ncnn, inference with 4 threads.
- S9-R23: GPU speed test: TensorRT in half-precision floating-point format (FP16) on an NVIDIA GeForce GTX 1660 Ti GPU.
- S9-R24: CPU speed test: ONNXRuntime with 1 thread on an Intel I7-11700 CPU.
- S9-C130: Speed test inference batch size = 1.
- S9-C131: Speed test runs per model: 50 times warmup and 200 times inference, on the same devices.
- S9-C132: TinyPose ONNXRuntime latency: 10.58 ms on MMDeploy vs. 12.84 ms on FastDeploy.

## Other data sets
- S9-X09: Table 8: "*" = pre-trained on AIC+COCO and fine-tuned on the corresponding dataset; flip test is used.
- S9-C133: AP-10K, SimpleBaseline, Backbone ResNet-50, Input Size 256x256: GFLOPs = 7.28; AP = 68.0
- S9-C134: AP-10K, HRNet, Backbone HRNet-w32, Input Size 256x256: GFLOPs = 10.27; AP = 72.2
- S9-C135: AP-10K, RTMPose-m, Backbone CSPNeXt-m, Input Size 256x256: GFLOPs = 2.57; AP = 68.4
- S9-C136: AP-10K, RTMPose-m*, Backbone CSPNeXt-m, Input Size 256x256: GFLOPs = 2.57; AP = 72.2
- S9-C137: CrowdPose, SimpleBaseline, Backbone ResNet-50, Input Size 256x192: GFLOPs = 5.46; AP = 63.7
- S9-C138: CrowdPose, HRNet, Backbone HRNet-w32, Input Size 256x192: GFLOPs = 7.7; AP = 67.5
- S9-C139: CrowdPose, RTMPose-m, Backbone CSPNeXt-m, Input Size 256x192: GFLOPs = 1.93; AP = 66.9
- S9-C140: CrowdPose, RTMPose-m*, Backbone CSPNeXt-m, Input Size 256x192: GFLOPs = 1.93; AP = 70.6
- S9-X10: Table 9 (MPII validation set): "*" = pre-trained on AIC+COCO and fine-tuned on MPII; flip test is used.
- S9-C141: MPII, SimpleBaseline, Backbone ResNet-50, Input Size 256x256: GFLOPs = 7.28; PCKh@0.5 = 88.2
- S9-C142: MPII, HRNet, Backbone HRNet-w32, Input Size 256x256: GFLOPs = 10.27; PCKh@0.5 = 90.0
- S9-C143: MPII, SimCC, Backbone HRNet-w32, Input Size 256x256: GFLOPs = 10.34; PCKh@0.5 = 90.0
- S9-C144: MPII, TokenPose, Backbone L/D24, Input Size 256x256: GFLOPs = 11.0; PCKh@0.5 = 90.2
- S9-C145: MPII, RTMPose-m, Backbone CSPNeXt-m, Input Size 256x256: GFLOPs = 2.57; PCKh@0.5 = 88.9
- S9-C146: MPII, RTMPose-m*, Backbone CSPNeXt-m, Input Size 256x256: GFLOPs = 2.57; PCKh@0.5 = 90.7

## Phone, CPU and GPU latency
- S9-C147: Snapdragon 865, PaddleDetection TinyPose, Input Size 128x96: GFLOPs = 0.08; AP(GT) = 58.4; FP32(ms) = 4.57; FP16(ms) = 3.27
- S9-C148: Snapdragon 865, PaddleDetection TinyPose, Input Size 256x192: GFLOPs = 0.33; AP(GT) = 68.3; FP32(ms) = 14.07; FP16(ms) = 8.33
- S9-C149: Snapdragon 865, MMPose RTMPose-t, Input Size 256x192: GFLOPs = 0.36; AP(GT) = 68.4; FP32(ms) = 15.84; FP16(ms) = 9.02 (ncnn)
- S9-C150: Snapdragon 865, MMPose RTMPose-s, Input Size 256x192: GFLOPs = 0.68; AP(GT) = 72.8; FP32(ms) = 25.01; FP16(ms) = 13.89 (ncnn)
- S9-C151: Snapdragon 865, MMPose RTMPose-m, Input Size 256x192: GFLOPs = 1.93; AP(GT) = 77.3; FP32(ms) = 49.46; FP16(ms) = 26.44 (ncnn)
- S9-C152: Snapdragon 865, MMPose RTMPose-l, Input Size 256x192: GFLOPs = 4.16; AP(GT) = 78.3; FP32(ms) = 85.75; FP16(ms) = 45.37 (ncnn)
- S9-X11: Table 11: RTMPose models are deployed and tested using ONNXRuntime (CPU) and TensorRT (GPU); flip test is not used.
- S9-C153: COCO, TinyPose, Input Size 256x192: GFLOPs = 0.33; AP = 65.6; CPU(ms) = 10.580; GPU(ms) = 3.055
- S9-C154: COCO, LiteHRNet-30, Input Size 256x192: GFLOPs = 0.42; AP = 66.3; CPU(ms) = 22.750; GPU(ms) = 6.561
- S9-C155: COCO, RTMPose-t, Input Size 256x192: GFLOPs = 0.36; AP = 67.1; CPU(ms) = 3.204; GPU(ms) = 1.064
- S9-C156: COCO, RTMPose-s, Input Size 256x192: GFLOPs = 0.68; AP = 71.2; CPU(ms) = 4.481; GPU(ms) = 1.392
- S9-C157: COCO, HRNet-w32+UDP, Input Size 256x192: GFLOPs = 7.7; AP = 75.1; CPU(ms) = 37.734; GPU(ms) = 5.133
- S9-C158: COCO, RTMPose-m, Input Size 256x192: GFLOPs = 1.93; AP = 75.3; CPU(ms) = 11.060; GPU(ms) = 2.288
- S9-C159: COCO, RTMPose-l, Input Size 256x192: GFLOPs = 4.16; AP = 76.3; CPU(ms) = 18.847; GPU(ms) = 3.459
- S9-C160: COCO-WholeBody, HRNet-w32+DARK, Input Size 256x192: GFLOPs = 7.72; AP = 57.8; CPU(ms) = 39.051; GPU(ms) = 5.154
- S9-C161: COCO-WholeBody, RTMPose-m, Input Size 256x192: GFLOPs = 2.22; AP = 59.1; CPU(ms) = 13.496; GPU(ms) = 4.000
- S9-C162: COCO-WholeBody, RTMPose-l, Input Size 256x192: GFLOPs = 4.52; AP = 62.2; CPU(ms) = 23.410; GPU(ms) = 5.673
- S9-C163: COCO-WholeBody, HRNet-w48+DARK, Input Size 384x288: GFLOPs = 35.52; AP = 65.3; CPU(ms) = 150.765; GPU(ms) = 13.974
- S9-C164: COCO-WholeBody, RTMPose-l, Input Size 384x288: GFLOPs = 10.07; AP = 66.1; CPU(ms) = 44.581; GPU(ms) = 7.678
- S9-C165: Pipeline RTMDet-nano (Input Size 320x320, GFLOPs = 0.31) + RTMPose-t (Input Size 256x192, GFLOPs = 0.36): Pipeline AP = 64.4; CPU(ms) = 12.403; GPU(ms) = 2.467; Mobile(ms) = 18.780
- S9-C166: Pipeline RTMDet-nano (Input Size 320x320, GFLOPs = 0.31) + RTMPose-s (Input Size 256x192, GFLOPs = 0.42): Pipeline AP = 68.5; CPU(ms) = 16.658; GPU(ms) = 2.730; Mobile(ms) = 21.683
- S9-C167: Pipeline RTMDet-nano (Input Size 320x320, GFLOPs = 0.31) + RTMPose-m (Input Size 256x192, GFLOPs = 1.93): Pipeline AP = 73.2; CPU(ms) = 26.613; GPU(ms) = 4.312; Mobile(ms) = 32.122
- S9-C168: Pipeline RTMDet-nano (Input Size 320x320, GFLOPs = 0.31) + RTMPose-l (Input Size 256x192, GFLOPs = 4.16): Pipeline AP = 74.2; CPU(ms) = 36.311; GPU(ms) = 4.644; Mobile(ms) = 47.642
- S9-I15: RTMPose can be deployed on various devices (CPU, GPU, and mobile devices) for real-time inference.
