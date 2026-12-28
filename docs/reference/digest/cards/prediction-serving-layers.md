# prediction-serving-layers

Clipper request path, cache, interfaces, experiment setup, comparison with TensorFlow Serving. Locators: `sources/<ID>.md`.

## Goals, terms, request path
- S2-C01: Interactive latency for the news recommendation example: <100ms
- S2-R01: Clipper is divided into two layers, (1) the model abstraction layer, which exposes a common API over ML frameworks and models, and (2) the model selection layer, which sits above it and dynamically selects and combines predictions across competing models.
- S2-R02: Models can be modified or swapped transparently to the application.
- S2-R51: The model abstraction layer caches predictions on a per-model basis.
- S2-R03: Neither the end-user applications nor the underlying machine learning frameworks need to be modified to use the caching, batching, selection and straggler mitigation optimizations.
- S2-R52: Clipper is implemented in Rust.
- S2-C02: Code needed to add each supported framework (Apache Spark MLLib, Scikit-Learn, Caffe, TensorFlow, HTK): fewer than 25 lines of code
- S2-C03: Clipper renders low and bounded latency predictions: <20ms
- S2-D01: Training: the process of estimating a model from data.
- S2-D02: Inference: the process of evaluating a model to render predictions.
- S2-R04: Applications provide feedback on prediction accuracy either explicitly (e.g., labeling images) or implicitly (e.g., clicking on a suggested image in a search).
- S2-C04: TIMIT speech corpus: voice recordings for 630 speakers in eight dialects of English
- S2-D03: Prediction latency: the time it takes to render a prediction given a query.
- S2-R05: Because prediction serving is often on the critical path, predictions must both be fast and have bounded tail latencies to meet service level objectives.
- S2-C05: Latency of support vector machines, random forests and deep neural networks: can be substantial (50-100ms)
- S2-C33: Example throughput of "a relatively fast neural network": 100 predictions per second, which is "still orders of magnitude slower than a modern web-server"
- S2-R06: Under heavy query load it is often preferable to marginally degrade accuracy rather than substantially increase latency or lose availability.
- S2-R07: Clipper automatically and adaptively batches prediction requests to maximize the use of batch-oriented framework optimizations while ensuring that prediction latency objectives are still met.
- S2-I01: Dataset MNIST: Type = Image; Size = 70K; Features = 28x28; Labels = 10
- S2-I02: Dataset CIFAR: Type = Image; Size = 60k; Features = 32x32x3; Labels = 10
- S2-I03: Dataset ImageNet: Type = Image; Size = 1.26M; Features = 299x299x3; Labels = 1000
- S2-I04: Dataset Speech (TIMIT): Type = Sound; Size = 6300; Features = 5 sec.; Labels = 39
- S2-C06: Experiment machine: 2 Intel Haswell-EP CPUs; 256 GB of RAM; Ubuntu 14.04 on Linux 4.2.0; single server unless otherwise noted
- S2-C07: Experiment GPU for TensorFlow models: Nvidia Tesla K20c, 5 GB of GPU memory, 2496 cores
- S2-C08: Scaling experiment (Figure 6) networks: 10Gbps and 1Gbps, all servers on the same switch for each network
- S2-R08: The model abstraction layer provides a common prediction interface, ensures resource isolation, and optimizes the query workload for batch oriented machine learning frameworks.
- S2-R09: The model selection layer dispatches queries to one or more models and combines their predictions based on feedback to improve accuracy, estimate uncertainty, and provide robust predictions.
- S2-I05: Applications issue prediction requests to Clipper through application facing REST or RPC APIs.
- S2-R10: Request path step 1: the model selection layer processes the request first and, based on properties of the request and recent feedback, dispatches it to one or more models through the model abstraction layer.
- S2-R11: Request path step 2: the model abstraction layer checks the prediction cache for the query before assigning the query to the adaptive batching queue associated with the desired model.
- S2-R12: Request path step 3: the adaptive batching queue constructs batches of queries that are tuned for the machine learning framework and model.
- S2-R13: Request path step 4: a cross language RPC sends the batch of queries to a model container hosting the model in its native machine learning framework.
- S2-R14: Each model container is hosted in a separate Docker container.
- S2-R15: Request path step 5: after evaluation the predictions are sent back to the model abstraction layer, which populates the prediction cache and returns the results to the model selection layer.
- S2-R16: Request path step 6: the model selection layer combines one or more of the predictions to render a final prediction and confidence estimate, which are both returned to the end-user application.
- S2-R17: Feedback on prediction quality is sent back to the model selection layer through the same application-facing REST/RPC interface.
- S2-R18: The model selection layer joins feedback with the corresponding predictions to improve how it selects and combines future predictions.

