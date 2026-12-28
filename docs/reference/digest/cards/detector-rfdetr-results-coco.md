# detector-rfdetr-results-coco

RF-DETR COCO detection and segmentation tables. Locators: `sources/<ID>.md`.

## COCO detection
- S12-D10: Benchmark columns: AP = mAP@50:95; AP50 and AP75 as reported by pycocotools; APS, APM, APL = APSmall, APMedium, APLarge; Latency in ms; size labels N, T, S, M, L, XL, 2XL, Max.
- S12-C15: COCO detection: YOLOv8, size N: # Params. 3.2M; GFLOPS 8.7; Latency 2.1 ms; AP 35.2; AP50 49.2; AP75 38.3; APS 15.8; APM 38.8; APL 51.3.
- S12-C16: COCO detection: YOLOv11, size N: # Params. 2.6M; GFLOPS 6.5; Latency 2.2 ms; AP 37.1; AP50 51.6; AP75 40.4; APS 17.3; APM 40.7; APL 55.6.
- S12-C17: COCO detection: YOLOv8, size S: # Params. 11.2M; GFLOPS 28.6; Latency 2.9 ms; AP 42.4; AP50 57.6; AP75 46.0; APS 22.2; APM 47.1; APL 59.6.
- S12-C18: COCO detection: YOLOv11, size S: # Params. 9.4M; GFLOPS 21.5; Latency 3.2 ms; AP 44.1; AP50 59.3; AP75 47.9; APS 26.1; APM 48.5; APL 62.6.
- S12-C19: COCO detection: YOLOv8, size M: # Params. 25.9M; GFLOPS 78.9; Latency 5.4 ms; AP 47.3; AP50 62.5; AP75 51.5; APS 27.5; APM 52.9; APL 65.1.
- S12-C20: COCO detection: YOLOv11, size M: # Params. 20.1M; GFLOPS 68.0; Latency 5.1 ms; AP 48.3; AP50 63.6; AP75 52.5; APS 29.1; APM 53.8; APL 66.3.
- S12-C21: COCO detection: GroundingDINO, size T: # Params. 173.0M; GFLOPS 1008.3; Latency 427.6 ms (PyTorch latency; TensorRT execution not supported); AP 58.2; AP50 -; AP75 -; APS -; APM -; APL -.
- S12-C22: COCO detection: LW-DETR, size T: # Params. 12.1M; GFLOPS 21.4; Latency 1.9 ms; AP 42.9; AP50 60.7; AP75 45.9; APS 22.7; APM 47.3; APL 60.0.
- S12-C23: COCO detection: D-FINE, size N: # Params. 3.8M; GFLOPS 7.3; Latency 2.1 ms; AP 42.7; AP50 60.2; AP75 45.4; APS 22.9; APM 46.6; APL 62.1.
- S12-C24: COCO detection: RF-DETR (Ours), size N: # Params. 30.5M; GFLOPS 31.9; Latency 2.3 ms; AP 48.0; AP50 67.0; AP75 51.4; APS 25.2; APM 53.5; APL 70.0.
- S12-C25: COCO detection: LW-DETR, size S: # Params. 14.6M; GFLOPS 31.8; Latency 2.6 ms; AP 48.0; AP50 66.8; AP75 51.6; APS 26.7; APM 52.5; APL 65.6.
- S12-C26: COCO detection: D-FINE, size S: # Params. 10.2M; GFLOPS 25.2; Latency 3.5 ms; AP 50.6; AP50 67.6; AP75 55.0; APS 32.6; APM 54.6; APL 66.6.
- S12-C27: COCO detection: RF-DETR (Ours), size S: # Params. 32.1M; GFLOPS 59.8; Latency 3.5 ms; AP 52.9; AP50 71.9; AP75 57.0; APS 32.0; APM 58.3; APL 73.0.
- S12-C28: COCO detection: RT-DETR, size R18: # Params. 36.0M; GFLOPS 100.0; Latency 4.4 ms; AP 49.0; AP50 66.6; AP75 53.3; APS 32.8; APM 52.1; APL 65.0.
- S12-C29: COCO detection: LW-DETR, size M: # Params. 28.2M; GFLOPS 83.9; Latency 4.4 ms; AP 52.6; AP50 72.0; AP75 56.6; APS 32.5; APM 57.6; APL 70.5.
- S12-C30: COCO detection: D-FINE, size M: # Params. 19.2M; GFLOPS 56.6; Latency 5.4 ms; AP 55.0; AP50 72.6; AP75 59.7; APS 37.6; APM 59.4; APL 71.7.
- S12-C31: COCO detection: RF-DETR (Ours), size M: # Params. 33.7M; GFLOPS 78.8; Latency 4.4 ms; AP 54.7; AP50 73.5; AP75 59.2; APS 36.1; APM 59.7; APL 73.8.
- S12-C32: COCO detection: RF-DETR (Ours), size 2XL: # Params. 126.9M; GFLOPS 438.4; Latency 17.2 ms; AP 60.1; AP50 78.5; AP75 65.5; APS 43.2; APM 64.9; APL 76.2.
- S12-C124: COCO detection, larger variants: YOLOv8, size L: # Params. 43.7M; GFLOPS 165.2; Latency 8.0 ms; AP 49.5; AP50 64.7; AP75 54.0; APS 30.2; APM 55.1; APL 68.5.
- S12-C125: COCO detection, larger variants: YOLOv11, size L: # Params. 25.3M; GFLOPS 86.9; Latency 6.5 ms; AP 49.9; AP50 64.9; AP75 54.5; APS 30.4; APM 55.9; APL 68.1.
- S12-C126: COCO detection, larger variants: YOLOv8, size XL: # Params. 68.2M; GFLOPS 257.8; Latency 11.3 ms; AP 50.5; AP50 65.6; AP75 55.1; APS 30.0; APM 56.2; APL 69.5.
- S12-C127: COCO detection, larger variants: YOLOv11, size XL: # Params. 56.9M; GFLOPS 194.9; Latency 10.5 ms; AP 50.9; AP50 66.1; AP75 55.4; APS 31.5; APM 56.6; APL 68.7.
- S12-C128: COCO detection, larger variants: RT-DETR, size R50: # Params. 42M; GFLOPS 136; Latency 8.5 ms; AP 55.0; AP50 73.3; AP75 59.8; APS 37.9; APM 59.7; APL 71.6.
- S12-C129: COCO detection, larger variants: LW-DETR, size L: # Params. 46.8M; GFLOPS 137.5; Latency 6.9 ms; AP 56.1; AP50 74.6; AP75 61.0; APS 37.1; APM 60.4; APL 73.0.
- S12-C130: COCO detection, larger variants: D-FINE, size L: # Params. 31M; GFLOPS 91; Latency 7.5 ms; AP 57.2; AP50 74.9; AP75 62.2; APS 40.6; APM 61.4; APL 73.7.
- S12-C131: COCO detection, larger variants: RF-DETR (Ours), size L: # Params. 33.9M; GFLOPS 125.6; Latency 6.8 ms; AP 56.5; AP50 75.1; AP75 61.3; APS 39.0; APM 61.0; APL 73.9.
- S12-C132: COCO detection, larger variants: RT-DETR, size R101: # Params. 76M; GFLOPS 259; Latency 12.0 ms; AP 56.1; AP50 74.5; AP75 61.1; APS 38.1; APM 60.4; APL 73.4.
- S12-C133: COCO detection, larger variants: LW-DETR, size XL: # Params. 118.0M; GFLOPS 342.5; Latency 13.0 ms; AP 58.3; AP50 76.9; AP75 63.3; APS 40.2; APM 63.3; APL 74.7.
- S12-C134: COCO detection, larger variants: D-FINE, size XL: # Params. 62M; GFLOPS 202; Latency 11.5 ms; AP 59.3; AP50 76.8; AP75 64.6; APS 42.1; APM 64.2; APL 76.3.
- S12-C135: COCO detection, larger variants: RF-DETR (Ours), size XL: # Params. 126.4M; GFLOPS 299.3; Latency 11.5 ms; AP 58.6; AP50 77.4; AP75 63.8; APS 40.3; APM 63.9; APL 76.2.
- S12-C136: COCO detection, larger variants: RF-DETR (Ours), size 2XL: # Params. 126.9M; GFLOPS 438.4; Latency 17.2 ms; AP 60.1; AP50 78.5; AP75 65.5; APS 43.2; APM 64.9; APL 76.2.
- S12-C137: COCO detection, larger variants: RF-DETR (Ours), size Max: # Params. 132.4M; GFLOPS 1742.5; Latency 98.0 ms; AP 61.8; AP50 79.7; AP75 67.7; APS 47.5; APM 66.1; APL 76.0.

