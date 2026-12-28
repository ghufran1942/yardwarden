# raft-safety-and-timing

Raft election restriction, commit rule for old terms, timing, performance, proofs. Locators: `sources/<ID>.md`.

## Safety
- S14-R105: In any leader-based consensus algorithm, the leader must eventually store all of the committed log entries.
- S14-R57: All the committed entries from previous terms are present on each new leader from the moment of its election, without the need to transfer those entries to the leader.
- S14-X14: Log entries only flow in one direction, from leaders to followers, and leaders never overwrite existing entries in their logs.
- S14-X15: The voting process prevents a candidate from winning an election unless its log contains all committed entries.
- S14-R106: A candidate must contact a majority of the cluster in order to be elected, which means that every committed entry must be present in at least one of those servers.
- S14-R58: The RequestVote RPC includes information about the candidate's log, and the voter denies its vote if its own log is more up-to-date than that of the candidate.
- S14-D12: Up-to-date: determined by comparing the index and term of the last entries in the logs; if the last entries have different terms, the log with the later term is more up-to-date; if the logs end with the same term, whichever log is longer is more up-to-date.
- S14-R59: If a leader crashes before committing an entry, future leaders will attempt to finish replicating the entry.
- S14-X16: A leader cannot immediately conclude that an entry from a previous term is committed once it is stored on a majority of servers.
- S14-X17: Raft never commits log entries from previous terms by counting replicas; only log entries from the leader's current term are committed by counting replicas.
- S14-R60: Once an entry from the current term has been committed by counting replicas, then all prior entries are committed indirectly because of the Log Matching Property.
- S14-R97: There are some situations where a leader could safely conclude that an older log entry is committed (for example, if that entry is stored on every server), but Raft takes a more conservative approach for simplicity.
- S14-R61: Log entries retain their original term numbers when a leader replicates entries from previous terms.
- S14-R107: In other consensus algorithms (not Raft), if a new leader re-replicates entries from prior "terms," it must do so with its new "term number."
- S14-R108: Other algorithms (not Raft) must send redundant log entries to renumber them before they can be committed; new leaders in Raft send fewer log entries from previous terms.
- S14-I40: Old-term commit case, start (logs as terms from index 1): (a) S1 is leader, S1=1,2; S2=1,2; S3=1; S4=1; S5=1. (b) S1 crashes, S5 is elected leader for term 3 with votes from S3, S4 and itself; S5=1,3, others unchanged.
- S14-I41: Old-term commit case (c): S5 crashes, S1 restarts, is elected leader and continues replication; S1=1,2,4; S2=1,2; S3=1,2; S4=1; S5=1,3; the entry from term 2 is on a majority but is not committed.
- S14-I42: Old-term commit case (d): S1 crashes, S5 could be elected leader with votes from S2, S3 and S4 and overwrite the entry; S1 to S5 = 1,3.
- S14-I43: Old-term commit case (e): S1 replicates an entry from its current term on a majority before crashing; S1=1,2,4; S2=1,2,4; S3=1,2,4; S4=1; S5=1,3; the entry is committed, all preceding entries are committed, and S5 cannot win an election.
- S14-R109: If S1 (leader for term T) commits a new log entry from its term, and S5 is elected leader for a later term U, then there must be at least one server (S3) that accepted the log entry and also voted for S5.
- S14-R110: Leader Completeness proof by contradiction, "must" statements; T = term whose leader (leader_T) commits a log entry from its term, U = smallest term > T whose leader (leader_U) does not store the entry, voter = a server that both accepted the entry from leader_T and voted for leader_U: (1) the committed entry must have been absent from leader_U's log at the time of its election; (3) the voter must have accepted the committed entry from leader_T before voting for leader_U; (5) leader_U's log must have been as up-to-date as the voter's; (6) if the voter and leader_U shared the same last log term, then leader_U's log must have been at least as long as the voter's; (7) otherwise, leader_U's last log term must have been larger than the voter's, the earlier leader that created leader_U's last log entry must have contained the committed entry in its log (by assumption), and by the Log Matching Property leader_U's log must also contain the committed entry.
- S14-X18: Followers only remove entries if they conflict with the leader.
- S14-R117: The leaders of all terms greater than T must contain all entries from term T that are committed in term T; T = the term whose leader commits the log entry.
- S14-R118: The Log Matching Property guarantees that future leaders will also contain entries that are committed indirectly, "such as index 2 in Figure 8(d)".
- S14-R62: If a follower or candidate crashes, RequestVote and AppendEntries RPCs sent to it fail, and Raft handles these failures by retrying indefinitely.
- S14-R63: Raft RPCs are idempotent: a server that crashes after completing an RPC but before responding receives the same RPC again after it restarts, and this causes no harm.
- S14-R64: If a follower receives an AppendEntries request that includes log entries already present in its log, it ignores those entries in the new request.

