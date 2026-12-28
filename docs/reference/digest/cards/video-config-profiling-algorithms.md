# video-config-profiling-algorithms

Chameleon Algorithms 1-3, knob independence, profiling windows, camera groups. Locators: `sources/<ID>.md`.

## Knob independence
- S15-C63: Example knob values for knob independence: resolution (480p, 720p, 960p) and frame rate (1, 10, 30); the golden configuration in this case is (960p, 30).
- S15-R14: Independence in accuracy: in most cases the accuracy of configuration (480p, 30) relative to (960p, 30) is similar in value to the accuracy of (480p, 10) relative to (960p, 10), where pairs are (resolution, frame rate in fps).
- S15-C62: Resource-accuracy profiles by varying frame rate, points (F1 score, avg GPU time per frame in sec): Camera #1 (0.685, 0.017), (0.77, 0.034), (0.84, 0.07), (0.93, 0.175), (1.0, 0.35); Camera #2 (0.72, 0.017), (0.79, 0.034), (0.855, 0.068), (0.93, 0.173), (1.0, 0.345); Camera #3 (0.607, 0.017), (0.69, 0.033), (0.775, 0.066), (0.88, 0.166), (1.0, 0.33).
- S15-R15: A configuration's accuracy can be estimated by combining its per-knob accuracies, without running the expensive golden configuration.
- S15-R16: Relative ordering on resource demand is unaltered by the other knob: if the resource demand of (480p, 30) is less than that of (720p, 30), then the resource demand of (480p, 10) is less than (720p, 10).
- S15-R17: Configuration knobs have monotonic impact on cost: increasing the value of a knob while holding the other knobs fixed increases the resource demand of the configuration.
- S15-R18: The objective is to pick the cheapest configuration that meets the desired accuracy threshold.

## Profiling windows and Algorithm 1
- S15-D17: Leader: the video that is profiled at the start of a profiling window to find a set of good (top-k) configurations.
- S15-D18: Follower: a video similar to the leader, with which the leader's top-k set is shared.
- S15-R19: Both the leader and followers restrict their search to the top-k set when choosing configurations over time, until the start of the next profiling window, when a new top-k set is obtained from the leader.
- S15-C45: Example in the figure: one profiling window contains 4 segments ("segments 1 - 4"), with one leader and two followers.
- S15-D19: Profiling window: the interval at which Chameleon periodically profiles the video pipeline; it is split into w smaller segments.
- S15-D20: Segment: a contiguous set of frames spanning a T-second interval.
- S15-C23: Segment length default: T = 4 (seconds)
- S15-C24: Profiled part of a segment default: t = 1 (second)
- S15-R20: Re-profile the configuration space on only the first segment of the profiling window, and obtain from it a short ranked list of the top-k most promising configurations (the least expensive k configurations that meet the accuracy threshold).
- S15-R21: On the remaining segments of the profiling window, profile only the top-k configurations to find the best one.
- S15-R22: When profiling a configuration on a segment, do not evaluate every frame: profile the first t seconds and use the best configuration for the remaining T - t seconds.
- S15-F03: W_{i,l} = (S_{i,wl}, ..., S_{i,w(l+1)-1}); W_{i,l} = l-th profiling window of the i-th video, a list of w consecutive segments; S_{i,j} = j-th segment of the i-th video; w = number of segments per profiling window
- S15-I03: UpdateWindowT(W_{i,l}, C) -> Result; W_{i,l} = l-th profiling window of the i-th video, printed as consisting of w segments S_{i,wl}, ..., S_{i,wl+l-1}; C = set of all configs under consideration; Result = a map from each segment S_{i,j} in the profiling window to the chosen config ĉ_{i,j}
- S15-R23: Result ← ∅; C_l^promising ← Profile(S_{i,wl}, C, k); Result.add(ĉ_{i,wl}, C_l^promising[0]); C_l^promising = top-k promising configurations of window l; k = number of top configurations; ĉ_{i,wl} = chosen config of the first segment
- S15-R24: foreach j = wl + 1, ..., wl + w - 1 do: ĉ_{i,j} ← Profile(S_{i,j}, C_l^promising, 1)[0]; Result[s_{i,j}] ← ĉ_{i,j}; return Result; symbols as in Algorithm 1 lines 1-4: S_{i,j} = j-th segment of video i, C_l^promising = top-k promising configurations of window l, ĉ_{i,j} = chosen config
- S15-F04: Optional extension: sample from ∪_{l∈𝕎} C_l^promising to obtain the k configurations; 𝕎 = the set of profiling windows in the past (the past few); C_l^promising = top-k configurations of window l; not used in the paper's experiments
- S15-F05: Profiling cost per profiling window when videos are profiled separately = P · V; P = cost of profiling a video segment on the full configuration space C; V = number of videos in total
- S15-F06: Profiling cost per profiling window when videos show spatial similarity = P+p(V-1); P = cost of profiling a video segment on the full configuration space C; p ≪ P = cost of profiling only the top-k most promising configurations from a reference video (C^promising); V = number of videos in total

