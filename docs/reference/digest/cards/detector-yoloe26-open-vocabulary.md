# detector-yoloe26-open-vocabulary

YOLOE-26 text, visual and prompt-free detection: model, training, LVIS tables. Locators: `sources/<ID>.md`.

## Model
- S13-X01: Text prompts are ill-suited for objects that resist concise linguistic description, such as novel industrial defects or fine-grained biological specimens.
- S13-D06: YOLOE-26: open-vocabulary extension that instantiates the YOLOE formulation on the YOLO26 detector, with text-prompted, visual-prompted and prompt-free inference modes.
- S13-D10: RepRTA (Re-parameterizable Region-Text Alignment): text-prompt strategy that uses a MobileCLIP text encoder and a lightweight auxiliary network to align region features with text embeddings.
- S13-D11: SAVPE (Spatial-Aware Visual Prompt Embedding): module that produces visual embeddings through decoupled semantic and activation branches.
- S13-D12: LRPCHead (Lightweight Region Proposal and Classification head): prompt-free head that uses a built-in vocabulary and dedicated feature embeddings to detect generic objects without a language model at inference time.
- S13-I14: YOLOE and YOLOE-26 instantiate the `BNContrastiveHead`.
- S13-F17: B_l = B_l(F_l), Z_l = E_l(F_l); left-hand B_l = box-branch outputs, Z_l = classification embeddings, right-hand B_l(.) and E_l(.) = separate box and embedding heads (calligraphic in source), F_l = detection feature map at pyramid level l
- S13-F18: S_l = exp(tau) * (BN(Z_l) (x) W) + b; S_l in R^{B x K x H x W} = score map (logits, then passed through a sigmoid to give per-class confidence), Z_l = classification embeddings, W in R^{B x K x C} = normalized prompt embeddings for K categories, BN = batch normalization, (x) = inner product of the channel category across spatial locations, tau and b = learnable scalars
- S13-C15: Learnable scalars of eq.17 are initialized to tau = -1 and b = -10.
- S13-R16: Box and classification branches stay aligned by shared spatial indices, so each location on level l produces a paired box prediction and class-score vector.
- S13-R17: YOLOE is trained in three stages: text-prompt (TP), visual-prompt (VP) and prompt-free (PF); TP is the shared initialization stage, and the VP and PF models are each fine-tuned independently from the TP checkpoint.
- S13-R18: YOLOE-26 replaces the YOLO11-based detector with the YOLO26 backbone, neck and end-to-end detection stack; the TP model is initialized from released pretrained YOLO26 detector weights, and the prompting interface is not altered.
- S13-R19: YOLOE-26 upgrades the text encoder from MobileCLIP to MobileCLIP2.
- S13-C16: Data engine: a pretrained YOLOE teacher is prompted with a built-in vocabulary of 4585 classes to refine the training set.
- S13-C17: Pseudo-label rule: predicted boxes that are absent from the original annotations, have IoU < 0.5 with any existing ground-truth box, and exceed a confidence threshold of 0.5 are appended as pseudo-labels for a second round of training.
- S13-R20: The segmentation head is disabled during the initial text-prompt training stage and is trained in a separate subsequent stage from the TP checkpoint.

