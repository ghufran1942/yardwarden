# gpu-scheduling

Nexus squishy bin packing: saturate and residual loads, merge rules, NP-hardness. Locators: `sources/<ID>.md`.

## Problem and example
- S16-D08: Squishy bin packing: the version of bin packed scheduling in which the processing cost of an input varies with the size of the batch within which that input is processed, and the latency of execution also depends on the batch size.
- S16-D09: Complex query scheduling: partitioning a whole-query latency SLO across the DNN invocations that comprise the query so that each latency split allows efficient batched execution of the related DNN invocation.
- S16-R12: The runtime dispatch engine has to determine what requests are batched and what requests are dropped during periods of bursty arrival.
- S16-D10: Batching profile: the batch execution latency and throughput of a model at different batch sizes.
- S16-C20: Example latency SLOs for tasks invoking models A, B, and C are 200ms, 250ms, and 250ms, respectively.
- S16-R13: To maximize GPU efficiency, choose the largest possible batch size while still meeting the latency SLO.
- S16-X04: When a GPU serves one task type, the batch execution cost for that task type cannot exceed half of the task's latency SLO, because a task that missed being scheduled with a batch is executed as part of the next batch and its latency is twice the batch execution cost.
- S16-F03: GPUs for Model A = r_A/160; GPUs for Model B = r_B/128; GPUs for Model C = r_C/128; r_A, r_B, r_C = observed request rates (reqs/sec) of models A, B, C; 160 and 128 = maximum single-GPU throughput (reqs/sec) at batch size 16
- S16-I04: Saturate workload: Model A runs back-to-back batches of 16 at 100 ms each, worst case 200 ms; Models B and C run back-to-back batches of 16 at 125 ms each, worst case 250 ms.
- S16-I05: Residual workload: duty cycle 125 ms; Model A batch 8 takes 75 ms and ends at 200 ms; Model B batch 4 fits in the remaining slack of the duty cycle; Model C batch 4 takes 60 ms and does not fit.
- S16-D11: Duty cycle: the time period over which a GPU cycles through batches of the different types of models assigned to it, in a round-robin manner.
- S16-R14: When each model requires less than a GPU, the scheduler needs to consolidate multiple types of DNN tasks onto the same GPU to optimize resource utilization.
- S16-F04: worst-case latency = duty cycle + batch execution cost for that task type; applies when multiple models share a GPU
- S16-C21: Residual example rates: Model A 64 reqs/sec, Model B 32 reqs/sec, Model C 32 reqs/sec; Model A runs in batches of 8 in a duty cycle of 125ms with batch execution cost 75ms and worst-case execution delay 200ms.
- S16-C22: Residual example result: 4 model B tasks cost 50ms and worst-case latency is 175ms (= 125 + 50), lower than its latency SLO 250ms; 4 model C tasks cost 60ms and cannot be scheduled inside the duty cycle; Model B, but not Model C, can be co-located with Model A.
- S16-X05: A valid schedule is subject to capacity constraints associated with the GPU's compute and/or memory capabilities and also to latency constraints.
- S16-X14: The batch size associated with a model execution is not only a function of the request rate but also of the duty cycle in which the batch is embedded.

