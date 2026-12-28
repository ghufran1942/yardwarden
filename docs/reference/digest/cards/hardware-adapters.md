# hardware-adapters

Adapters, supported devices, model export and conversion, per-device latency measurement. Locators: `sources/<ID>.md`.

## Requirements
- S1-R51: Q1 Hardware independence: The same core code runs on every supported device.
- S1-C01: Q2 CPU fallback: One camera at 5 frames per second on a 4-core CPU, with no accelerator.
- S1-C03: Q4 Same results: On the same test video, each device is within 2 mAP points of the reference device.
- S1-X01: Hardware stays behind adapters: the core has no code for a specific chip; a new device needs a new adapter, not a new platform.
- S1-X06: The motion and detection services of one camera run on the same device, because raw frames are too large for the network.
- S1-X07: Only the adapters know the hardware: the Decode adapter and the Inference adapter are the only hardware code.
- S1-R67: Feature: CPU and NVIDIA adapters.
- S1-R84: Feature: Intel and Apple silicon adapters.
- S1-R89: Feature: Jetson, AMD, Coral, Hailo, and Rockchip adapters.
- S1-R292: Risk: too many devices to support; effect: slow progress; response: test CPU and NVIDIA first, and mark an adapter as experimental until someone tests it on the real device.
- S1-R305: Build the CPU adapter first; it runs everywhere, and it proves that the core has no hidden link to one device.
- S1-R310: Build step 4: add the second model family; this tests the model interface.
- S1-R311: Build step 5: add the NVIDIA adapter, share cameras between two devices, and add the load balancer and frame groups; this tests the hardware interface and scaling.
- S1-R318: Build step 12: add the Jetson, AMD, Coral, Hailo, and Rockchip adapters.

## Adapter rules and planned adapters
- S1-D06: Hardware independent: the same features and the same results on each device; it does not mean the same speed.
- S1-X21: The core never imports a vendor library, such as CUDA, OpenVINO, or Core ML.
- S1-X22: The core asks an adapter for its abilities, and never asks for the device name.
- S1-R182: ONNX is the master model format; an adapter converts it to the device format when necessary.
- S1-I32: Detections use one format: label, score, and a box in values from 0 to 1.
- S1-R183: If an adapter fails, the platform uses the CPU adapter and tells the user.
- S1-I33: At startup, each adapter reports its device, free memory, supported model families, number formats, measured speed, and if it can train.
- S1-R184: The hub uses the adapter report to hide models that cannot run and to recommend one that can.
- S1-I34: Adapter Any x86 or ARM CPU: video decode FFmpeg software; model runtime ONNX Runtime; training No; package Docker.
- S1-I35: Adapter NVIDIA GPU: video decode NVDEC; model runtime ONNX Runtime with CUDA or TensorRT; training Yes; package Docker.
- S1-I36: Adapter Intel GPU or NPU: video decode VA-API or Quick Sync; model runtime OpenVINO; training No; package Docker.
- S1-I37: Adapter Apple silicon: video decode VideoToolbox; model runtime Core ML; training Yes, slower; package Native program.
- S1-I38: Adapter Jetson: video decode NVDEC; model runtime TensorRT; training Small jobs, on high-memory Jetsons only; package Docker for Jetson.
- S1-I39: Adapter AMD GPU: video decode VA-API; model runtime ONNX Runtime with ROCm; training Later; package Docker.
- S1-I40: Adapter Coral, Hailo, Rockchip: video decode Host device; model runtime Vendor runtime; training No; package Docker.
- S1-X23: Containers cannot use the Mac GPU; the detection service, the enrichment service, and the worker must also run as native programs.
- S1-I72: Link "Docker": https://www.docker.com/blog/docker-model-runner-vllm-metal-macos/ ; supports: "Containers cannot use the Mac GPU (Docker)."
- S1-X24: Some small accelerators run only small, converted models; RF-DETR may not run on them, so a YOLO-type model must stay available.
- S1-R185: A converted model can lose accuracy; requirement Q4 checks each one before use.
- S1-X25: RF-DETR sets the batch size automatically only on CUDA; the Mac worker must choose a fixed size.
- S1-I73: Link "RF-DETR documentation": https://rfdetr.roboflow.com/latest/learn/train/training-parameters/ ; supports: "RF-DETR sets the batch size automatically only on CUDA (RF-DETR documentation)."
- S1-R217: The device keeps each frame in memory from decode to detection; on a GPU, the frame stays in GPU memory where the adapter permits it.