## Training
- S13-I15: Table 12 TP training data: Objects365-v1 and GoldG grounding data, including GQA and Flickr30k, with COCO images excluded; MobileCLIP is the default text encoder.
- S13-C60: Text-prompted YOLOE-26 E2E head trails Non-E2E by at most 1.1 AP across scales; under visual prompting the gap is 1.0 to 2.6 AP.
- S13-R28: YOLOE-26 training is a four-stage pipeline: TP first, then its best checkpoint initializes three parallel branches: visual prompt (VP), prompt-free (PF) and segmentation (SEG).
- S13-C68: All YOLOE-26 models are trained with a total batch size of 256 across multiple GPUs.
- S13-C95: YOLOE-26 TP stage: backbone from a YOLO26 checkpoint pretrained on Objects365-v1 for 150 epochs; optimizer MuSGD; initial learning rate 1.25 x 10^-3; final learning rate ratio lr_f = 0.5; momentum 0.9; weight decay 5 x 10^-4 (7 x 10^-4 for the S scale).
- S13-C96: YOLOE-26 TP stage: `close_mosaic` = 2 (mosaic disabled for the last 2 epochs); epochs 30 for n/s, 25 for m, 20 for l, 15 for x.
- S13-C97: YOLOE-26 TP stage augmentation: copy-paste probability increases from 0.1 (N) to 0.6 (X), mixup from 0.0 (N) to 0.2 (X); L and X scales use tuned hyperparameters from a separate search.
- S13-C98: YOLOE-26 VP and PF stages: fine-tune from the best TP checkpoint with AdamW, initial learning rate 2 x 10^-3, lr_f = 0.01, momentum 0.9, weight decay 0.025, 10 epochs for all scales.
- S13-R29: In VP training only the SAVPE module and `cv4` heads are unfrozen; in PF training only the final classification layers (`cv3`) are unfrozen.
- S13-C99: YOLOE-26 SEG stage: fine-tune from the best TP checkpoint with MuSGD, lr_0 = 1.25 x 10^-3, lr_f = 0.5, 10 epochs for all scales.
- S13-R30: In SEG training only the segmentation-specific layers (`cv5`, `proto`) are unfrozen.
- S13-I25: All four YOLOE-26 stages share the same training data: Objects365-v1, GQA and Flickr30k, with annotations of all three refined by the YOLOE data engine.

