# raft-state-and-rpcs

Raft goals, state, AppendEntries, RequestVote, server rules, safety properties, state transitions. Locators: `sources/<ID>.md`.

## Project rule
- S1-X19: The project does not write its own voting or database copy software; it uses etcd for votes and Patroni for PostgreSQL.
- S1-X12: An automatic switch needs a majority of votes; with only two devices, neither can know if the other failed or if the network failed, and both could then become active and damage the data.

## Terms and goals
- S14-D01: Strong leader: log entries only flow from the leader to other servers.
- S14-R112: Large-scale systems that have a single cluster leader, such as GFS [7], HDFS [34], and RAMCloud [30], typically use a separate replicated state machine to manage leader election and store configuration information that must survive leader crashes; examples of replicated state machines include Chubby [2] and ZooKeeper [9].
- S14-D02: Replicated state machine: each server stores a log containing a series of commands, which its deterministic state machine executes in order, so each computes the same state and the same sequence of outputs.
- S14-I01: Request flow: client sends a command to the consensus module (1); the consensus module adds it to its log and communicates with the consensus modules on other servers (2); each server's state machine processes the log in log order (3); the output is returned to the client (4).
- S14-R01: Consensus algorithms for practical systems ensure safety (never returning an incorrect result) under all non-Byzantine conditions, including network delays, partitions, and packet loss, duplication, and reordering.
- S14-R02: Consensus algorithms for practical systems are fully functional (available) as long as any majority of the servers are operational and can communicate with each other and with clients.
- S14-C01: Typical cluster size = 5 servers; tolerates the failure of any 2 servers.
- S14-R03: Servers are assumed to fail by stopping; they may later recover from state on stable storage and rejoin the cluster.
- S14-X01: The consistency of the logs does not depend on timing: faulty clocks and extreme message delays can, at worst, cause availability problems.
- S14-R04: In the common case, a command can complete as soon as a majority of the cluster has responded to a single round of remote procedure calls; a minority of slow servers need not impact overall system performance.
- S14-D03: Single-decree Paxos: a protocol capable of reaching agreement on a single decision, such as a single replicated log entry.
- S14-D04: multi-Paxos: multiple instances of single-decree Paxos combined to facilitate a series of decisions such as a log.
- S14-R113: If a series of decisions must be made, it is simpler and faster to first elect a leader, then have the leader coordinate the decisions.
- S14-R85: Design goal: Raft must provide a complete and practical foundation for system building, so that it significantly reduces the amount of design work required of developers.
- S14-R86: Design goal: Raft must be safe under all conditions and available under typical operating conditions.
- S14-R87: Design goal: Raft must be efficient for common operations.
- S14-R88: Design goal (stated as the most important): understandability; it must be possible for a large audience to understand the algorithm comfortably.
- S14-R89: Design goal: it must be possible to develop intuitions about the algorithm, so that system builders can make the extensions that are inevitable in real-world implementations.
- S14-X02: Logs are not allowed to have holes.
- S14-R05: The leader accepts log entries from clients, replicates them on other servers, and tells servers when it is safe to apply log entries to their state machines.
- S14-R06: When a leader fails or becomes disconnected from the other servers, a new leader is elected.

## Overview of parts
- S14-R114: Leader election: a new leader must be chosen when an existing leader fails (Section 5.2).
- S14-R115: Log replication: the leader must accept log entries from clients and replicate them across the cluster, forcing the other logs to agree with its own (Section 5.3).

