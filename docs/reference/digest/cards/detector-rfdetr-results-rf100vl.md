# detector-rfdetr-results-rf100vl

RF-DETR RF100-VL tables, small and large variants, fixed architecture. Locators: `sources/<ID>.md`.

## Small to medium sizes
- S12-C45: Default tuned NMS threshold 0.01 for YOLOv8 and YOLOv11 may not work well for all RF100-VL datasets, so their latency may be suboptimal.
- S12-C46: RF100-VL has 100 datasets; latency, FLOPs and accuracy are averages over all 100.
- S12-C47: RF100-VL detection: YOLOv8, size N: # Params. 3.2M; GFLOPS 8.7; Latency 2.6 ms; AP 55.0; AP50 81.1; AP75 59.5; APS 4.8; APM 44.1; APL 48.0.
- S12-C48: RF100-VL detection: YOLOv11, size N: # Params. 2.6M; GFLOPS 6.5; Latency 3.0 ms; AP 55.5; AP50 81.3; AP75 60.3; APS 4.7; APM 44.4; APL 49.2.
- S12-C49: RF100-VL detection: YOLOv8, size S: # Params. 11.2M; GFLOPS 28.6; Latency 3.1 ms; AP 56.3; AP50 82.0; AP75 60.9; APS 6.1; APM 45.6; APL 48.6.
- S12-C50: RF100-VL detection: YOLOv11, size S: # Params. 9.4M; GFLOPS 21.5; Latency 3.3 ms; AP 56.4; AP50 82.5; AP75 61.3; APS 6.5; APM 45.5; APL 48.5.
- S12-C51: RF100-VL detection: YOLOv8, size M: # Params. 25.9M; GFLOPS 78.9; Latency 5.4 ms; AP 56.5; AP50 82.3; AP75 60.9; APS 6.4; APM 45.7; APL 48.6.
- S12-C52: RF100-VL detection: YOLOv11, size M: # Params. 20.1M; GFLOPS 68.0; Latency 5.1 ms; AP 57.0; AP50 82.5; AP75 61.9; APS 7.3; APM 46.1; APL 48.6.
- S12-C53: RF100-VL detection: GroundingDINO, size T: # Params. 173.0M; GFLOPS 1008.3; Latency 309.9 ms (PyTorch latency; TensorRT execution not supported); AP 62.3; AP50 88.8; AP75 67.8; APS 39.2; APM 57.7; APL 69.5.
- S12-C54: RF100-VL detection: LLMDet, size T: # Params. 173.0M; GFLOPS 1008.3; Latency 308.4 ms (PyTorch latency; TensorRT execution not supported); AP 62.3; AP50 88.3; AP75 67.8; APS 39.1; APM 57.6; APL 70.3.
- S12-C55: RF100-VL detection: LW-DETR, size N: # Params. 12.1M; GFLOPS 21.4; Latency 1.9 ms; AP 57.1; AP50 84.7; AP75 61.5; APS 31.2; APM 51.8; APL 65.8.
- S12-C56: RF100-VL detection: D-FINE, size N: # Params. 3.8M; GFLOPS 7.3; Latency 2.0 ms; AP 58.2; AP50 84.4; AP75 62.5; APS 32.4; APM 52.9; APL 65.8.
- S12-C57: RF100-VL detection: RF-DETR (Ours), size N: # Params. 31.2M; GFLOPS 34.5; Latency 2.5 ms; AP 57.6; AP50 84.9; AP75 62.1; APS 30.7; APM 52.2; APL 66.8.
- S12-C58: RF100-VL detection: RF-DETR w/ Fine-Tuning (Ours), size N: # Params. 31.2M; GFLOPS 34.5; Latency 2.5 ms; AP 58.7; AP50 85.6; AP75 63.5; APS 32.4; APM 52.7; APL 67.0.
- S12-C59: RF100-VL detection: LW-DETR, size S: # Params. 14.6M; GFLOPS 31.8; Latency 2.6 ms; AP 57.4; AP50 85.0; AP75 62.0; APS 32.1; APM 52.1; APL 65.8.
- S12-C60: RF100-VL detection: D-FINE, size S: # Params. 10.2M; GFLOPS 25.2; Latency 3.5 ms; AP 60.3; AP50 85.3; AP75 65.4; APS 36.6; APM 56.0; APL 68.4.
- S12-C61: RF100-VL detection: RF-DETR (Ours), size S: # Params. 33.5M; GFLOPS 62.4; Latency 3.7 ms; AP 60.7; AP50 87.0; AP75 66.0; APS 35.4; APM 55.4; APL 69.6.
- S12-C62: RF100-VL detection: RF-DETR w/ Fine-Tuning (Ours), size S: # Params. 33.5M; GFLOPS 62.4; Latency 3.7 ms; AP 61.0; AP50 87.2; AP75 66.4; APS 35.3; APM 55.9; APL 69.8.
- S12-C63: RF100-VL detection: RT-DETR, size M: # Params. 36.0M; GFLOPS 100.0; Latency 4.3 ms; AP 59.6; AP50 85.7; AP75 64.6; APS 36.4; APM 54.6; APL 67.3.
- S12-C64: RF100-VL detection: LW-DETR, size M: # Params. 28.2M; GFLOPS 83.9; Latency 4.3 ms; AP 59.8; AP50 86.8; AP75 64.9; APS 34.0; APM 54.4; APL 68.9.
- S12-C65: RF100-VL detection: D-FINE, size M: # Params. 19.2M; GFLOPS 56.6; Latency 5.6 ms; AP 60.6; AP50 85.5; AP75 65.8; APS 36.0; APM 56.6; APL 67.5.
- S12-C66: RF100-VL detection: RF-DETR (Ours), size M: # Params. 33.5M; GFLOPS 86.7; Latency 4.6 ms; AP 61.5; AP50 87.7; AP75 67.0; APS 36.44; APM 56.5; APL 69.8.
- S12-C67: RF100-VL detection: RF-DETR w/ Fine-Tuning (Ours), size M: # Params. 33.5M; GFLOPS 86.7; Latency 4.6 ms; AP 61.9; AP50 87.9; AP75 67.3; APS 36.4; APM 56.6; APL 70.1.
- S12-C68: RF100-VL detection: RF-DETR (Ours), size 2XL: # Params. 123.5M; GFLOPS 410.2; Latency 15.6 ms; AP 63.3; AP50 88.9; AP75 69.0; APS 38.7; APM 58.2; APL 71.6.
- S12-C69: RF100-VL detection: RF-DETR (Ours) w/ Fine-Tuning, size 2XL: # Params. 123.5M; GFLOPS 410.2; Latency 15.6 ms; AP 63.5; AP50 89.0; AP75 69.2; APS 38.9; APM 58.3; APL 71.7.