## Batching queue position and cache
- S2-D04: Model Abstraction Layer: the layer that provides a common interface across machine learning frameworks, composed of a prediction cache, an adaptive query-batching component, and a set of model containers connected to Clipper via a lightweight RPC system.
- S2-R19: The batching component sits below the prediction cache and aggregates point queries into mini-batches that are dynamically resized for each model container to maximize throughput.
- S2-R20: The prediction cache serves frequent queries without evaluating the model and lets Clipper join the original predictions with any feedback it receives.
- S2-C09: Prediction caching effect on feedback processing throughput with an ensemble of four models: increased by 1.6x, from roughly 6K to 11K observations per second
- S2-I06: Generic prediction function cached by the prediction cache: Predict(m: ModelId, x: X) -> y: Y; m = model id, x = query, y = corresponding model prediction
- S2-I07: The prediction cache exposes a simple non-blocking API with two functions, request and fetch.
- S2-I08: Cache function request: notifies the cache to compute the prediction if it is not already present and returns a boolean indicating whether the entry is in the cache.
- S2-I09: Cache function fetch: checks the cache and returns the query result if present.
- S2-R21: The prediction cache employs an LRU eviction policy, using the standard CLOCK [17] cache eviction algorithm.
- S2-R53: With an adequately sized cache, frequent queries will not be evicted and the cache serves as a partial pre-materialization mechanism for hot items (no cache size is given).
- S2-X01: Changes in predictions due to model selection do not invalidate cache entries, because adaptive model selection occurs above the cache.

## Comparison and limits
- S2-X08: TensorFlow Serving batch sizes are static and rely on a purely timeout based mechanism to avoid starvation, and prediction latency objectives must be achieved by manually tuning the batch size.
- S2-X09: TensorFlow Serving was designed to serve one model at a time and does not directly support feedback, dynamic model selection, or composition.
- S2-C28: Hand-tuned GPU batch sizes that maximize the throughput of TensorFlow Serving: MNIST: 512, CIFAR: 128, ImageNet: 16
- S2-I23: TensorFlow comparison networks: a 4-layer convolutional neural network trained on MNIST; the 8-layer AlexNet architecture trained on CIFAR-10; Google's 22-layer Inception-v3 network trained on ImageNet
- S2-C29: Python model containers: 15-18% performance hit compared to the throughput of TensorFlow Serving; C++ model containers achieve nearly identical performance
- S2-C30: MNIST peak throughput: TensorFlow Serving 23138, Clipper TF-C++ 22269, Clipper TF-Python 19537; mean latency (ms): 43, 45, 52 (figure gives no throughput unit)
- S2-C31: CIFAR-10 peak throughput: TensorFlow Serving 5519, Clipper TF-C++ 5472, Clipper TF-Python 4571; mean latency (ms): 47, 46, 55 (figure gives no throughput unit)
- S2-C32: ImageNet peak throughput: TensorFlow Serving 56, Clipper TF-C++ 52, Clipper TF-Python 47; mean latency (ms): 561, 608, 667 (figure gives no throughput unit)
- S2-D14: Predict time: the time spent performing inference within TensorFlow framework code.
- S2-D15: Queue time: the time spent queued within the model container waiting for the GPU to become available.
- S2-D17: Top bar (third part of the prediction latency of the Clipper model containers): the remaining system overhead, including query serialization and deserialization as well as copying into and out of the network stack.
- S2-R61: The RPC overheads are minimal on the TensorFlow Serving comparison workloads.
- S2-R49: The next prediction batch is queued as soon as the current batch is dispatched to the GPU for inference, in order to saturate the GPU and maximize throughput.
- S2-X10: Models are below Clipper in the software stack and are treated as black-box components.
- S2-X11: Clipper does not optimize the execution of the models within their respective machine learning frameworks; slow models will remain slow when served from Clipper.
- S2-X12: Clipper does not manage the training or re-training of the base models; if all models are out-of-date or inaccurate Clipper will be unable to improve accuracy beyond what can be accomplished through ensembles.
- S2-R50: In prediction serving the dominant cost is computation, not IO, which changes physical resource allocation and batching and latency-hiding strategies.