## Helper: YOLO26 export and head outputs
- S13-I09: One-to-one head output shape (N, 300, 6); N = batch size.
- S13-I10: One-to-many head output shape (N, n_c + 4, 8400); N = batch size; n_c = number of classes.
- S13-R02: The one-to-one head is the default and produces a fixed-size set of predictions without requiring NMS.
- S13-R04: The one-to-many head uses NMS at inference and typically yields slightly higher accuracy at the cost of additional post-processing overhead.
- S13-R05: Head choice: the one-to-one head prioritizes simplicity and speed (NMS-free, fixed output); the one-to-many head targets maximum accuracy when NMS overhead is acceptable.
- S13-R06: Removing DFL simplifies export and improves compatibility with constrained runtimes and accelerators that favor standard operators and minimal decoding overhead.
- S13-I12: Each variant supports training, validation, inference, and native PyTorch checkpoints.
- S13-I13: 19 export targets beyond PyTorch: TorchScript, ONNX, OpenVINO, TensorRT, CoreML, TensorFlow SavedModel, TensorFlow GraphDef, TensorFlow Lite, TensorFlow Edge TPU, TensorFlow.js, PaddlePaddle, MNN, NCNN, IMX, RKNN, ExecuTorch, Axelera AI, DEEPX, Qualcomm QNN.
- S13-R15: After training, the same model can be executed through the default one-to-one NMS-free path or the optional one-to-many path with NMS.
- S13-X05: Some runtimes that do not support the top-K operations required by end-to-end decoding automatically fall back to the non-end-to-end branch during export.
- S13-R25: Prefer the one-to-many head when the platform can execute NMS efficiently and the highest AP is the priority; prefer the default one-to-one path when deployment simplicity, tighter integration or NMS-free inference is more valuable.
- S13-C46: Table 7 speed values: CPU ONNX on Intel Xeon CPU @ 2.00 GHz and T4 TensorRT10.
- S13-X09: CPU ONNX and T4 TensorRT latency values in Tables S9 and S10 exclude NMS time.
- S13-X02: YOLO26 removes the DFL module from the detection head.

## Helper: RF-DETR export and latency measurement
- S12-C06: Latency hardware and software: NVIDIA T4 GPU, Tensor-RT 10.4, CUDA 12.4.
- S12-R29: YOLO-based models often omit NMS when computing latency, which leads to unfair comparisons with end-to-end detectors.
- S12-C07: Latency benchmark: buffer (pause) for 200ms between consecutive forward passes, to mitigate GPU power throttling and overheating.
- S12-X05: The 200ms-buffer benchmark is not designed to measure sustained throughput; it ensures reproducible latency measurements.
- S12-C08: NMS-tuned confidence threshold used for YOLOv8 and YOLOv11: 0.01.
- S12-R30: Report latency and accuracy using the same model artifact.
- S12-X06: Do not pair FP16 latency with FP32 accuracy: naive FP16 quantization can drop performance to near 0 AP.
- S12-R31: Export D-FINE with ONNX opset 17 to fix the FP16 accuracy loss (0.5 AP when quantized naively).
- S12-R39: Recompiling the same ONNX artifact with TensorRT can produce different latency results.
- S12-R40: Report latencies with only one digit after the decimal place.
- S12-R44: Measure detection accuracy and latency using the same artifact.
- S12-R45: Employ CUDA graphs in TensorRT, which pre-queue all kernels rather than requiring the CPU to launch them serially; RT-DETR, LW-DETR and RF-DETR benefit, D-FINE does not.
- S12-X08: SAM2 and SigLIPv2 backbones perform poorly when evaluated in FP16.

## Helper: pose model runtimes and speed tests
- S9-I04: RTMPose is deployed and tested with inference frameworks PyTorch, ONNX Runtime, TensorRT, ncnn on hardware Intel i7-11700, GTX 1660Ti, Snapdragon 865.
- S9-I05: With the help of MMDeploy [12], RTMPose can also be deployed to backends like RKNN, OpenVINO, PPLNN.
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