## Larger sizes
- S12-C146: RF100-VL detection, larger variants: YOLOv8, size L: # Params. 43.7M; GFLOPS 165.2; Latency 7.9 ms; AP 56.5; AP50 82.1; AP75 61.1; APS 7.1; APM 46.0; APL 48.9.
- S12-C147: RF100-VL detection, larger variants: YOLOv11, size L: # Params. 25.3M; GFLOPS 86.9; Latency 6.4 ms; AP 56.5; AP50 82.2; AP75 61.0; APS 6.4; APM 45.5; APL 49.0.
- S12-C148: RF100-VL detection, larger variants: YOLOv8, size XL: # Params. 68.2M; GFLOPS 257.8; Latency 11.2 ms; AP 56.5; AP50 82.3; AP75 61.0; APS 6.6; APM 45.7; APL 47.9.
- S12-C149: RF100-VL detection, larger variants: YOLOv11, size XL: # Params. 56.9M; GFLOPS 194.9; Latency 10.3 ms; AP 56.2; AP50 81.7; AP75 60.8; APS 6.1; APM 45.9; APL 48.1.
- S12-C150: RF100-VL detection, larger variants: RT-DETR, size R50: # Params. 42M; GFLOPS 136; Latency 8.4 ms; AP 61.7; AP50 87.7; AP75 66.9; APS 38.1; APM 57.1; APL 69.4.
- S12-C151: RF100-VL detection, larger variants: LW-DETR, size L: # Params. 46.8M; GFLOPS 137.5; Latency 6.8 ms; AP 61.5; AP50 87.4; AP75 67.0; APS 37.1; APM 56.4; APL 69.0.
- S12-C152: RF100-VL detection, larger variants: D-FINE, size L: # Params. 31M; GFLOPS 91; Latency 7.5 ms; AP 61.6; AP50 86.4; AP75 67.2; APS 37.8; APM 56.5; APL 70.1.
- S12-C153: RF100-VL detection, larger variants: RF-DETR (Ours), size L: # Params. 34.1M; GFLOPS 119.1; Latency 6.3 ms; AP 62.3; AP50 88.2; AP75 68.0; APS 36.4; APM 57.3; APL 70.6.
- S12-C154: RF100-VL detection, larger variants: RF-DETR (Ours) w/ Fine-Tuning, size L: # Params. 34.1M; GFLOPS 119.1; Latency 6.3 ms; AP 62.6; AP50 88.4; AP75 68.2; APS 37.0; APM 57.5; APL 70.5.
- S12-C155: RF100-VL detection, larger variants: RT-DETR, size R101: # Params. 76M; GFLOPS 259; Latency 11.9 ms; AP 61.0; AP50 87.4; AP75 66.2; APS 36.6; APM 56.3; APL 68.2.
- S12-C156: RF100-VL detection, larger variants: LW-DETR, size XL: # Params. 118.0M; GFLOPS 342.5; Latency 13.0 ms; AP 62.1; AP50 87.9; AP75 67.6; APS 37.4; APM 57.1; APL 70.2.
- S12-C157: RF100-VL detection, larger variants: D-FINE, size XL: # Params. 59.3; GFLOPS 76.8; Latency 11.4 ms; AP 62.2; AP50 86.9; AP75 68.0; APS 37.6; APM 57.4; APL 69.7.
- S12-C158: RF100-VL detection, larger variants: RF-DETR (Ours), size XL: # Params. 35.0M; GFLOPS 199.0; Latency 9.8 ms; AP 62.7; AP50 88.5; AP75 68.5; APS 39.3; APM 58.4; APL 70.4.
- S12-C159: RF100-VL detection, larger variants: RF-DETR (Ours) w/ Fine-Tuning, size XL: # Params. 35.0M; GFLOPS 199.0; Latency 9.8 ms; AP 63.1; AP50 88.6; AP75 69.0; APS 39.6; APM 58.5; APL 70.8.
- S12-C160: RF100-VL detection, larger variants: RF-DETR (Ours), size 2XL: # Params. 123.5M; GFLOPS 410.2; Latency 15.6 ms; AP 63.3; AP50 88.9; AP75 69.0; APS 38.7; APM 58.2; APL 71.6.
- S12-C161: RF100-VL detection, larger variants: RF-DETR (Ours) w/ Fine-Tuning, size 2XL: # Params. 123.5M; GFLOPS 410.2; Latency 15.6 ms; AP 63.5; AP50 89.0; AP75 69.2; APS 38.9; APM 58.3; APL 71.7.

