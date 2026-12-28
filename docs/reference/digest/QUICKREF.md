# Quick reference

S1 holds the requirements and wins over S2-S17. Items S2-S17 are methods, formulas and constants, not requirements.
Check `conflicts.md` for the item IDs that you use.

| Topic | Card | Contains |
| --- | --- | --- |
| Product requirements | cards/product-requirements.md | Product scope, functional requirements F1-F42, quality requirements Q1-Q22 (S1) |
| Release features licence | cards/release-features-licence.md | Version 1.0 feature list, licence and trademark rules, open decisions (S1) |
| Build and test plan | cards/build-and-test-plan.md | Risks, tests, build order, live test after step 2, quality targets the tests check (S1) |
| Services architecture | cards/services-architecture.md | Services, groups, interfaces, setups, output checks, internal data flow rules (S1) |
| Hardware adapters | cards/hardware-adapters.md | Adapters, supported devices, model export and conversion, per-device latency measurement (S1, S9, S12, S13) |
| Recording and storage | cards/recording-and-storage.md | Recorder, rolling window, storage sizes, NAS, disk protection, data retention (S1) |
| Load balancing and capacity | cards/load-balancing-and-capacity.md | Camera assignment, load balancer, overload, frame groups, load formulas (S1, S16) |
| Cluster and failover | cards/cluster-and-failover.md | Cluster modes, votes, switch steps, standby types, settings, clocks, updates (S1, S14) |
| Health and alert delivery | cards/health-and-alert-delivery.md | Output checks, camera checks, alert delivery, outside watch, disk warnings (S1, S11) |
| Video to alert pipeline | cards/video-to-alert-pipeline.md | The 24 steps from camera to alert, time targets, frame rates, faster processing (S1) |
| Live view and playback | cards/live-view-and-playback.md | Motion focus, playback, timeline, motion level (S1) |
| Intrusion rules | cards/intrusion-rules.md | Approach, fence crossing, peeking, alert levels, rule test, reasons, learned routine (S1) |
| Models and training | cards/models-and-training.md | Model choice, families, comparison, training worker, labels, rollback (S1) |
| Setup users evidence | cards/setup-users-evidence.md | Setup wizard, phone app, two-way talk, guest access, evidence export, backup, activity log (S1) |
| Security and privacy | cards/security-and-privacy.md | Sign-in, passwords, tokens, network exposure, masks, privacy defaults, data retention (S1, S4, S7) |
| Inference batching | cards/inference-batching.md | Batching and queue control for inference: AIMD, delayed batching, batch latency, dropping (S1, S2, S16) |
| Prediction serving layers | cards/prediction-serving-layers.md | Clipper request path, cache, interfaces, experiment setup, comparison with TensorFlow Serving (S2) |
| Model selection ensembles | cards/model-selection-ensembles.md | Exp3 and Exp4 model selection, ensembles, confidence, stragglers, contextual state (S2) |
| GPU scheduling | cards/gpu-scheduling.md | Nexus squishy bin packing: saturate and residual loads, merge rules, NP-hardness (S16) |
| GPU cluster runtime | cards/gpu-cluster-runtime.md | Nexus planes, epochs, routing, query latency split, prefix batching, multiplexing (S16) |
| GPU serving results | cards/gpu-serving-results.md | Nexus motivation, model costs, evaluation workloads and results (S16) |
| Raft state and RPCs | cards/raft-state-and-rpcs.md | Raft goals, state, AppendEntries, RequestVote, server rules, safety properties, state transitions (S1, S14) |
| Raft elections and log | cards/raft-elections-and-log.md | Raft terms, elections, log replication, log repair (S14) |
| Raft safety and timing | cards/raft-safety-and-timing.md | Raft election restriction, commit rule for old terms, timing, performance, proofs (S14) |
| Raft membership changes | cards/raft-membership-changes.md | Raft joint consensus, non-voting members, removed servers (S1, S14) |
| Video config adaptation concepts | cards/video-config-adaptation-concepts.md | Chameleon terms, pipelines, knobs, accuracy and cost, update policies, correlations (S15) |
| Video config profiling algorithms | cards/video-config-profiling-algorithms.md | Chameleon Algorithms 1-3, knob independence, profiling windows, camera groups (S15) |
| Video config adaptation results | cards/video-config-adaptation-results.md | Chameleon evaluation data, results, limits (S15) |
| Continuous learning problem | cards/continuous-learning-problem.md | Ekya terms, retraining and inference tradeoffs, optimization problem (S17) |
| Continuous learning scheduler | cards/continuous-learning-scheduler.md | Ekya thief scheduler, PickConfigs, micro-profiler (S17) |
| Continuous learning results | cards/continuous-learning-results.md | Ekya implementation, evaluation, cloud comparison, limits (S17) |
| Face recognition method | cards/face-recognition-method.md | ArcFace loss, sub-centers, data cleaning, training, embedding at test time (S1, S3) |
| Face recognition results | cards/face-recognition-results.md | ArcFace accuracy tables, thresholds in ablations, inversion results (S3) |
| Person re-ID model | cards/person-reid-model.md | OSNet architecture, training, matching distance, recipes (S1, S4) |
| Person re-ID results | cards/person-reid-results.md | OSNet data sets, accuracy and size tables, cross-domain results (S4) |
| Sound detection method | cards/sound-detection-method.md | PANNs front end, CNN14, Wavegram, loss, augmentation, transfer strategies (S1, S5) |
| Sound detection results | cards/sound-detection-results.md | PANNs accuracy, ablation, cost and transfer tables (S5) |
| Video activity dataset | cards/video-activity-dataset.md | MEVA data set: activities, cameras, annotation process, ActEV metrics (S6) |
| Image text model training | cards/image-text-model-training.md | CLIP architecture, loss pseudocode, training data and hyper-parameters (S1, S7) |
| Image text zero shot use | cards/image-text-zero-shot-use.md | CLIP zero-shot classifier, prompts, ensembles, retrieval, zero-shot results (S7) |
| Image text robustness and limits | cards/image-text-robustness-and-limits.md | CLIP representation quality, distribution shift, human comparison, data overlap, limits, bias, surveillance (S7) |
| Image text bias and surveillance | cards/image-text-bias-and-surveillance.md | CLIP bias probes, surveillance tests, duplicate detector, data ablation, related work (S7) |
| Image text benchmark tables | cards/image-text-benchmark-tables.md | CLIP linear probe protocol, data sets, score tables (S7) |
| Person tracking | cards/person-tracking.md | ByteTrack BYTE association, thresholds, lost tracks, interpolation; project tracking rules (S1, S8) |
| Person tracking results | cards/person-tracking-results.md | ByteTrack ablations and benchmark tables (S8) |
| Pose estimation model | cards/pose-estimation-model.md | RTMPose top-down pipeline, SimCC, losses, training, skip-frame detection (S1, S9) |
| Pose estimation results COCO | cards/pose-estimation-results-coco.md | RTMPose step-by-step ablation, COCO, single-person and whole-body tables (S9) |
| Pose estimation results devices | cards/pose-estimation-results-devices.md | RTMPose data sets AP-10K, CrowdPose, MPII; phone, CPU and GPU latency tables (S9) |
| Head pose estimation | cards/head-pose-estimation.md | 6DRepNet head pose: rotation representation, Gram-Schmidt mapping, geodesic loss, results (S1, S10) |
| Camera tampering features | cards/camera-tampering-features.md | Tampering types, reference models, background, edge and keypoint features (S1, S11) |
| Camera tampering time series | cards/camera-tampering-time-series.md | ARIMA model of feature residuals, stationarity tests, forecast error (S11) |
| Camera tampering results | cards/camera-tampering-results.md | Feature comparison tables, ROC, accuracy at the optimal threshold (S11) |
| Detector RF-DETR model | cards/detector-rfdetr-model.md | RF-DETR architecture, NAS knobs, training, model configurations (S1, S12) |
| Detector RF-DETR latency ablation | cards/detector-rfdetr-latency-ablation.md | RF-DETR latency method, NAS and backbone ablations, decoder and query trade-offs, FLOPs method (S12) |
| Detector RF-DETR results COCO | cards/detector-rfdetr-results-coco.md | RF-DETR COCO detection and segmentation tables (S12) |
| Detector RF-DETR results RF100-VL | cards/detector-rfdetr-results-rf100vl.md | RF-DETR RF100-VL tables, small and large variants, fixed architecture (S12) |
| Detector YOLO26 model | cards/detector-yolo26-model.md | YOLO26 heads, losses, label assignment, segmentation, pose, OBB, export (S1, S13) |
| Detector YOLO26 training | cards/detector-yolo26-training.md | YOLO26 training recipe and hyper-parameter tables (S13) |
| Detector YOLO26 results | cards/detector-yolo26-results.md | YOLO26 ablations and COCO, DOTA, ImageNet tables (S13) |
| Detector YOLOE-26 open vocabulary | cards/detector-yoloe26-open-vocabulary.md | YOLOE-26 text, visual and prompt-free detection: model, training, LVIS tables (S13) |
