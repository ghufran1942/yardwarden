# gpu-cluster-runtime

Nexus planes, epochs, routing, query latency split, prefix batching, multiplexing. Locators: `sources/<ID>.md`.

## System structure and epochs
- S16-R19: The primary goal is to attain high execution efficiency on GPU clusters while serving video analysis requests within a specified latency SLO.
- S16-R20: The system can drop requests if it cannot execute them within their deadlines.
- S16-R21: The system could be configured to delay the execution of requests that miss their deadlines to a later time and at a lower priority instead of dropping them.
- S16-D15: Management plane: allows developers to ingest and deploy applications and models, at a timescale of hours to weeks.
- S16-D16: Control plane: via the global scheduler, is responsible for resource allocation and scheduling at a typical timescale of seconds to minutes.
- S16-D17: Data plane: in-application Nexus library instances and backend modules (together, the Nexus runtime) that dispatch and execute user requests at the timescale of milliseconds to seconds.
- S16-R22: The global scheduler interacts with the underlying cluster resource manager (e.g., Mesos, Azure Scale Sets) to acquire CPUs/GPUs for the frontend/backend.
- S16-R23: A load balancer from the underlying cluster spreads user requests across Nexus's distributed frontend.
- S16-I06: Components: Cluster Manager; Global Scheduler (monitor if workload changes; epoch scheduling every epoch); Workload stats store; Frontend = Application Container with Nexus Library; Backend = models (or prefix model with common prefix and suffix1, suffix2), GPU scheduler, GPU; Model Database fed by model ingest.
- S16-R24: Epoch scheduling steps in order: update latency split from query latency SLO; determine whether models can be prefix batched; perform squishy bin packing.
- S16-I07: Models are stored in a model database and may be accompanied by either a sample data set or a batching profile.
- S16-R25: Use the sample dataset, if available, to derive a batching profile.
- S16-R26: A profiler measures the execution latency and memory use for different batch sizes when the models are uploaded.
- S16-I08: Applications are containers that provide the Nexus library to client programs; they are stored in cluster-provided container repositories and, on an ingest instruction, loaded from the repository onto a frontend CPU.
- S16-R27: The global scheduler uses load statistics from the runtime to add or remove frontend and backend nodes from the cluster, and invokes the epoch scheduler to decide which models to execute and at what batch size, and which backend to place the models on so as to balance the load and maximize utilization.
- S16-X07: Multiple models may be mapped onto a single backend only with an execution schedule that ensures they do not interfere.
- S16-I09: Routing table: the mapping from models to backends, sent to frontends.
- S16-I10: Schedule: the matching execution schedule for each backend, sent to backends.
- S16-R28: On receiving a routing table, frontends update their current routing table.
- S16-R29: On receiving a schedule, backends load appropriate models into GPU memory and set their execution schedule.
- S16-D18: Epoch: the granularity at which allocation, scheduling, and routing updates happen.
- S16-C31: Epoch length: typically 30-60s.
- S16-R30: A new epoch can also be triggered by large changes in workload.
- S16-C32: Minimum period between two epochs: 10 seconds, to prevent oscillation from frequent reconfiguration.
- S16-R31: Epoch scheduling produces an updated split of the latency SLO for the individual models inside a query.
- S16-R32: Epoch scheduling combines two or more models that share a prefix and latency SLO into a new prefix-batched model.
- S16-R33: Epoch scheduling performs profile-guided squishy bin packing to allocate the GPU resources for each model.
- S16-R34: Admission control drops excessive requests, using an early-drop policy, to make sure that most requests can be served within their latency constraints within an epoch.
- S16-C33: Target share of requests served within their latency constraints: 99% in the evaluation.
- S16-R35: The application invokes DNNs via the Nexus library API; the library consults the local routing table to find a suitable backend for that model, dispatches the request to the backend, and delivers responses back to the application.
- S16-R36: The application is responsible for packaging and delivering the end-result of the query to the user.
- S16-R37: A backend module uses multiple threads to queue requests from various frontends, selects and executes models on these inputs in a batched mode according to the current schedule, and sends back the results to frontends.
- S16-R38: A backend module can utilize one or more GPUs on a given node, with each GPU managed by a GPU scheduler that schedules tasks on it.

