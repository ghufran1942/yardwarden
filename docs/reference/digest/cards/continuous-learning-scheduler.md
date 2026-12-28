# continuous-learning-scheduler

Ekya thief scheduler, PickConfigs, micro-profiler. Locators: `sources/<ID>.md`.

## Components and flow
- S17-I04: Components on the edge server: Thief Scheduler (allocate resources, choose configurations, retraining & inference), Execution (retraining), Execution (inference), Micro-profiling (accuracy of configs, resource demands), Error Correction, Configuration Profiles store
- S17-I05: Flow: video jobs (one retraining job and one inference job per video stream 1..n) -> Thief Scheduler -> Execution (retraining) and Execution (inference)
- S17-I06: Flow: Execution (retraining) -> checkpointed models -> Execution (inference)
- S17-I07: Flow: Execution (retraining) -> observed accuracy -> Error Correction -> corrected profiles -> Configuration Profiles
- S17-I08: Flow: Micro-profiling -> retraining profiles -> Configuration Profiles -> performance profiles (retraining & inference) -> Thief Scheduler

## Thief scheduler
- S17-R21: The thief scheduler decouples resource allocation (R and I) and configuration selection (γ and λ)
- S17-D21: Δ: the quantum of resources stolen in each step, in multiples of δ; the step size for allocation used by the scheduler
- S17-R22: The thief scheduler starts with a fair allocation for all video streams, then iterates over all inference and retraining jobs of each stream and steals Δ of resources from each of the other jobs
- S17-R23: For inference jobs, among the configurations whose accuracy is ≥ a_MIN (minimum inference accuracy), PickConfigs picks the configuration with the highest accuracy that can keep up with the inference of the live video stream given the current allocation
- S17-R24: For retraining jobs, PickConfigs picks the configuration that maximizes the accuracy A_T(v,γ,λ,R,I) over the retraining window for each video v
- S17-R25: EstimateAccuracy aggregates the instantaneous accuracies over the retraining window for a given pair of inference configuration and retraining configuration
- S17-R26: EstimateAccuracy takes the accuracy and time to retrain at 100% of GPU from the micro-profiler and proportionately scales the GPU-time for the current allocation (temp_alloc[]) and training data size
- S17-X11: Configurations whose retraining durations exceed ‖T‖ (retraining window duration) with the current allocation are avoided
- S17-R27: Ekya keeps the new allocations only if the estimated average inference accuracy (accuracy_avg) over the retraining window improves on the accuracy from prior to stealing the resources
- S17-R28: The thief scheduler repeats the process till the accuracy stops increasing and until all the jobs have played the "thief"
- S17-R29: Algorithm 1 is invoked at the beginning of each retraining window, as well as on the completion of every training job during the window
- S17-C27: The final resource allocation from the thief scheduler is within Δ (allocation step size) of the optimal allocation
- S17-R30: Δ is picked empirically to be coarse yet accurate enough in practice, while being mindful of modern GPUs
- S17-X12: Algorithm 1 ensures that the total allocation is within the limit (second constraint in Eq 1)
- S17-X13: Resources are reallocated only when a retraining job completes; the gains from finer temporal granularity are marginal
- S17-R31: The micro-profiler gives the thief scheduler only the more promising configurations, so the list Γ used in Algorithm 1 is significantly smaller than the exhaustive set
- S17-R32: At the beginning of each retraining window T, profile for each video v and each configuration γ ∈ Γ the accuracy after retraining using γ and the corresponding time taken to retrain
- S17-I09: Thief Scheduler. Data: training (Γ) and inference (Λ) configurations. Result: GPU allocations R and I, chosen configurations (γ ∈ Γ, λ ∈ Λ) ∀v ∈ V
- S17-R33: all_jobs[] = Union of inference and training jobs of videos V
- S17-R34: best_alloc[] = fair_allocation(all_jobs)
- S17-R35: best_configs[], best_accuracy_avg = PickConfigs(best_alloc)
- S17-R36: for thief_job in all_jobs[]: for victim_job in all_jobs[]: if thief_job == victim_job then continue
- S17-R37: For each thief_job and victim_job pair: temp_alloc[] ← best_alloc[], then enter the loop while true (line 8)
- S17-R38: In each loop pass: temp_alloc[victim_job] −= Δ; temp_alloc[thief_job] += Δ; Δ = the increment of stealing
- S17-X14: if temp_alloc[victim_job] < 0 then break
- S17-R39: temp_configs[], accuracy_avg = PickConfigs(temp_alloc[])
- S17-R40: if accuracy_avg > best_accuracy_avg then best_alloc[] = temp_alloc[]; best_accuracy_avg = accuracy_avg; best_configs[] = temp_configs[]
- S17-R41: else (accuracy_avg not > best_accuracy_avg) break
- S17-R42: return best_alloc[], best_configs[]