## Session model and saturated loads
- S16-I11: S_i: Session i.
- S16-I12: M_{k_i}: DNN model k_i for session S_i.
- S16-I13: L_i: Latency constraint for session S_i.
- S16-I14: R_i: Request rate for session S_i.
- S16-I15: ℓ_{k_i}(b): Execution cost for M_{k_i} and batch size b.
- S16-D19: Session: the requests for a given model and latency SLO, possibly from different users and different applications.
- S16-I16: Scheduler inputs: sessions S_i, each with a model M_{k_i}, a latency constraint L_i and a request rate R_i; and the batching profiles of the models.
- S16-X08: Assumption: throughput is non-decreasing with batch size b.
- S16-R39: The scheduler allocates one or more sessions to each GPU and specifies their target batch sizes.
- S16-R40: Each GPU node n cycles through the sessions allocated to it, executes invocations of each model in batched mode, and completes one entire cycle of batched executions within a duty cycle of d_n.
- S16-R41: For sessions that have a sufficient number of user requests, one or more GPU nodes are allocated to a single session; the residual workload (after allocating an integral number of GPUs) is bin packed with the remaining smaller sessions.
- S16-F07: worst case latency = 2ℓ_{k_i}(b); ℓ_{k_i}(b) = latency of executing b invocations of model M_{k_i}; b = batch size; session S_i alone on a GPU
- S16-F08: B_i = maximum value for b that meets the constraint 2ℓ_{k_i}(b) ≤ L_i; b = batch size; ℓ_{k_i}(b) = latency of executing b invocations of model M_{k_i}; L_i = latency constraint of session S_i
- S16-F09: T_i = B_i/ℓ_{k_i}(B_i); T_i = maximal throughput for session S_i on a single GPU; B_i = maximum batch size of S_i; ℓ_{k_i}(B_i) = latency of executing B_i invocations of model M_{k_i}
- S16-F10: n = ⌊R_i/T_i⌋; n = number of GPU nodes allocated to execute just S_i requests; R_i = request rate of session S_i; T_i = maximal throughput for S_i on a single GPU; n = 0 for sessions that don't have sufficient requests to utilize an entire GPU
- S16-D20: Residual load: a workload where none of the models have sufficient load to need an entire GPU.

## Integer program
- S16-I17: g_j ∈ {0, 1}: Whether GPU j is in use.
- S16-I18: s_ij ∈ {0, 1}: Whether session i is assigned to GPU j.
- S16-I19: b_ij ∈ R_{≥0}: Batch size of session i on GPU j.
- S16-F11: minimize ∑_j g_j; g_j ∈ {0, 1} = whether GPU j is in use
- S16-F12: s_ij = 1 → g_j = 1, ∀j; s_ij = whether session i is assigned to GPU j; g_j = whether GPU j is in use; sessions can only be assigned to GPUs that are in use
- S16-F13: ∑_j s_ij = 1, ∀i; s_ij = whether session i is assigned to GPU j; each session can only be assigned to one GPU
- S16-F14: s_ij = 0 → b_ij = 0, ∀i, j; s_ij = whether session i is assigned to GPU j; b_ij = batch size of session i on GPU j
- S16-F15: s_ij = 1 → b_ij ≥ 1, ∀i, j; s_ij = whether session i is assigned to GPU j; b_ij = batch size of session i on GPU j
- S16-F16: d_j = ∑_{i:t_ij=1} ℓ_{k_i}(b_ij), ∀j; d_j = length of the duty cycle of GPU j; ℓ_{k_i}(b_ij) = latency of executing b_ij invocations of model M_{k_i}; b_ij = batch size of session i on GPU j; t_ij is printed in the source and not defined there
- S16-F17: d_j + ℓ_{k_i}(b_ij) ≤ L_i, ∀i, j (s_ij = 1); d_j = duty cycle of GPU j; ℓ_{k_i}(b_ij) = latency of executing b_ij invocations of model M_{k_i}; b_ij = batch size of session i on GPU j; L_i = latency constraint of session S_i; s_ij = whether session i is assigned to GPU j
- S16-F18: b_ij ≥ r_i d_j, ∀i, j (s_ij = 1); b_ij = batch size of session i on GPU j; r_i = request rate of the residual load of session i; d_j = duty cycle of GPU j; s_ij = whether session i is assigned to GPU j; scheduled rate meets the request rate requirement
- S16-C34: Solving the integer program with CPLEX for the minimum number of GPUs for 25 sessions takes several hours, even though the upper bound, determined via a greedy algorithm, is 8 GPUs.
- S16-R42: Use the greedy scheduling algorithm for residual loads, because the optimization problem is strongly NP-hard.

