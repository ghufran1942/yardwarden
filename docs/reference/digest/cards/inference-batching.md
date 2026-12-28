# inference-batching

Batching and queue control for inference: AIMD, delayed batching, batch latency, dropping. Locators: `sources/<ID>.md`.

## Requirement
- S1-C54: Frames from many cameras together: the detection service gives the model a group of frames in one step, and waits 10 milliseconds at most, so alerts are not late.
- S1-R192: Group: the detection service puts frames from many cameras into one group, and the load balancer selects the accelerator.
- S1-R209: If the model falls behind, the platform drops old frames and uses the newest one; a queue of old frames would delay alerts.
- S1-R216: Best frame only: face and license plate recognition run on the sharpest and largest image of each track; if a much better image arrives later, recognition runs one more time.

## Clipper: adaptive batching and containers
- S2-R22: Batching requires all queries in the batch to complete before returning a single prediction, so it improves throughput at the expense of increased latency.
- S2-D05: SLO: service level objective; here an explicitly stated latency objective specified by users, against which Clipper tunes batched query evaluation to maximize throughput.
- S2-C10: Throughput improvement from batching: up to 26x (Scikit-Learn linear SVM, Figure 4) while meeting a 20ms latency SLO
- S2-R23: Each model container has its own adaptive batching queue tuned to the latency profile of that container and a corresponding thread to process predictions.
- S2-R24: Predictions are processed by removing as many queries as possible from a queue, up to the maximum batch size for that model container, and sending them as a single batch prediction RPC to the container.
- S2-R25: Clipper imposes a maximum batch size to ensure that latency objectives are met and to avoid excessively delaying the first queries in the batch.
- S2-X02: For frameworks with a static batch size (GPU frameworks such as TensorFlow), when fewer predictions than the batch size are rendered the input must be padded to reach the defined size.
- S2-X13: For frameworks with a static batch size, padding the input to the defined size reduces model throughput without any improvement in prediction latency.
- S2-R54: For frameworks with a static batch size, careful tuning of the batch size should be done to maximize inference performance.
- S2-X03: For frameworks with a static batch size, batch size tuning must be done offline and is fixed by the time a model is deployed.
- S2-D06: Latency profile: the expected time to evaluate a batch of a given size.
- S2-C11: Difference in maximum batch size executable within a 20ms latency SLO between the linear SVM and the kernel SVM: 241x
- S2-C12: Throughput under the 20ms latency SLO: linear SVM nearly 30,000 qps; kernel SVM limited to 200 qps
- S2-C13: SLO line used in the container latency profiles: 20000 us (all six models a-f)
- S2-C14: No-Op container throughput (qps): Adaptive 48386, Quantile Regression 46084, No Batching 8963; P99 latency (us): Adaptive 20448, Quantile Regression 20261, No Batching 152 (the figure prints these same six labels over all six models although the bar heights differ)
- S2-D07: Optimal batch size: the batch size that maximizes throughput subject to the constraint that the batch evaluation latency is under the target SLO.
- S2-F01: AIMD maximum batch size, per model container: additively increase the batch size by a fixed amount until the latency to process a batch exceeds the latency objective; at this point perform a small multiplicative backoff, reducing the batch size by 10% (source gives this in prose; the fixed amount is not given)
- S2-C15: AIMD multiplicative backoff: reduce the batch size by 10%
- S2-R55: Because the optimal batch size does not fluctuate substantially, Clipper uses a much smaller backoff constant than other Additive-Increase, Multiplicative-Decrease schemes [15].
- S2-R26: Alternative batching strategy explored: use quantile regression to estimate the 99th-percentile (P99) latency as a function of batch size and set the maximum batch size accordingly.
- S2-R27: Clipper employs the AIMD scheme as the default, because it performs nearly identically to quantile regression, is significantly simpler and easier to tune, and is robust to changes in throughput capacity of a model.
- S2-D08: Delayed batching: under moderate or bursty loads, when the batching queue may contain less queries than the maximum batch size, briefly delaying the dispatch of the next batch to allow more queries to arrive.
- S2-C16: Delayed batching gain for the Scikit-Learn SVM: a 2ms batch delay provides a 3.3x improvement in throughput
- S2-C17: Delayed batching gain for the Spark SVM: no increase in throughput
- S2-C18: Latency objectives needed for interactive applications: 10-20ms
- S2-C19: Batch wait timeouts measured: 0, 1000, 2000, 3000, 4000 us
- S2-I10: Common batch prediction interface for model containers: interface Predictor<X,Y> { List<List<Y>> pred_batch(List<X> inputs); }
- S2-I11: pred_batch is called via the RPC interface to compute the predictions for a batch of inputs; the return type is a nested list because each input may produce multiple outputs.
- S2-R28: To add a new type of model, model builders only need to implement the standard batch prediction interface in Listing 1.
- S2-I12: Clipper includes language specific container bindings for C++, Java, and Python.
- S2-R29: Each model is managed in a separate Docker container for process isolation, so that variability in performance and stability of frameworks does not interfere with the overall availability of Clipper.
- S2-X04: Any state associated with a model, such as the model parameters, is provided to the container during initialization and the container itself is stateless after initialization.
- S2-R56: Because containers are stateless after initialization, resource intensive machine learning frameworks can be replicated across multiple machines or given access to specialized hardware (e.g., GPUs) when needed to meet serving demand.
- S2-R30: Clipper supports replicating model containers, both locally and across a cluster, and performs adaptive batching independently for each replica.
- S2-C20: Replica scaling on a four-node GPU cluster with a 10Gbps Ethernet switch: 3.95x throughput increase, from 19,500 qps (single model container on a local GPU) to 77,000 qps (four replicas each on a different machine)
- S2-X05: With a 1Gbps switch the aggregate throughput of the GPUs is higher than 1Gbps, so the network becomes saturated when replicating to a second remote machine.
- S2-X06: As inputs grow to large images, audio signals, or even video, the network will continue to be a bottleneck to scaling out prediction serving applications.
- S2-X08: TensorFlow Serving batch sizes are static and rely on a purely timeout based mechanism to avoid starvation, and prediction latency objectives must be achieved by manually tuning the batch size.
- S2-X09: TensorFlow Serving was designed to serve one model at a time and does not directly support feedback, dynamic model selection, or composition.
- S2-C28: Hand-tuned GPU batch sizes that maximize the throughput of TensorFlow Serving: MNIST: 512, CIFAR: 128, ImageNet: 16
- S2-D14: Predict time: the time spent performing inference within TensorFlow framework code.
- S2-D15: Queue time: the time spent queued within the model container waiting for the GPU to become available.
- S2-D17: Top bar (third part of the prediction latency of the Clipper model containers): the remaining system overhead, including query serialization and deserialization as well as copying into and out of the network stack.
- S2-R61: The RPC overheads are minimal on the TensorFlow Serving comparison workloads.
- S2-R49: The next prediction batch is queued as soon as the current batch is dispatched to the GPU for inference, in order to saturate the GPU and maximize throughput.