## COCO segmentation
- S12-C202: COCO instance segmentation, claim as printed in the caption: "RF-DETR (nano) outperforms FastInst by 4.4%, while running nearly ten times faster".
- S12-R34: YOLO segmentation latencies here include the conversion of protos into masks.
- S12-C33: COCO instance segmentation: YOLOv8, size N: # Params. 3.4M; GFLOPS 12.6; Latency 3.5 ms; AP 28.3; AP50 45.6; AP75 29.8; APS 9.3; APM 31.3; APL 44.3.
- S12-C34: COCO instance segmentation: YOLOv11, size N: # Params. 2.9M; GFLOPS 10.4; Latency 3.6 ms; AP 30.0; AP50 47.8; AP75 31.5; APS 10.0; APM 33.4; APL 47.7.
- S12-C35: COCO instance segmentation: YOLOv8, size S: # Params. 11.8M; GFLOPS 42.6; Latency 4.2 ms; AP 34.0; AP50 53.8; AP75 36.0; APS 13.6; APM 38.5; APL 52.2.
- S12-C36: COCO instance segmentation: YOLOv11, size S: # Params. 10.1M; GFLOPS 35.5; Latency 4.6 ms; AP 35.0; AP50 55.4; AP75 37.1; APS 15.3; APM 39.7; APL 53.9.
- S12-C37: COCO instance segmentation: YOLOv8, size M: # Params. 27.3M; GFLOPS 110.2; Latency 7.0 ms; AP 37.3; AP50 58.2; AP75 39.9; APS 16.7; APM 43.0; APL 56.1.
- S12-C38: COCO instance segmentation: YOLOv11, size M: # Params. 22.4M; GFLOPS 123.3; Latency 6.9 ms; AP 38.5; AP50 60.0; AP75 40.9; APS 18.0; APM 44.3; APL 57.6.
- S12-C39: COCO instance segmentation: RF-DETR-Seg. (Ours), size N: # Params. 33.6M; GFLOPS 50.0; Latency 3.4 ms; AP 40.3; AP50 63.0; AP75 42.6; APS 16.3; APM 45.3; APL 63.6.
- S12-C40: COCO instance segmentation: RF-DETR-Seg. (Ours), size S: # Params. 33.7M; GFLOPS 70.6; Latency 4.4 ms; AP 43.1; AP50 66.2; AP75 45.9; APS 21.9; APM 48.5; APL 64.1.
- S12-C41: COCO instance segmentation: FastInst, size R50: # Params. 29.7M; GFLOPS 99.7; Latency 39.6 ms (PyTorch latency; TensorRT execution not supported); AP 34.9; AP50 56.0; AP75 36.2; APS 13.3; APM 38.0; APL 56.8.
- S12-C42: COCO instance segmentation: MaskDINO, size R50: # Params. 52.1M; GFLOPS 586; Latency 242 ms (PyTorch latency; TensorRT execution not supported); AP 46.3; AP50 69.0; AP75 50.7; APS 26.1; APM 49.3; APL 66.1.
- S12-C43: COCO instance segmentation: RF-DETR-Seg. (Ours), size M: # Params. 35.7M; GFLOPS 102.0; Latency 5.9 ms; AP 45.3; AP50 68.4; AP75 48.8; APS 25.5; APM 50.4; APL 65.3.
- S12-C44: COCO instance segmentation: RF-DETR (Ours), size 2XL: # Params. 38.6M; GFLOPS 435.3; Latency 21.8 ms; AP 49.9; AP50 73.1; AP75 54.5; APS 33.9; APM 54.1; APL 65.7.
- S12-R65: The GroundingDINO COCO AP is the value reported by mmdetection, because mmdetection does not release a model artifact for GroundingDINO fine-tuned on COCO; parameter count, GFLOPS and latency are benchmarked on the released open-vocabulary mmGroundingDINO model.
- S12-C203: COCO instance segmentation, claim as printed in the text: "RF-DETR-Seg (nano) beats FastInst by 5.4% while running almost ten times faster".
- S12-C138: COCO instance segmentation, larger variants: YOLOv8, size L: # Params. 46.0M; GFLOPS 220.5; Latency 9.7 ms; AP 39.0; AP50 60.5; AP75 41.7; APS 18.0; APM 44.7; APL 57.8.
- S12-C139: COCO instance segmentation, larger variants: YOLOv11, size L: # Params. 27.6M; GFLOPS 132.2; Latency 8.3 ms; AP 39.5; AP50 61.5; AP75 42.1; APS 18.6; APM 45.5; APL 59.4.
- S12-C140: COCO instance segmentation, larger variants: YOLOv8, size XL: # Params. 71.8M; GFLOPS 344.1; Latency 14.0 ms; AP 39.5; AP50 61.3; AP75 42.1; APS 18.9; APM 45.6; APL 58.8.
- S12-C141: COCO instance segmentation, larger variants: YOLOv11, size XL: # Params. 62.1M; GFLOPS 296.4; Latency 13.7 ms; AP 40.1; AP50 62.4; AP75 42.6; APS 18.8; APM 46.4; APL 60.1.
- S12-C142: COCO instance segmentation, larger variants: RF-DETR (Ours), size L: # Params. 36.2M; GFLOPS 151.1; Latency 8.8 ms; AP 47.1; AP50 70.5; AP75 50.9; APS 28.4; APM 52.1; APL 65.6.
- S12-C143: COCO instance segmentation, larger variants: RF-DETR (Ours), size XL: # Params. 38.1M; GFLOPS 260.0; Latency 13.5 ms; AP 48.8; AP50 72.2; AP75 53.1; APS 30.6; APM 53.3; APL 65.9.
- S12-C144: COCO instance segmentation, larger variants: RF-DETR (Ours), size 2XL: # Params. 38.6M; GFLOPS 435.3; Latency 21.8 ms; AP 49.9; AP50 73.1; AP75 54.5; APS 33.9; APM 54.1; APL 65.7.
- S12-C145: COCO instance segmentation, larger variants: RF-DETR (Ours), size Max: # Params. 40.1M; GFLOPS 1668.2; Latency 95.6 ms; AP 50.5; AP50 74.0; AP75 55.4; APS 34.6; APM 54.2; APL 65.4.