## Algorithm 2 and grouping
- S15-I04: UpdateWindowS(l, G, C) -> Result; l = profiling window index; G = a list of related video feeds; C = set of configs under consideration; Result = configuration ĉ_{i,j} for each segment S_{i,j}
- S15-R25: Result ← ∅; leader ← G[0]; Result.add(UpdateWindowT(W_{i,l}, C)); C_l^promising ← (returned by Profile in line 4); G = list of related video feeds, W_{i,l} = l-th window of video i, C = set of configs under consideration, C_l^promising = top-k promising configurations of window l
- S15-R26: foreach i ∈ G \ {leader} do Result.add(UpdateWindowT(W_{i,l}, C_l^promising)); return Result; G = list of related video feeds, leader = G[0], W_{i,l} = l-th window of video i, C_l^promising = leader's top-k promising configurations of window l
- S15-R27: Group video feeds by the correlation between configurations on the accuracy of their output on different feeds; the accuracy values are comparable across feeds since they are running the same pipeline.
- S15-R28: The grouping of video feeds is offline and done relatively infrequently.
- S15-C25: Grouping period: e.g., once every few hours
- S15-R29: Start with a randomly chosen configuration, profile all videos on it, then use the accuracy results to create an initial grouping with a simplified version of k-means: sort the accuracy values and bound the deviation from the minimum of a group.
- S15-R30: Repeat the process with another randomly chosen configuration to subdivide the groups created by the previous round, and so on.
- S15-R31: The greedy refinement stops when enough configurations have been tested or the groups become too small.
- S15-R49: The grouping algorithm could be augmented with information on camera specifications and object density; this is deferred to future work.
- S15-R56: Algorithm 1 reduces the profiling cost from once per video segment per video feed to once per profiling window per video feed; Algorithm 2 further reduces it to once per profiling window per video group.

## Algorithm 3 and implementation
- S15-F07: Exhaustive search size = O(n^m) configurations; m = number of knobs; n = number of values for each knob
- S15-F08: Independent-knob search size = O(mn); m = number of knobs; n = number of values for each knob
- S15-D21: Greedy hill climbing: a search where each knob is tuned while all other knobs are held fixed.
- S15-I05: Profile(S, C, k) -> AccurateConfigs; S = a segment; C = set of configs under consideration; k = # of top configs to output; output = a list of the top-k best configurations in descending order
- S15-R32: KnobValueToScore ← ∅; foreach Knob r do foreach v_r ∈ V_r do (profile one knob at a time); r = knob; V_r = set of values of knob r; v_r = one value of knob r; KnobValueToScore = map from knob value to F1 score
- S15-F09: c(v_r) ← (v_1*, ..., v_r, ..., v_n*); c(v_r) = configuration with knob r set to v_r and all other knobs set to their golden configuration (maximum) values; v_i* = golden value of knob i; n = number of knobs here (index of the last knob in the tuple), not the number of values for each knob as in §5.4 para 1
- S15-F10: c* ← (v_1*, ..., v_r*, ..., v_n*); c* = golden configuration; v_i* = golden (most expensive) value of knob i; n = number of knobs here (index of the last knob in the tuple), not the number of values for each knob as in §5.4 para 1
- S15-F11: f ← Eval_F1(S, c(v_r), c*); KnobValueToScore[v_r] ← f; f = F1 metric of c(v_r) compared against c*; S = segment; c(v_r) = configuration with knob r set to v_r; c* = golden configuration
- S15-F12: Eval_F1(S, c, c') = (1/|S|) · Σ_{s∈S} F1(s, c, c'); S = set of frames of the segment; |S| = number of frames; F1(s, c, c') = F1 score of configuration c with respect to configuration c' on frame s
- S15-F13: Final accuracy of configuration c = (v_1, ..., v_n) is ∏_r KnobValueToScore(v_r); v_r = value of knob r in c; KnobValueToScore(v_r) = F1 score of knob value v_r; n = number of knobs here (index of the last knob in the tuple), not the number of values for each knob as in §5.4 para 1
- S15-F14: AccurateConfigs ← {c ∈ C | ∏_r KnobValueToScore[v_r] ≥ α'}; C = set of configs under consideration; v_r = value of knob r in c; KnobValueToScore[v_r] = F1 score of v_r; α' = profiling accuracy threshold
- S15-R33: Sort AccurateConfigs by c's resource consumption; AccurateConfigs ← top k elements in AccurateConfigs; return AccurateConfigs (text: returns the cheapest k configurations whose accuracy is higher than α').
- S15-F15: α' = 0.5 + 0.5 · α (default); α' = threshold used by the profiler; α = the real threshold used in testing; a higher value is used to ensure the picked configuration yields an accuracy over α
- S15-R34: The cost of a configuration c for the sort in Algorithm 3 line 10 can be obtained from a one-time offline profiling, because c's resource consumption is stable regardless of the video frame it is run on.
- S15-R35: When profiling the full configuration space on a group leader at the start of a profiling window, compare c(v_r) against the golden configuration; this is done only once per profiling window per video group.
- S15-R36: For all remaining video segments, set all knobs other than r to lower default values (instead of golden values) in Algorithm 3 lines 5 and 6.
- S15-X07: The lower default values must not be too low: extreme settings may violate the independence assumption, e.g. a very small image size makes even relative comparisons difficult because no configuration detects any objects.
- S15-R37: Algorithm 3 must still compute and threshold the final accuracy of each configuration.
- S15-R38: For some knobs (e.g., frame rate, minimal area size), a lower value has no profiling cost because it can be extrapolated from higher values (e.g., simply ignore frames to evaluate a lower frame rate).
- S15-R39: Because knobs exhibit monotonic performance, the loop over knob values can stop when performance is good enough (or bad enough, depending on the search direction); the evaluation used "the former but not the latter optimization".
- S15-R40: Pipeline modules have to be designed to accept configuration changes (e.g., resolution) while executing: video modules constantly "listen" and prepare for any configuration updates.
- S15-C26: Loading a new NN model into memory when the configuration switches models: e.g., up to 1 second
- S15-R41: The implementation must either factor the model switching duration in its formulation or rely on pre-warming the memory with NN models.
- S15-R42: Use separate compute resources for profiling (separate from the compute used by the pipeline) to avoid disruptions to the live analytics.