## Nexus: batching model
- S16-X01: Batching works only when multiple inputs are applied to the same model in conventional DNN execution systems.
- S16-D06: Batching: grouping input matrices into higher-dimensional ones before applying custom "batched" implementations of the kernels.
- S16-C16: On an NVIDIA GTX1080, batching improves the throughput of model execution by 4.7-13.3× for batch sizes of 32 for VGG, ResNet, and Inception models relative to executing them individually.
- S16-F02: batch_lat(b) = αb + β; batch_lat(b) = batched execution latency; b = batch size; β = fixed cost to invoke a model; α = cost of each additional task in the batch
- S16-C17: Model A batching profile: batch 4: Lat 50 ms, 80 Req/s; batch 8: Lat 75 ms, 107 Req/s; batch 16: Lat 100 ms, 160 Req/s.
- S16-C18: Model B batching profile: batch 4: Lat 50 ms, 80 Req/s; batch 8: Lat 90 ms, 89 Req/s; batch 16: Lat 125 ms, 128 Req/s.
- S16-C19: Model C batching profile: batch 4: Lat 60 ms, 66.7 Req/s; batch 8: Lat 95 ms, 84 Req/s; batch 16: Lat 125 ms, 128 Req/s.
- S16-D10: Batching profile: the batch execution latency and throughput of a model at different batch sizes.
- S16-C20: Example latency SLOs for tasks invoking models A, B, and C are 200ms, 250ms, and 250ms, respectively.
- S16-R13: To maximize GPU efficiency, choose the largest possible batch size while still meeting the latency SLO.
- S16-X04: When a GPU serves one task type, the batch execution cost for that task type cannot exceed half of the task's latency SLO, because a task that missed being scheduled with a batch is executed as part of the next batch and its latency is twice the batch execution cost.
- S16-F03: GPUs for Model A = r_A/160; GPUs for Model B = r_B/128; GPUs for Model C = r_C/128; r_A, r_B, r_C = observed request rates (reqs/sec) of models A, B, C; 160 and 128 = maximum single-GPU throughput (reqs/sec) at batch size 16
- S16-R68: Model serving systems need to perform adaptive batching based on the number of requests received.

## Nexus: dropping
- S16-R17: When there is a burst of requests, the system needs to drop certain requests in order to serve the remaining requests within the latency SLO.
- S16-D13: Lazy dropping: drop a request only when it has already missed its deadline, and determine the batch size based on the time budget remaining for the earliest request in the queue (as in Clipper).
- S16-C29: Lazy dropping simulation: latency SLO 100ms; optimal model throughput on a single GPU 500 reqs/s; α varied; uniform and Poisson arrivals; mean request rate 90% of the optimal throughput.
- S16-D14: Bad rate: the percentage of requests that exceed the deadline or get dropped.
- S16-C30: Lazy dropping bad rate against α (1.0 to 1.9 ms): uniform arrivals stay at 0%; Poisson arrivals fall from about 37% at α = 1.0 to about 0% at α = 1.9 (read from graph).
- S16-X22: Lazy dropping performs poorly for Poisson distributions when α is small and β is correspondingly high: the system always attempts to execute the oldest received request, so it often has to resort to a small batch size to meet the deadline, and the dispatcher falls behind further because the high fixed cost is not amortized over sufficient requests; α = cost of each additional task in the batch; β = fixed cost to invoke a model (β reduces as α increases at fixed throughput).
- S16-R18: The runtime needs to consider batch efficiency in determining what tasks to dispatch.
- S16-R20: The system can drop requests if it cannot execute them within their deadlines.
- S16-R21: The system could be configured to delay the execution of requests that miss their deadlines to a later time and at a lower priority instead of dropping them.
- S16-R34: Admission control drops excessive requests, using an early-drop policy, to make sure that most requests can be served within their latency constraints within an epoch.
- S16-D23: Early drop policy: skips over requests that would cause sub-optimal batching.
- S16-R58: The dispatcher scans through the queue using a sliding window whose length is the batch size determined by the global scheduler for a given session, stops at the first request that has enough budget for batched execution latency of the entire window, and drops all earlier requests.
- S16-C36: Early drop simulation: latency SLO 100ms; optimal throughput 500 reqs/s; 99% of requests served within latency SLO; early drop achieves up to 25% higher throughput than lazy drop.
- S16-C37: Throughput (req/s) for α from 1.0 to 1.9 ms: lazy drop rises from about 350 to about 470; early drop rises from about 440 to about 480; optimal 500 (read from graph).