## Query analysis: latency split
- S16-R15: The developer specifies a latency SLO for the entire query, and the system derives latency SLOs for the invoked models and the schedules that meet these latency SLOs.
- S16-D12: γ: average number of outputs that every invocation of Model X yields to Model Y; γ < 1: X operates as a filter; γ = 1: X maps an input to an output; γ > 1: X yields multiple outputs from an input (e.g., detection of objects within a frame).
- S16-C23: Query example: latency budget 100ms; latency split plans for models X and Y: (a) 40ms and 60ms, (b) 50ms and 50ms, (c) 60ms and 40ms.
- S16-F05: γ · p · T_X = q · T_Y; γ = average outputs of X per invocation; p, q = number of GPUs that execute X and Y; T_X, T_Y = per-GPU throughputs of X and Y (reqs/s); condition for the pipeline not to be bottlenecked by any model
- S16-F06: average throughput = p · T_X/(p + q); p, q = number of GPUs that execute X and Y; T_X = per-GPU throughput of X (reqs/s); pipeline throughput divided by the total number of GPUs
- S16-X21: There is no universal best latency split: it depends on γ, which can vary over time; γ = average number of outputs that every invocation of Model X yields to Model Y.
- S16-R16: The latency split for a complex query must account for both batch performance and workload statistics.
- S16-X06: Latency split should not be static but rather adapted over time in accordance with the current workload.
- S16-C24: Model X: Lat 40 ms, 200 Reqs/s; Lat 50 ms, 250 Reqs/s; Lat 60 ms, 300 Reqs/s.
- S16-C25: Model Y: Lat 40 ms, 300 Reqs/s; Lat 50 ms, 400 Reqs/s; Lat 60 ms, 500 Reqs/s.
- S16-C26: Latency budget X = 40, Y = 60 (ms): average throughput (reqs/s) 192.3 at γ = 0.1; 142.9 at γ = 1; 40.0 at γ = 10 (best for γ = 10).
- S16-C27: Latency budget X = 50, Y = 50 (ms): average throughput (reqs/s) 235.3 at γ = 0.1; 153.8 at γ = 1 (best for γ = 1); 34.5 at γ = 10.
- S16-C28: Latency budget X = 60, Y = 40 (ms): average throughput (reqs/s) 272.7 at γ = 0.1 (best for γ = 0.1); 150.0 at γ = 1; 27.3 at γ = 10.
- S16-I20: Dataflow graph of traffic analysis application: input -> SSD; SSD -> car; SSD -> face; car -> output; face -> output.
- S16-R51: Query analysis determines the latency SLO splits for the constituent models, and its output is given as input to the scheduling algorithm of Section 6.1.
- S16-R52: Query analysis extracts the dataflow dependency graph between model invocations in application code.
- S16-F30: minimize over {b_v}: ∑_v R_v l_v(b_v)/b_v, subject to ∑_{u:M_root⇝M_v} l_u(b_u) ≤ L, ∀v ∈ leaf; b_v = batch size of model M_v; R_v = request rate of M_v; l_v(b_v) = latency of M_v at batch size b_v; u ranges over models on the path from the root model M_root to leaf model M_v; L = end-to-end latency SLO of the query; objective = total number of GPUs
- S16-D22: f(u, t): the minimum number of GPUs required to run models represented by u and the subtree at u within the time budget t.
- S16-F31: f(u, t) = min_{k:k≤t} { min_{b:l_u(b)≤k} R_u l_u(b)/b + min_{t′:t′≤t−k} ∑_{v:M_u→M_v} f(v, t′) }; f(u, t) = minimum number of GPUs for u and its subtree within time budget t; k = time budget for node u; b = batch size; l_u(b) = latency of model M_u at batch size b; R_u = request rate of M_u; t′ = budget for the rest of the subtree; v = children of u
- S16-F32: number of time-budget segments = L/ε; L = end-to-end latency SLO; ε = length of a segment; time complexity is quadratic in L/ε
- S16-X11: Dynamic programming solves the fork-join dependency graph case, but the paper describes only the simpler case of tree-like dependency graphs.

## Node runtime
- S16-I21: DNN task stages: pre-processing (including decoding and batching images), forwarding, and post-processing; pre- and post-processing are usually done on the CPU since they are not compute-intensive, whereas forwarding of a neural network model runs on the GPU.
- S16-R69: To achieve maximum GPU utilization, it is necessary to overlap the CPU computation and GPU computation.
- S16-R53: The backend uses a thread pool of workers that pre-process the requests for the next batch and post-process the outputs of the previous batch on CPU, while another thread is dedicated to launching batched executions on the GPU.
- S16-C35: It usually takes 4 to 5 CPU cores to saturate GPU throughput, depending on the amount of computation in the models.
- S16-R54: Nexus uses an event-driven approach to handling I/O, pre- and post-processing.
- S16-X15: DNN frameworks provide no specific support for the concurrent execution of multiple models.
- S16-X16: The GPU runtime will typically serve requests from two processes or containers that share a GPU in first-come-first-served fashion, resulting in an arbitrary interleaving of the operations for the two models.
- S16-R55: The node runtime manages the execution of all models on a GPU, and picks batch sizes and execution schedules for all models in a round-robin fashion to make sure models abide by their latency SLOs.
- S16-X12: Two models that share a GPU in two processes or containers issue requests independently, and the arbitrary interleaving increases the execution latency of both models and makes it hard to predict the latency.
- S16-X17: DNN frameworks assume that if models differ in any layer, they cannot be executed in a batched fashion at all.
- S16-R56: When a model is uploaded, compute the hash of every sub-tree of the model schema and compare it with the existing models in the database to identify common sub-trees.
- S16-R57: At runtime, models with known common sub-trees are loaded partially in the backend and batched at the sub-tree (or prefix) granularity, and the different suffix parts are then executed sequentially.
- S16-D23: Early drop policy: skips over requests that would cause sub-optimal batching.
- S16-R58: The dispatcher scans through the queue using a sliding window whose length is the batch size determined by the global scheduler for a given session, stops at the first request that has enough budget for batched execution latency of the entire window, and drops all earlier requests.
- S16-C36: Early drop simulation: latency SLO 100ms; optimal throughput 500 reqs/s; 99% of requests served within latency SLO; early drop achieves up to 25% higher throughput than lazy drop.
- S16-C37: Throughput (req/s) for α from 1.0 to 1.9 ms: lazy drop rises from about 350 to about 470; early drop rises from about 440 to about 480; optimal 500 (read from graph).
- S16-I22: Nexus supports the execution of models trained by Caffe, Caffe2, Tensorflow (TF), and Darknet, and can be deployed in a cluster using Docker Swarm or Kubernetes.
