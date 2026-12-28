# raft-membership-changes

Raft joint consensus, non-voting members, removed servers. Locators: `sources/<ID>.md`.

## Project settings
- S1-C29: etcd rule: a cluster of 2 permits no failures, and a cluster of 3 permits 1.
- S1-C30: Each device sends a signal to the cluster every second.
- S1-C31: After 5 seconds with no signal, the cluster marks the device as failed; the user can change this time.
- S1-C35: Setting "Time before a switch": 3 to 60 seconds; default 5 seconds.
- S1-D04: Witness: the witness only votes; it can be a small computer, or a NAS that can run containers.

## Configuration changes
- S14-D14: Cluster configuration: the set of servers participating in the consensus algorithm.
- S14-X20: There must be no point during the configuration transition where it is possible for two leaders to be elected for the same term.
- S14-X21: Any approach where servers switch directly from the old configuration to the new configuration is unsafe.
- S14-I56: Unsafe direct switch example: the cluster grows from three servers (Servers 1 to 3, C_old) to five (Servers 1 to 5, C_new); at the marked point Servers 1 and 2 use C_old and Servers 3, 4 and 5 use C_new, so two different leaders can be elected for the same term, one with a majority of C_old and another with a majority of C_new.
- S14-R66: Configuration changes must use a two-phase approach: the cluster first switches to joint consensus; once the joint consensus has been committed, the system then transitions to the new configuration.
- S14-D15: Joint consensus (C_old,new): a transitional configuration that combines both the old (C_old) and new (C_new) configurations.
- S14-R67: Joint consensus: log entries are replicated to all servers in both configurations.
- S14-R68: Joint consensus: any server from either configuration may serve as leader.
- S14-R69: Joint consensus: agreement (for elections and entry commitment) requires separate majorities from both the old and new configurations.
- S14-R70: Joint consensus allows the cluster to continue servicing client requests throughout the configuration change.
- S14-I44: Cluster configurations are stored and communicated using special entries in the replicated log.
- S14-R71: When the leader receives a request to change the configuration from C_old to C_new, it stores the configuration for joint consensus (C_old,new) as a log entry and replicates that entry.
- S14-R72: A server always uses the latest configuration in its log, regardless of whether the entry is committed.
- S14-R73: The leader uses the rules of C_old,new to determine when the log entry for C_old,new is committed.
- S14-R74: If the leader crashes, a new leader may be chosen under either C_old or C_old,new, depending on whether the winning candidate has received C_old,new.
- S14-X22: C_new cannot make unilateral decisions before C_old,new is committed; once C_old,new has been committed, neither C_old nor C_new can make decisions without approval of the other.
- S14-X27: Once C_old,new has been committed, the Leader Completeness Property ensures that only servers with the C_old,new log entry can be elected as leader.
- S14-R75: After C_old,new is committed, the leader creates a log entry describing C_new and replicates it to the cluster; this configuration takes effect on each server as soon as it is seen.
- S14-R76: When the new configuration has been committed under the rules of C_new, the old configuration is irrelevant and servers not in the new configuration can be shut down.
- S14-X23: There is no time when C_old and C_new can both make unilateral decisions.
- S14-I54: Configuration change timeline, as drawn: C_old can make decisions alone until the point where the C_old,new entry is committed.
- S14-I55: Configuration change timeline, as drawn: C_new can make decisions alone from the point where the C_new entry is created (start of the dashed C_new line), which is before the point "C_new entry committed".
- S14-R77: Before the configuration change, new servers join the cluster as non-voting members until they have caught up with the rest of the cluster; then the reconfiguration can proceed.
- S14-D16: Non-voting member: a server to which the leader replicates log entries but which is not considered for majorities.
- S14-R78: A leader that is not part of the new configuration steps down (returns to follower state) once it has committed the C_new log entry.
- S14-R79: While it is committing C_new, a leader that is not part of the new configuration replicates log entries but does not count itself in majorities.
- S14-R100: When the leader is not part of the new configuration, the leader transition occurs when C_new is committed, because this is the first point when the new configuration can operate independently (it will always be possible to choose a leader from C_new).
- S14-R101: Before C_new is committed, it may be the case that only a server from C_old can be elected leader.
- S14-R102: Failure case, removed servers (those not in C_new): they do not receive heartbeats, so they time out, start new elections and send RequestVote RPCs with new term numbers, which causes the current leader to revert to follower state; a new leader will eventually be elected, but the removed servers time out again and the process repeats, resulting in poor availability.
- S14-R80: Servers disregard RequestVote RPCs when they believe a current leader exists: if a server receives a RequestVote RPC within the minimum election timeout of hearing from a current leader, it does not update its term or grant its vote.
- S14-R81: Each server waits at least a minimum election timeout before starting an election.
- S14-R103: If a leader is able to get heartbeats to its cluster, then it will not be deposed by larger term numbers (the effect of disregarding RequestVote RPCs within the minimum election timeout).
- S14-X24: Client interaction (finding the cluster leader, linearizable semantics) and log compaction (snapshotting) are omitted from this paper; the material is in the extended version [29], http://ramcloud.stanford.edu/raft.pdf.