## Fixed architecture
- S12-C177: RF100-VL, fixed architecture evaluation: RF-DETR (Ours) Fixed Architecture, size N: # Params. 30.5M; GFLOPS 31.9; Latency 2.3 ms; AP 57.7; AP50 85.0; AP75 61.9; APS 30.8; APM 51.5; APL 67.4.
- S12-C178: RF100-VL, fixed architecture evaluation: RF-DETR (Ours), size N: # Params. 30.8M; GFLOPS 36.3; Latency 2.5 ms; AP 57.6; AP50 84.9; AP75 62.1; APS 30.7; APM 52.2; APL 66.8.
- S12-C179: RF100-VL, fixed architecture evaluation: RF-DETR w/ Fine-Tuning (Ours), size N: # Params. 30.8M; GFLOPS 36.3; Latency 2.5 ms; AP 58.7; AP50 85.6; AP75 63.5; APS 32.4; APM 52.7; APL 67.0.
- S12-C180: RF100-VL, fixed architecture evaluation: RF-DETR (Ours) Fixed Architecture, size S: # Params. 32.1M; GFLOPS 59.8; Latency 3.5 ms; AP 60.2; AP50 86.7; AP75 65.0; APS 34.2; APM 54.4; APL 68.9.
- S12-C181: RF100-VL, fixed architecture evaluation: RF-DETR (Ours), size S: # Params. 33.3M; GFLOPS 65.5; Latency 3.7 ms; AP 60.7; AP50 87.0; AP75 66.0; APS 35.4; APM 55.4; APL 69.6.
- S12-C182: RF100-VL, fixed architecture evaluation: RF-DETR w/ Fine-Tuning (Ours), size S: # Params. 33.3M; GFLOPS 65.5; Latency 3.7 ms; AP 61.0; AP50 87.2; AP75 66.4; APS 35.3; APM 55.9; APL 69.8.
- S12-C183: RF100-VL, fixed architecture evaluation: RF-DETR (Ours) Fixed Architecture, size M: # Params. 33.7M; GFLOPS 78.8; Latency 4.4 ms; AP 61.2; AP50 87.4; AP75 66.4; APS 35.8; APM 56.1; APL 69.8.
- S12-C184: RF100-VL, fixed architecture evaluation: RF-DETR (Ours), size M: # Params. 33.6M; GFLOPS 91.0; Latency 4.6 ms; AP 61.5; AP50 87.7; AP75 67.0; APS 36.44; APM 56.5; APL 69.8.
- S12-C185: RF100-VL, fixed architecture evaluation: RF-DETR w/ Fine-Tuning (Ours), size M: # Params. 33.6M; GFLOPS 91.0; Latency 4.6 ms; AP 61.9; AP50 87.9; AP75 67.3; APS 36.4; APM 56.6; APL 70.1.
- S12-C186: RF100-VL, fixed architecture evaluation: RF-DETR (Ours) w/ Fixed Architecture, size L: # Params. 33.9M; GFLOPS 125.6; Latency 6.8 ms; AP 62.2; AP50 88.2; AP75 67.8; APS 37.7; APM 57.0; APL 70.5.
- S12-C187: RF100-VL, fixed architecture evaluation: RF-DETR (Ours), size L: # Params. 34.1M; GFLOPS 119.1; Latency 6.3 ms; AP 62.3; AP50 88.2; AP75 68.0; APS 36.4; APM 57.3; APL 70.6.
- S12-C188: RF100-VL, fixed architecture evaluation: RF-DETR (Ours) w/ Fine-Tuning, size L: # Params. 34.1M; GFLOPS 119.1; Latency 6.3 ms; AP 62.6; AP50 88.4; AP75 68.2; APS 37.0; APM 57.5; APL 70.5.
- S12-C189: RF100-VL, fixed architecture evaluation: RF-DETR (Ours, DINOv2-Base) w/ Fixed Architecture, size XL: # Params. 126.4M; GFLOPS 299.3; Latency 11.5 ms; AP 62.9; AP50 88.5; AP75 68.6; APS 37.0; APM 57.5; APL 71.3.
- S12-C190: RF100-VL, fixed architecture evaluation: RF-DETR (Ours), size XL: # Params. 35.0M; GFLOPS 199.0; Latency 9.8 ms; AP 62.7; AP50 88.5; AP75 68.5; APS 39.3; APM 58.4; APL 70.4.
- S12-C191: RF100-VL, fixed architecture evaluation: RF-DETR (Ours) w/ Fine-Tuning, size XL: # Params. 35.0M; GFLOPS 199.0; Latency 9.8 ms; AP 63.1; AP50 88.6; AP75 69.0; APS 39.6; APM 58.5; APL 70.8.
- S12-C192: RF100-VL, fixed architecture evaluation: RF-DETR (Ours, DINOv2-Base) w/ Fixed Architecture, size 2XL: # Params. 126.9M; GFLOPS 438.4; Latency 17.1 ms; AP 63.2; AP50 89.0; AP75 69.3; APS 38.4; APM 58.4; APL 71.5.
- S12-C193: RF100-VL, fixed architecture evaluation: RF-DETR (Ours, DINOv2-Base), size 2XL: # Params. 123.5M; GFLOPS 410.2; Latency 15.6 ms; AP 63.3; AP50 88.9; AP75 69.0; APS 38.7; APM 58.2; APL 71.6.
- S12-C194: RF100-VL, fixed architecture evaluation: RF-DETR (Ours, DINOv2-Base) w/ Fine-Tuning, size 2XL: # Params. 123.5M; GFLOPS 410.2; Latency 15.6 ms; AP 63.5; AP50 89.0; AP75 69.2; APS 38.9; APM 58.3; APL 71.7.