## Greedy algorithm
- S16-F19: SquishyBinPacking(Sessions): nodes, residue_loads ← ScheduleSaturate(Sessions); nodes ← nodes ⊕ ScheduleResidule(residue_loads); return nodes; ⊕ = append (operator not defined in the source)
- S16-F20: ScheduleSaturate(Sessions): nodes, residue_loads ← [], []; for S_i = ⟨M_{k_i}, L_i, R_i⟩ in Sessions do: { B_i ← argmax_b(2ℓ_{k_i}(b) ≤ L_i); T_i ← B_i/ℓ_{k_i}(B_i); let R_i = n · T_i + r_i; nodes ← nodes ⊕ n GPU nodes for M_{k_i} with batch B_i; residue_loads ← residue_loads ⊕ ⟨M_{k_i}, L_i, r_i⟩ }; return nodes, residue_loads; braces mark the loop body (lines 6-10), shown by indentation in the source; M_{k_i} = model, L_i = latency constraint, R_i = request rate of session S_i; ℓ_{k_i}(b) = latency of b invocations; T_i = maximal single-GPU throughput; r_i = residual request rate; n = number of whole GPU nodes
- S16-F21: ScheduleResidue(residue_loads), part 1: for ⟨M_{k_i}, L_i, r_i⟩ in residue_loads do: b_i ← argmax_b(ℓ_{k_i}(b) + b/r_i ≤ L_i); d_i ← b_i/r_i; occ_i ← ℓ_{k_i}(b_i)/d_i; M_{k_i} = model; L_i = latency constraint; r_i = residual request rate; ℓ_{k_i}(b) = latency of b invocations; b_i = batch size; d_i = duty cycle; occ_i = occupancy
- S16-F22: ScheduleResidue(residue_loads), part 2: sort residue_loads by occ_i in descending order; nodes ← []; for ⟨M_{k_i}, L_i, r_i, b_i, d_i, occ_i⟩ in residue_loads do: { max_occ ← 0; max_node ← NULL; for n = ⟨b, d, occ⟩ in nodes do: { n′ ← MergeNodes(n, ⟨b_i, d_i, occ_i⟩); if n′ ≠ NULL and n′.occ > max_occ then { max_occ ← n′.occ; max_node ← n′ } }; if max_node ≠ NULL then replace max_node for its original node in nodes; else nodes ← nodes ⊕ ⟨b_i, d_i, occ_i⟩ }; return nodes; b, d, occ = batch size, duty cycle, occupancy of node n; other symbols as in lines 12-15: M_{k_i} = model, L_i = latency constraint, r_i = residual request rate
- S16-X09: The merging process only reduces the duty cycle of the combined allocation, so that it does not violate the latency SLOs.
- S16-R43: The algorithm considers sessions in decreasing order of associated work and merges them into existing duty cycles that have the highest allocations (best-fit decreasing).
- S16-F23: d = b/r_i; d = duty cycle for gathering b inputs; b = batch size; r_i = request rate of the residual load
- S16-F24: d + ℓ_{k_i}(b) = b/r_i + ℓ_{k_i}(b) ≤ L_i; d = duty cycle; ℓ_{k_i}(b) = latency of executing b invocations of model M_{k_i}; b = batch size; r_i = request rate of the residual load; L_i = latency constraint of session S_i
- S16-R44: For session S_i choose the maximum batch size b_i that satisfies eq.2; the corresponding duty cycle d_i is also at its maximal value.
- S16-D21: Occupancy (occ): the fraction of the duty cycle d_i occupied by S_i's residual load invocations.
- S16-F25: occ_i(b_i) = ℓ_{k_i}(b_i)/d_i; occ_i = occupancy; ℓ_{k_i}(b_i) = latency of executing b_i invocations of model M_{k_i}; b_i = batch size; d_i = duty cycle
- S16-R45: To merge two nodes, use the smaller duty cycle as new duty cycle for both nodes, update the batch size accordingly and re-estimate the batch latency; if the sum of latencies doesn't exceed the new duty cycle, the two nodes can be merged.
- S16-F26: d = min(d_1, d_2); d = new duty cycle of the combined node; d_1, d_2 = duty cycles of the two nodes that hold sessions S_1 and S_2
- S16-F27: b_1′ = d · r_1 ≤ b_1 (with d = d_2, without loss of generality); b_1′ = new batch size for S_1; d = new duty cycle; r_1 = request rate of S_1; b_1 = former batch size of S_1
- S16-F28: d + ℓ_{k_1}(b_1′) ≤ d_1 + ℓ_{k_1}(b_1) ≤ L_i; d = new duty cycle; ℓ_{k_1}(b) = latency of b invocations of the model of S_1; b_1′, b_1 = new and former batch sizes of S_1; d_1 = former duty cycle; L_i = latency constraint (printed as L_i for session S_1)
- S16-F29: merge condition: ℓ_{k_1}(b_1′) + ℓ_{k_2}(b_2) ≤ d and memory capacity permits; ℓ_{k_1}, ℓ_{k_2} = execution latency of the models of S_1 and S_2; b_1′ = new batch size of S_1; b_2 = batch size of S_2; d = new duty cycle
- S16-R46: The merge principle for two sessions generalizes to nodes containing multiple sessions.
- S16-X10: The algorithm does not assume the linear relationship of eq.1; it only assumes that the latency per input, ℓ(b)/b, is non-decreasing with batch size b (ℓ(b) = latency of a batch of size b).
- S16-R47: The algorithm is incremental across epochs, thus minimizing the movement of models across nodes.
- S16-R48: If the overall workload decreases, the scheduler attempts to move sessions from the least utilized backends to other backends.
- S16-R49: If a backend no longer executes any session, the scheduler releases the backend.
- S16-R50: If workload increases such that a backend becomes overloaded, evict the cheapest sessions on this backend until it is no longer overloaded and perform bin packing again to relocate these evicted sessions.