## State and RPCs (Figure 2)
- S14-R07: Persistent state on all servers (currentTerm, votedFor, log[]) is updated on stable storage before responding to RPCs.
- S14-I02: currentTerm: latest term server has seen (initialized to 0 on first boot, increases monotonically); persistent, all servers.
- S14-I03: votedFor: candidateId that received vote in current term (or null if none); persistent, all servers.
- S14-I04: log[]: log entries; each entry contains command for state machine, and term when entry was received by leader (first index is 1); persistent, all servers.
- S14-I05: commitIndex: index of highest log entry known to be committed (initialized to 0, increases monotonically); volatile, all servers.
- S14-I06: lastApplied: index of highest log entry applied to state machine (initialized to 0, increases monotonically); volatile, all servers.
- S14-I07: nextIndex[]: for each server, index of the next log entry to send to that server (initialized to leader last log index + 1); volatile, leaders, reinitialized after election.
- S14-I08: matchIndex[]: for each server, index of highest log entry known to be replicated on server (initialized to 0, increases monotonically); volatile, leaders, reinitialized after election.
- S14-I09: AppendEntries RPC: invoked by leader to replicate log entries (§5.3); also used as heartbeat (§5.2).
- S14-I10: AppendEntries argument term: leader's term.
- S14-I11: AppendEntries argument leaderId: so follower can redirect clients.
- S14-I12: AppendEntries argument prevLogIndex: index of log entry immediately preceding new ones.
- S14-I13: AppendEntries argument prevLogTerm: term of prevLogIndex entry.
- S14-I14: AppendEntries argument entries[]: log entries to store (empty for heartbeat; may send more than one for efficiency).
- S14-I15: AppendEntries argument leaderCommit: leader's commitIndex.
- S14-I16: AppendEntries result term: currentTerm, for leader to update itself.
- S14-I17: AppendEntries result success: true if follower contained entry matching prevLogIndex and prevLogTerm.
- S14-R08: AppendEntries receiver step 1: Reply false if term < currentTerm (§5.1); term = leader's term in the request, currentTerm = receiver's latest term.
- S14-R09: AppendEntries receiver step 2: Reply false if log doesn't contain an entry at prevLogIndex whose term matches prevLogTerm (§5.3).
- S14-R10: AppendEntries receiver step 3: If an existing entry conflicts with a new one (same index but different terms), delete the existing entry and all that follow it (§5.3).
- S14-R11: AppendEntries receiver step 4: Append any new entries not already in the log.
- S14-F01: AppendEntries receiver step 5: If leaderCommit > commitIndex, set commitIndex = min(leaderCommit, index of last new entry); leaderCommit = leader's commitIndex in the request, commitIndex = receiver's index of highest log entry known to be committed.
- S14-I18: RequestVote RPC: invoked by candidates to gather votes (§5.2).
- S14-I19: RequestVote argument term: candidate's term.
- S14-I20: RequestVote argument candidateId: candidate requesting vote.
- S14-I21: RequestVote argument lastLogIndex: index of candidate's last log entry (§5.4).
- S14-I22: RequestVote argument lastLogTerm: term of candidate's last log entry (§5.4).
- S14-I23: RequestVote result term: currentTerm, for candidate to update itself.
- S14-I24: RequestVote result voteGranted: true means candidate received vote.
- S14-R12: RequestVote receiver step 1: Reply false if term < currentTerm (§5.1); term = candidate's term in the request, currentTerm = receiver's latest term.
- S14-R13: RequestVote receiver step 2: If votedFor is null or candidateId, and candidate's log is at least as up-to-date as receiver's log, grant vote (§5.2, §5.4).
- S14-R14: All servers: If commitIndex > lastApplied: increment lastApplied, apply log[lastApplied] to state machine (§5.3).
- S14-R15: All servers: If RPC request or response contains term T > currentTerm: set currentTerm = T, convert to follower (§5.1).
- S14-R16: Followers: Respond to RPCs from candidates and leaders.
- S14-R17: Followers: If election timeout elapses without receiving AppendEntries RPC from current leader or granting vote to candidate: convert to candidate.
- S14-R18: Candidates: On conversion to candidate, start election: increment currentTerm; vote for self; reset election timer; send RequestVote RPCs to all other servers.
- S14-R19: Candidates: If votes received from majority of servers: become leader.
- S14-R20: Candidates: If AppendEntries RPC received from new leader: convert to follower.
- S14-R21: Candidates: If election timeout elapses: start new election.
- S14-R22: Leaders: Upon election: send initial empty AppendEntries RPCs (heartbeat) to each server; repeat during idle periods to prevent election timeouts (§5.2).
- S14-R23: Leaders: If command received from client: append entry to local log, respond after entry applied to state machine (§5.3).
- S14-R24: Leaders: If last log index ≥ nextIndex for a follower: send AppendEntries RPC with log entries starting at nextIndex.
- S14-R25: Leaders: If AppendEntries is successful: update nextIndex and matchIndex for follower (§5.3).
- S14-R26: Leaders: If AppendEntries fails because of log inconsistency: decrement nextIndex and retry (§5.3).
- S14-F02: Leaders: If there exists an N such that N > commitIndex, a majority of matchIndex[i] ≥ N, and log[N].term == currentTerm: set commitIndex = N (§5.3, §5.4); N = log index, matchIndex[i] = highest log entry index known to be replicated on server i, log[N].term = term of the entry at index N.
- S14-X03: Figure 2 excludes membership changes and log compaction.
- S14-R90: "The server behavior in the upper-left box is described as a set of rules that trigger independently and repeatedly."

## Safety properties and transitions
- S14-X04: Election Safety: at most one leader can be elected in a given term. §5.2
- S14-X05: Leader Append-Only: a leader never overwrites or deletes entries in its log; it only appends new entries. §5.3
- S14-X06: Log Matching: if two logs contain an entry with the same index and term, then the logs are identical in all entries up through the given index. §5.3
- S14-X07: Leader Completeness: if a log entry is committed in a given term, then that entry will be present in the logs of the leaders for all higher-numbered terms. §5.4
- S14-X08: State Machine Safety: if a server has applied a log entry at a given index to its state machine, no other server will ever apply a different log entry for the same index. §5.4.3
- S14-R116: Raft guarantees that each of the Figure 3 properties (Election Safety, Leader Append-Only, Log Matching, Leader Completeness, State Machine Safety) is true at all times.
- S14-I25: State transition: starts up -> Follower.
- S14-I26: State transition: Follower -> Candidate: times out, starts election.
- S14-I27: State transition: Candidate -> Candidate: times out, new election.
- S14-I28: State transition: Candidate -> Leader: receives votes from majority of servers.
- S14-I29: State transition: Candidate -> Follower: discovers current leader or new term.
- S14-I30: State transition: Leader -> Follower: discovers server with higher term.