## Fine-tuning after NAS
- S12-C162: COCO detection, fine-tuning after NAS: RF-DETR (Ours) w/ Fine-Tuning, size N: # Params. 30.5M; GFLOPS 31.9; Latency 2.3 ms; AP +0.4; AP50 +0.6; AP75 +0.3; APS +0.1; APM +0.1; APL +1.3 (metrics are changes against the row without fine-tuning).
- S12-C163: COCO detection, fine-tuning after NAS: RF-DETR (Ours) w/ Fine-Tuning, size S: # Params. 32.1M; GFLOPS 59.8; Latency 3.5 ms; AP +0.1; AP50 +0.2; AP75 +0.2; APS -0.2; APM +0.2; APL +0.1 (metrics are changes against the row without fine-tuning).
- S12-C164: COCO detection, fine-tuning after NAS: RF-DETR (Ours) w/ Fine-Tuning, size M: # Params. 33.7M; GFLOPS 78.8; Latency 4.4 ms; AP +0.0; AP50 +0.1; AP75 +0.0; APS -0.1; APM +0.1; APL -0.1 (metrics are changes against the row without fine-tuning).
- S12-C165: COCO detection, fine-tuning after NAS: RF-DETR (Ours) w/ Fine-Tuning, size L: # Params. 33.9M; GFLOPS 125.6; Latency 6.8 ms; AP +0.0; AP50 +0.0; AP75 +0.0; APS -0.1; APM +0.1; APL +0.1 (metrics are changes against the row without fine-tuning).
- S12-C166: COCO detection, fine-tuning after NAS: RF-DETR (Ours) w/ Fine-Tuning, size XL: # Params. 126.4M; GFLOPS 299.3; Latency 11.5 ms; AP +0.3; AP50 +0.1; AP75 +0.2; APS +0.5; APM +0.4; APL +0.1 (metrics are changes against the row without fine-tuning).
- S12-C167: COCO detection, fine-tuning after NAS: RF-DETR (Ours) w/ Fine-Tuning, size 2XL: # Params. 126.9M; GFLOPS 438.4; Latency 17.2 ms; AP +0.1; AP50 +0.0; AP75 +0.3; APS +0.5; APM +0.2; APL +0.1 (metrics are changes against the row without fine-tuning).
- S12-C170: COCO segmentation, fine-tuning after NAS: RF-DETR-Seg. w/ Fine-Tuning (Ours), size N: # Params. 33.6M; GFLOPS 50.0; Latency 3.4 ms; AP +0.1; AP50 +0.4; AP75 +0.0; APS -0.5; APM +0.2; APL +0.7 (metrics are changes against the row without fine-tuning).
- S12-C171: COCO segmentation, fine-tuning after NAS: RF-DETR w/ Fine-Tuning (Ours), size S: "Did Not Improve" (no values given).
- S12-C172: COCO segmentation, fine-tuning after NAS: RF-DETR w/ Fine-Tuning (Ours), size M: "Did Not Improve" (no values given).
- S12-C173: COCO segmentation, fine-tuning after NAS: RF-DETR (Ours) w/ Fine-Tuning, size L: "Did Not Improve" (no values given).
- S12-C174: COCO segmentation, fine-tuning after NAS: RF-DETR (Ours) w/ Fine-Tuning, size XL: "Did Not Improve" (no values given).
- S12-C175: COCO segmentation, fine-tuning after NAS: RF-DETR (Ours) w/ Fine-Tuning, size 2XL: "Did Not Improve" (no values given).
