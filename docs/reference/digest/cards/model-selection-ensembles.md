# model-selection-ensembles

Exp3 and Exp4 model selection, ensembles, confidence, stragglers, contextual state. Locators: `sources/<ID>.md`.

## Model selection layer
- S2-D09: Model Selection Layer: the layer that uses feedback to dynamically select one or more of the deployed models and combine their outputs to provide more accurate and robust predictions.
- S2-R31: The model selection layer continuously learns from feedback throughout the lifetime of an application and automatically compensates for failing models without human intervention.
- S2-I13: Model selection policy interface: interface SelectionPolicy<S, X, Y> { S init(); List<ModelId> select(S s, X x); pair<Y, double> combine(S s, X x, Map<ModelId, Y> pred); S observe(S s, X x, Y feedback, Map<ModelId, Y> pred); }
- S2-I14: SelectionPolicy types: X = query type, Y = prediction type, S = state type that encodes the learned state of the selection algorithm
- S2-I15: SelectionPolicy.init returns an initial instance of the selection policy state.
- S2-I16: SelectionPolicy.select and SelectionPolicy.combine are responsible for choosing which models to query and how to combine the results; combine can also compute other information, such as a prediction confidence score.
- S2-I17: SelectionPolicy.observe is used to update the state S based on feedback from front-end applications.
- S2-R32: The selection policy state is isolated and an initialization function is required, so that Clipper can efficiently instantiate many instances of the selection policy for fine-grained contextualized model selection.
- S2-R33: Two generic policies are provided: a single model selection policy based on the Exp3 algorithm and an ensemble model selection policy based on the Exp4 algorithm (Auer et al. [6]).
- S2-R34: Users can implement their own selection policies through the API and can modify the choice of policy over time.
- S2-I18: Deep learning model: Framework = Caffe; Model = VGG [54]; Size (Layers) = 13 Conv. and 3 FC
- S2-I19: Deep learning model: Framework = Caffe; Model = GoogLeNet [57]; Size (Layers) = 96 Conv. and 5 FC
- S2-I20: Deep learning model: Framework = Caffe; Model = ResNet [29]; Size (Layers) = 151 Conv. and 1 FC
- S2-I21: Deep learning model: Framework = Caffe; Model = CaffeNet [22]; Size (Layers) = 5 Conv. and 3 FC
- S2-I22: Deep learning model: Framework = TensorFlow; Model = Inception [58]; Size (Layers) = 6 Conv, 1 FC, & 3 Incept.
- S2-D10: Multi-armed bandit problem: the task of optimally choosing between k possible actions (e.g., models) each with a stochastic reward (e.g., feedback), where only the reward for the selected action can be observed.
- S2-R57: Solutions to the multi-armed bandit problem must address the trade-off between exploring possible actions and exploiting the estimated best action.
- S2-C21: Exp3 initial weight: s_i = 1 for each of the k deployed models; s_i = weight of model i
- S2-F02: Exp3 selection probability: p_i = s_i / sum_{j=1}^{k} s_j; p_i = probability of selecting model i, s_i = weight of model i, k = number of deployed models
- S2-F03: Exp3 loss range: L(y, yhat) in [0, 1]; L = loss observed for each prediction, yhat = prediction, y = true value
- S2-F04: Exp3 weight update for the selected model i: s_i <- s_i exp(-eta L(y, yhat) / p_i); s_i = weight of model i, eta = constant that determines how quickly Clipper responds to recent feedback (value not given), L(y, yhat) = loss in [0, 1], yhat = prediction, y = true value, p_i = probability of selecting model i
- S2-D11: Example given for the loss L(y, yhat) with respect to the true value y: "the fraction of words that were transcribed correctly during speech recognition".
- S2-R35: Exp3 requires only a single model evaluation for each prediction.
- S2-R36: The ensemble model selection policies adaptively combine the predictions from all available models, using linear ensemble methods that compute a weighted average of the base model predictions.
- S2-C22: ImageNet ensemble relative reduction in error rate: 5.2%
- S2-R37: Exp4 constructs a weighted combination of all base model predictions and updates weights based on the individual model prediction error.
- S2-X07: Accuracy when using Exp3 is bounded by the accuracy of the single best model; Exp4 can exceed it at the cost of evaluating all the base models for each prediction.
- S2-C23: CIFAR-10 Top 1 error rate: best single model 0.0915; ensemble 0.0845; 4-agree confident 0.061, unsure 0.1807; 5-agree confident 0.0235, unsure 0.126
- S2-C24: ImageNet Top-5 error rate: best single model 0.0618; ensemble 0.0586; 4-agree confident 0.0469, unsure 0.3182; 5-agree confident 0.0327, unsure 0.1983
- S2-D12: 4-agree and 5-agree: ensemble predictions in which the queries have been separated by the ensemble prediction confidence (four or five models agree).
- S2-D16: Bar width in Figure 7 (4-agree and 5-agree groups, confident and unsure bars): the width of each bar defines the proportion of examples in that category (the figure prints no width values).

## Robustness, confidence, stragglers
- S2-R38: Online selection policies automatically detect degraded models using feedback and compensate by switching to another model (Exp3) or down-weighting the failing model (Exp4).
- S2-C25: Model failure simulation: five Caffe models on CIFAR; 20K sequential queries with immediate feedback; best-performing model degraded after 5K queries and allowed to recover after 10K queries
- S2-R39: When a degraded model recovers, the model selection policies gradually send queries back to it.
- S2-R40: Applications can choose to only accept predictions above a confidence threshold and use a sensible default decision when the confidence falls below the threshold.
- S2-F05: Ensemble confidence (combine function): confidence measure computed by calculating the number of models that agree with the final prediction
- S2-R41: Straggler mitigation design choice: rendering a late prediction is worse than rendering an inaccurate prediction.
- S2-D13: Straggler: the source uses this term but gives no definition; it says "as we add model containers we increase the chance of stragglers adversely affecting tail latencies" and that straggler mitigation renders predictions "without waiting for slow models".
- S2-R42: For each query the model selection layer maintains a latency deadline determined by the latency SLO.
- S2-R43: At the latency deadline the combine function of the model selection policy is invoked with the subset of the predictions that are available.
- S2-R44: The model selection policy must render a final prediction using only the available base model predictions and communicate the potential loss in accuracy in its confidence score.
- S2-R45: Missing predictions are currently substituted with their average value.
- S2-F06: Confidence under straggler mitigation: confidence = the fraction of models that agree on the prediction
- S2-C26: Latency objective in the straggler experiment: 20ms
- S2-R46: Straggler mitigation maintains the latency objective as additional models are deployed, at the cost of a reduced ensemble size.
- S2-R58: While tail latencies increase significantly with even small ensembles, most of the predictions arrive by the latency deadline.
- S2-R59: The ensemble in the straggler experiment can tolerate the loss of small numbers of component models with only a slight reduction in accuracy.
- S2-C27: Straggler experiment ensemble sizes: 1 to 16 SK-Learn Random Forest models applied to MNIST
- S2-R47: The model selection layer can be configured to instantiate a unique model selection state for each user, context, or session.
- S2-R48: The context specific session state is managed in an external database system; the current implementation uses Redis.
- S2-R60: On TIMIT, the ensemble selection policy quickly identifies a combination of models that out-performs even the users' designated dialect model by using feedback from the serving workload.
- S2-C34: TIMIT prediction error, approximate plot readings (the figure prints no values): No Dialect 0.36; Static Dialect 0.32; Clipper Selection Policy 0.36 at feedback 0, falling to 0.30 at feedback 8 (figure gives no unit for error or feedback)