## Appendix: NP-completeness
- S16-D27: Fixed-rate GPU Scheduling Problem (FGSP): given models M_i, 1 ≤ i ≤ n, with corresponding latencies L_i, latency bounds B_i and GPU count C, partition the models into C sets so that in each set S, D + L_i ≤ B_i, ∀i ∈ S, where D = ∑_{i∈S} L_i is the duty cycle for the set.
- S16-F33: D + L_i ≤ B_i, ∀i ∈ S, where D = ∑_{i∈S} L_i; D = duty cycle for set S; S = set of models on one GPU; L_i = latency of model M_i; B_i = latency bound of model M_i
- S16-D28: Theorem 1: FGSP is strongly NP-complete (by reduction from 3-PARTITION).
- S16-D32: 3-PARTITION: given a bound B and 3n numbers a_i, partition the a_i into triples such that the sum of each triple is B.
- S16-F34: L_i = 2B + a_i, B_i = 9B + a_i, ∀1 ≤ i ≤ 3n, C = n; B = bound of the 3-PARTITION instance; a_i = its 3n numbers with B/4 ≤ a_1, a_2 ..., a_3n ≤ B/2 and ∑_{1≤i≤3n} a_i = nB; L_i = latency, B_i = latency bound of model i; C = GPU count
- S16-F35: 3-PARTITION solution → FGSP solution: D + L_i ≤ 9B + a_i since D = 7B and L_i = 2B + a_i. FGSP solution → 3-PARTITION solution: every set can have at most 3 models because otherwise the duty cycle D would exceed 8B and D + L_i ≤ B_i would be violated, since D + L_i > 10B but B_i < 10B; with 3n models and C = n sets every set must have exactly 3 models; D + 2B + a_i ≤ 9B + a_i or D ≤ 7B; so the sum of the L_i in every triple is at most 7B and the sum of the a_i is at most B; since the sum of all n triples is nB, the sum of each triple is exactly B; D = ∑_{i∈S} L_i = duty cycle of set S; L_i = 2B + a_i = latency and B_i = 9B + a_i = latency bound of model i; B = bound and a_i = numbers of the 3-PARTITION instance; n = number of triples; C = GPU count