## Micro-profiler
- S17-R43: Profiling gives performance estimates of a broad set of candidate configurations for the thief scheduler, not just of the single best configuration
- S17-X15: Ekya's profiling must share compute resource with all retraining and inference
- S17-X26: Resource demands of the configurations are deterministic
- S17-R44: Measure the GPU-time taken to retrain for each epoch in the current retraining window when 100% of the GPU is allocated to the retraining
- S17-R45: The measured GPU-time must be re-scaled for varying number of epochs, GPU allocations, and training data sizes in Algorithm 1
- S17-R46: For re-scaling number of epochs and training data sizes, linearly scale the GPU-time
- S17-R47: For re-scaling GPU allocations, use an offline computed profile of the model throughput for different resource allocations to account for sub-linear scaling
- S17-X27: The thief scheduler's decisions are not impacted by small errors in the estimations
- S17-D22: Micro-profiling: for each video, testing the retraining configurations on a small subset of the retraining data and only for a small number of epochs, well before models converge
- S17-C28: Micro-profiling training data sample = 5% − 10% ("say") of the training data in the retraining window
- S17-R48: Micro-profiling samples the training data by uniform random sampling, not weighted sampling, since it preserves all the data distributions and variations
- S17-C29: Micro-profiling early termination = 5 ("say") training epochs per configuration; full profiling needs few tens of epochs to converge
- S17-R49: After early termination on the sampled data, obtain the (validation) accuracy of each configuration at each epoch it was trained
- S17-R50: Fit the accuracy-epoch points to the non-linear curve model from [70] (Optimus) using a non-negative least squares solver [6] (scipy.optimize.nnls)
- S17-R51: Use the fitted model to extrapolate the accuracy that would be obtained by retraining with all the data for larger number of epochs
- S17-R52: Prune from micro-profiling, and hence from retraining, the configurations that have historically not been useful: those significantly distant from the configurations on the Pareto curve of the resource-accuracy profile
- S17-R53: To bootstrap pruning, all configurations are evaluated in the first window
- S17-C30: After every 2 windows, a fixed fraction of the worst performing configurations are dropped
- S17-X28: The first few retraining windows must explore a big space of configurations, but the search space size drops exponentially over time
- S17-R54: For both the micro-profiling and the retraining, labels are acquired using the golden model
- S17-R55: Subtract the data annotation delay from the retraining window and only pass the remaining time of the window to Algorithm 2

## PickConfigs (Algorithm 2)
- S17-X22: The optimization problem with all A_T(v,γ,λ,R,I) values known reduces to a multi-dimensional binary knapsack problem, which is NP-hard; getting all the A_T values is infeasible in practice
- S17-X29: The uncertainty of A_T(v,γ,λ,R,I) (inference accuracy of video v averaged over window T) resembles the multi-armed bandits (MAB) problem, but is more challenging: the cost of trials C_T(v,γ,λ) (GPU-time) varies significantly, and each reward A_T requires "ground truth" labels from the golden model, which can only be used judiciously on resource-scarce edges
- S17-I21: PickConfigs. Data: resource allocations in temp_alloc[], configurations (Γ and Λ), retraining window T, videos V. Result: chosen configs ∀v ∈ V, average accuracy over T
- S17-R67: chosen_accuracies[] ← {}; chosen_configs[] ← {}; for v in V[] do lines 3-12
- S17-R68: infer_config_pool[] = Λ.where(resource_cost < temp_alloc[v.inference_job] && accuracy ≥ a_MIN); Λ = set of inference configurations; a_MIN = minimum inference accuracy
- S17-R69: infer_config = max(infer_config_pool, key=accuracy)
- S17-R70: best_accuracy = 0; for train_config in Γ do accuracy = EstimateAccuracy(train_config, infer_config, temp_alloc[v.training_job], T); Γ = set of retraining configurations; T = retraining window
- S17-R71: if accuracy > best_accuracy then best_accuracy = accuracy; best_train_config = train_config
- S17-R72: chosen_accuracies[v] = best_accuracy; chosen_configs[v] = {infer_config, best_train_config}
- S17-R73: return chosen_configs[], mean(chosen_accuracies[])