## LVIS results
- S13-C02: YOLOE-26x reaches 40.6 AP on LVIS minival under text prompting.
- S13-C59: YOLOE-26s-TP ablation on LVIS minival, AP_E2E / AP_non-E2E: v8s baseline - / 27.9; 11s baseline - / 27.5; 26s backbone 27.8 / 29.0; + decoupled seg. 28.5 / 29.5; + text encoder upgrade 28.8 / 29.7; + data engine 29.9 / 31.0
- S13-C178: Text prompting, YOLOE-26 Non-E2E branch, s/m/l models: AP gain +1.9-2.9 over YOLOE-v8 and +2.4-3.3 over YOLOE-11.
- S13-C179: Visual prompting, YOLOE-26 Non-E2E branch, s/m/l models: AP gain +2.1-2.9 over YOLOE-v8 and +2.3-2.6 over YOLOE-11.
- S13-C180: Zero-shot segmentation, YOLOE-26 s/m/l models, text and visual prompts: AP^m gain +1.3-3.0 over YOLOE-v8 and +1.8-2.9 over YOLOE-11.
- S13-C181: Prompt-free evaluation, YOLOE-26 Non-E2E setting, s/m/l models: AP gain +0.8-1.7 over YOLOE-v8 and +0.9-2.0 over YOLOE-11.
- S13-C61: Prompt-free YOLOE-26 E2E head stays within 0.7-1.2 AP of the Non-E2E models.
- S13-C158: Prompted detection on LVIS minival (size px, prompt T=text V=visual, mAP^e2e_50-95, mAP_50-95, mAP_r, mAP_c, mAP_f, Params (M), FLOPs (B); T/V value pairs): YOLOE-26n (640, T/V, 23.7/20.9, 24.7/21.9, 20.5/17.6, 24.1/22.3, 26.1/22.4, 3.9/3.1, 6.1)
- S13-C159: Prompted detection on LVIS minival (size px, prompt T=text V=visual, mAP^e2e_50-95, mAP_50-95, mAP_r, mAP_c, mAP_f, Params (M), FLOPs (B); T/V value pairs): YOLOE-26s (640, T/V, 29.9/27.1, 30.8/28.6, 23.9/25.1, 29.6/27.8, 33.0/29.9, 10.7/11.0, 21.9)
- S13-C160: Prompted detection on LVIS minival (size px, prompt T=text V=visual, mAP^e2e_50-95, mAP_50-95, mAP_r, mAP_c, mAP_f, Params (M), FLOPs (B); T/V value pairs): YOLOE-26m (640, T/V, 35.4/31.3, 35.4/33.9, 31.1/33.4, 34.7/34.0, 36.9/33.8, 21.3/25.1, 70.6)
- S13-C161: Prompted detection on LVIS minival (size px, prompt T=text V=visual, mAP^e2e_50-95, mAP_50-95, mAP_r, mAP_c, mAP_f, Params (M), FLOPs (B); T/V value pairs): YOLOE-26l (640, T/V, 36.8/33.7, 37.8/36.3, 35.1/37.6, 37.6/36.2, 38.5/36.1, 25.5/29.3, 89.0)
- S13-C162: Prompted detection on LVIS minival (size px, prompt T=text V=visual, mAP^e2e_50-95, mAP_50-95, mAP_r, mAP_c, mAP_f, Params (M), FLOPs (B); T/V value pairs): YOLOE-26x (640, T/V, 39.5/36.2, 40.6/38.5, 37.4/35.3, 40.9/38.8, 41.0/38.8, 55.2/65.2, 197.7)
- S13-C163: Prompted detection on LVIS minival baselines (size px, prompt T=text V=visual, mAP^e2e_50-95, mAP_50-95, mAP_r, mAP_c, mAP_f, Params (M), FLOPs (B); T/V value pairs): GLIP-T (-, T, -, 26.0, 20.8, 21.4, 31.0, 232, -); GLIPv2-T (-, T, -, 29.0, -, -, -, 232, -); GDINO-T (-, T, -, 27.4, 18.1, 23.3, 32.7, 172, -); DetCLIP-T (-, T, -, 34.4, 26.9, 33.9, 36.3, 155, -); G-1.5 Edge (-, T, -, 33.5, 28.0, 34.3, 33.9, -, -); T-Rex2 (-, V, -, 37.4, 29.9, 33.9, 41.8, -, -); YOLOWorldv2-S (640, T, -, 24.4, 17.1, 22.5, 27.3, 13, -); YOLOE-v8s (640, T/V, -, 27.9/26.2, 22.3/21.3, 27.8/27.7, 29.0/25.7, 12.3/12.6, 29.8); YOLOE-11s (640, T/V, -, 27.5/26.3, 21.4/22.5, 26.8/27.1, 29.3/26.4, 10.7/10.9, 22.7); YOLOWorldv2-M (640, T, -, 32.4, 28.4, 29.6, 35.5, 29, -); YOLOE-v8m (640, T/V, -, 32.6/31.0, 26.9/27.0, 31.9/31.7, 34.4/31.1, 26.4/28.4, 80.7); YOLOE-11m (640, T/V, -, 33.0/31.4, 26.9/27.1, 32.5/31.9, 34.5/31.7, 21.0/24.8, 70.4); YOLOWorldv2-L (640, T, -, 35.5, 25.6, 34.6, 38.1, 48, -); YOLOE-v8l (640, T/V, -, 35.9/34.2, 33.2/33.2, 34.8/34.6, 37.3/34.1, 43.5/47.3, 167.6); YOLOE-11l (640, T/V, -, 35.2/33.7, 29.1/28.1, 35.0/34.6, 36.5/33.8, 26.0/29.8, 89.5)
- S13-C164: Segmentation on LVIS val (prompt T=text V=visual, AP^m, AP^m_r, AP^m_c, AP^m_f; T/V value pairs; dagger = fine-tuned on LVIS-Base): YOLOE-26s (T/V, 20.5/19.1, 18.4/16.1, 18.6/18.2, 23.4/21.4)
- S13-C165: Segmentation on LVIS val (prompt T=text V=visual, AP^m, AP^m_r, AP^m_c, AP^m_f; T/V value pairs; dagger = fine-tuned on LVIS-Base): YOLOE-26n (T/V, 15.1/13.9, 11.9/11.0, 13.9/13.4, 17.9/15.6)
- S13-C166: Segmentation on LVIS val (prompt T=text V=visual, AP^m, AP^m_r, AP^m_c, AP^m_f; T/V value pairs; dagger = fine-tuned on LVIS-Base): YOLOE-26m (T/V, 23.8/22.9, 24.2/23.3, 25.6/26.6, 29.4/28.4)
- S13-C167: Segmentation on LVIS val (prompt T=text V=visual, AP^m, AP^m_r, AP^m_c, AP^m_f; T/V value pairs; dagger = fine-tuned on LVIS-Base): YOLOE-26l (T/V, 24.8/24.3, 21.9/21.9, 23.3/23.6, 27.8/26.1)
- S13-C168: Segmentation on LVIS val (prompt T=text V=visual, AP^m, AP^m_r, AP^m_c, AP^m_f; T/V value pairs; dagger = fine-tuned on LVIS-Base): YOLOE-26x (T/V, 27.4/26.7, 24.9/23.3, 26.2/26.6, 29.8/28.4)
- S13-C169: Segmentation on LVIS val baselines (prompt T=text V=visual, AP^m, AP^m_r, AP^m_c, AP^m_f; T/V value pairs; dagger = fine-tuned on LVIS-Base): YOLOE-v8s (T/V, 17.7/16.8, 15.5/13.5, 16.3/16.7, 20.3/18.2); YOLOE-11s (T/V, 17.6/17.1, 16.1/14.4, 15.6/16.8, 20.5/18.6); YOLOWorld-M† (T, 16.7, 12.6, 14.6, 20.8); YOLOWorldv2-M† (T, 17.8, 13.9, 15.5, 22.0); YOLOE-v8m (T/V, 20.8/20.3, 17.2/17.0, 19.2/20.1, 24.2/22.0); YOLOE-11m (T/V, 21.1/21.0, 17.2/18.3, 19.6/20.6, 24.4/22.6); YOLOWorld-L† (T, 19.1, 14.2, 17.2, 23.5); YOLOWorldv2-L† (T, 19.8, 15.0, 17.5, 23.6); YOLOE-v8l (T/V, 23.5/22.0, 21.9/16.5, 21.6/22.1, 26.4/24.3); YOLOE-11l (T/V, 22.6/22.5, 19.3/20.5, 20.9/21.7, 26.0/24.1)
- S13-C170: Prompt-free detection on LVIS minival (Params, AP, AP_r, AP_c, AP_f, FLOPs; YOLOE-26 AP values are E2E/Non-E2E): YOLOE-26n (2.3, 16.6/17.7, 15.7/15.8, 15.3/16.4, 17.9/19.2, 5.3)
- S13-C171: Prompt-free detection on LVIS minival (Params, AP, AP_r, AP_c, AP_f, FLOPs; YOLOE-26 AP values are E2E/Non-E2E): YOLOE-26s (9.0, 21.4/22.6, 16.2/20.2, 20.1/20.9, 23.5/24.5, 20.8)
- S13-C172: Prompt-free detection on LVIS minival (Params, AP, AP_r, AP_c, AP_f, FLOPs; YOLOE-26 AP values are E2E/Non-E2E): YOLOE-26m (19.4, 25.7/26.4, 26.7/24.5, 24.0/25.0, 26.9/27.9, 68.4)
- S13-C173: Prompt-free detection on LVIS minival (Params, AP, AP_r, AP_c, AP_f, FLOPs; YOLOE-26 AP values are E2E/Non-E2E): YOLOE-26l (23.6, 27.2/28.0, 26.3/25.7, 25.7/26.8, 28.7/29.5, 86.8)
- S13-C174: Prompt-free detection on LVIS minival (Params, AP, AP_r, AP_c, AP_f, FLOPs; YOLOE-26 AP values are E2E/Non-E2E): YOLOE-26x (53.1, 29.9/31.1, 27.5/28.9, 29.1/30.7, 31.1/31.7, 194.4)
- S13-C175: Prompt-free detection on LVIS minival baselines (Params, AP, AP_r, AP_c, AP_f, FLOPs; YOLOE-26 AP values are E2E/Non-E2E): GenerateU-T (297, 26.8, 20.0, 24.9, 29.8, -); GenerateU-L (467, 27.9, 22.3, 25.2, 31.4, -); YOLOE-v8s (13, 21.0, 19.1, 21.3, 21.0, -); YOLOE-11s (11, 20.6, 18.4, 20.2, 21.3, -); YOLOE-v8m (29, 24.7, 22.2, 24.5, 25.3, -); YOLOE-11m (24, 25.5, 21.6, 25.5, 26.1, -); YOLOE-v8l (47, 27.2, 23.5, 27.0, 28.0, -); YOLOE-11l (29, 26.3, 22.7, 25.8, 27.5, -)
- S13-D14: AP in Table S14 is Fixed AP_50-95; subscripts r/c/f denote rare/common/frequent splits.
- S13-X11: YOLOE is evaluated in a zero-shot manner without using any images from LVIS during training.