## Timing and availability
- S14-X19: Safety must not depend on timing: the system must not produce incorrect results just because some event happens more quickly or slowly than expected.
- S14-D13: Availability: the ability of the system to respond to clients in a timely manner.
- S14-R98: Availability must inevitably depend on timing.
- S14-R99: If message exchanges take longer than the typical time between server crashes, candidates will not stay up long enough to win an election; without a steady leader, Raft cannot make progress.
- S14-F03: broadcastTime ≪ electionTimeout ≪ MTBF; broadcastTime = average time it takes a server to send RPCs in parallel to every server in the cluster and receive their responses; electionTimeout = election timeout described in Section 5.2; MTBF = average time between failures for a single server.
- S14-C03: Broadcast time = should be an order of magnitude less than the election timeout.
- S14-C04: Election timeout = should be a few orders of magnitude less than MTBF (average time between failures for a single server).
- S14-R65: When the leader crashes, the system will be unavailable for roughly the election timeout.
- S14-R111: The broadcast time and MTBF are properties of the underlying system, while the election timeout is something we must choose.
- S14-C05: Broadcast time range = 0.5ms to 20ms, depending on storage technology.
- S14-C06: Election timeout likely range = somewhere between 10ms and 500ms.
- S14-C07: Typical server MTBF = several months or more.
- S14-C02: Election timeout = chosen randomly from a fixed interval (e.g., 150-300ms); the recommendation is "a conservative election timeout such as 150-300ms" (the source gives the range as an example in both places).

## Implementation and evaluation
- S14-C18: Number of independent third-party open source implementations of Raft [31] = about 25, in various stages of development, based on drafts of the paper.
- S14-C19: User study results, Raft compared with Paxos: participants = 43; scored higher for Raft = 33; mean Raft score = 25.7 and mean Paxos score = 20.8, out of a possible 60 points; mean difference = 4.9 points; paired t-test, 95% confidence: the true distribution of Raft scores has a mean at least 2.5 points larger than that of Paxos scores; linear regression model: choice of quiz = 12.5-point difference in favor of Raft, and scores 6.3 points lower on Raft for people that have already taken the Paxos quiz; participants with some prior Paxos experience = 15 of 43; Paxos video = 14% longer than the Raft video; survey on a 5-point scale: Raft easier = 33 of 41 for each question (implement, explain); Fig.13 bar heights in the order Paxos much easier, Paxos somewhat easier, roughly equal, Raft somewhat easier, Raft much easier: implement = 1, 4, 3, 20, 13; explain = 0, 3, 5, 15, 18.
- S14-I45: Reference artifacts: formal specification in TLA+ (about 400 lines) in [28] http://ramcloud.stanford.edu/~ongaro/thesis.pdf; C++ implementation LogCabin (roughly 2000 lines) in [21] http://github.com/logcabin/logcabin.
- S14-I52: Proof artifact: the "Log Completeness Property" is mechanically proven using the TLA proof system [6]; the formal specification [28] is the subject of the proof.
- S14-I53: Proof artifact: an informal proof of the State Machine Safety property is in [28]; it is complete (it relies on the specification alone) and about 3500 words long.
- S14-X25: The mechanical proof relies on invariants that have not been mechanically checked (for example, the type safety of the specification is not proven).
- S14-R82: An established leader replicates new log entries with the minimal number of messages (a single round-trip from the leader to half the cluster).
- S14-R83: Raft supports batching and pipelining requests for higher throughput and lower latency.
- S14-C08: Election measurement setup = cluster of five servers, broadcast time roughly 15ms, 1000 trials per line (100 trials for "150-150ms"), election timeouts chosen randomly and uniformly in the stated interval; results for a cluster of nine servers are similar.
- S14-C16: Election timeout intervals tested, amount of randomness varied = 150-150ms, 150-151ms, 150-155ms, 150-175ms, 150-200ms, 150-300ms.
- S14-C17: Election timeout intervals tested, minimum election timeout scaled = 12-24ms, 25-50ms, 50-100ms, 100-200ms, 150-300ms.
- S14-R84: Leader election test method: repeatedly crash the leader and time how long it takes to detect the crash and elect a new leader, with different log lengths on the servers, a synchronized broadcast of heartbeat RPCs before the leader process is terminated, and the crash placed uniformly randomly within the heartbeat interval.
- S14-C09: Heartbeat interval in the tests = half of the minimum election timeout.
- S14-C10: Smallest possible downtime in the tests = about half of the minimum election timeout.
- S14-C11: Leader election time with no timeout randomness (150-150ms) = consistently longer than 10 seconds, due to many split votes.
- S14-C12: Median downtime with 5ms of randomness (150-155ms) = 287ms.
- S14-C13: Worst-case completion time with 50ms of randomness (150-200ms), over 1000 trials = 513ms.
- S14-C14: Time to elect a leader with an election timeout of 12-24ms = 35ms on average; longest trial 152ms.
- S14-X26: Lowering the election timeouts beyond 12-24ms (broadcast time roughly 15ms) violates the timing requirement: leaders have difficulty broadcasting heartbeats before other servers start new elections, which can cause unnecessary leader changes and lower overall system availability.
- S14-C15: Number of Raft message types = 4 (two RPC requests and their responses).
- S14-C20: Number of message types in VR (Viewstamped Replication) and in ZooKeeper = 10 different message types each; both are described in terms of transmitting entire logs during leader changes, and additional message types will be required to optimize these mechanisms so that they are practical.
- S14-R119: Membership changes in Raft can occur without limiting the processing of normal requests; in contrast, VR stops all normal processing during configuration changes, and SMART imposes an α-like limit on the number of outstanding requests (α is not defined in the source; Lamport's α-based approach assumes consensus can be reached without a leader).
