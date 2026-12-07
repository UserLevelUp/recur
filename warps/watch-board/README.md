# Running the Watch board benchmarks

The opt-in fixtures require Python 3.10 or newer and a local build of
`recur-watch`. From the repository root, use fresh output paths for each run.

~~~powershell
$watch = (Resolve-Path 'target/release-safe/recur-watch.exe').Path
python -B warps/watch-board/benchmark.py run --watch $watch --out transport.json
python -B warps/watch-board/fanout.py --watch $watch --out board-fanout.json
python -B warps/watch-board/verify_benchmark.py transport.json --watch $watch --fanout board-fanout.json
~~~

For a retained Warp observation, select the preserved executable used for that
observation. The verifier checks its SHA-256 and the fixture fingerprints.
The scripts create and clean up their temporary board roots.

## Matched transport comparison

`benchmark.py` runs 81 cases. Each combines 1, 4 or 16 tasks with a clean,
unrelated-file, or interrupted-delivery scenario and one of three layouts.
Each combination runs three times in seeded randomized order. The same
deterministic jobs travel from coordinator to manager to worker and back.
Each worker runs in its own Python process and returns the sum of a known
sequence of squares. An independent closed-form check verifies the answer.

The direct baseline passes a publication reference in memory. The native
topic cases use either a shared directory with trace filters or a dedicated
directory for each node. Every layout uses identical Eventness payloads,
worker code, serial scheduling, verification rules, and time limits. The noise
case adds the same 128 unrelated files to the fixture. Dedicated node inboxes
place those files outside the polled directories. The interruption occurs in a
separate process after committing the coordinator's delivery and before
review. The next process replays the journal batch or reads the direct
baseline's saved delivery list.

Each case records observed results, worker and process counts, publish-to-observe
and publish-to-accepted latency, idle drain time, replay time and known producer
and noise bytes written. The `work_ms` interval covers first assignment through
last accepted response. `end_to_end_ms` also includes setup and idle checks.
The raw samples include CLI startup. Reported percentiles use the pooled samples
within each parameter combination, with p95 shown for at least 100 observations.
The direct idle check reads an in-memory list. CLI idle drains include journal
and filesystem reconciliation.

## Concurrent board run

`fanout.py` uses the actual board lifecycle, assignment, delivery, reply and
review commands. A manager assigns 1, 4 or 16 workers in separate processes,
with at most four active at once. Each worker discovers its assignment in its
own inbox and publishes its output and evidence. The manager replays the result
batch, checks every answer and records individual reviews. The coordinator
reviews the manager's roll-up, and the final board view must resolve every
assignment as accepted with an empty findings list. Three fresh boards per
scale exercise distinct prefixes with identical human labels.

The concurrent runs include actual board validation and review costs. The
matched transport matrix isolates the directory-layout choice. Their timing
columns describe different workloads. Model token usage requires a separate
matched provider trial.

## December 6 verified run

On this Windows host, all 81 transport cases passed, covering 567 accepted
jobs and 2,268 handoffs. The fixture recovered all 27 interrupted responses and
observed zero duplicate notifications. At 16 branches with 128 unrelated files,
the median empty drain across 54 samples was 18.54 ms for dedicated inboxes and
32.04 ms for the shared directory. Median work time for those same cases was
1.38 seconds direct, 1.71 seconds dedicated and 1.96 seconds shared. Each work
median has three samples, and individual Watch runs ranged from 1.63 to 5.61
seconds. [Transport measurements](../main.command.watch.board.observations/transport.verified-v2.json)

Nine fresh boards ran 63 independent specialist processes with up to four
workers active concurrently. All 63 worker outputs and nine manager summaries
were accepted with an empty findings list. At 16 branches, median time from
first assignment through final inspection was 1.83 seconds across three boards,
excluding setup. All 15 verification tests passed, including controls that
corrupt or omit expected benchmark data.
[Board runs](../main.command.watch.board.observations/fanout.verified-v2.json) ·
[Verification log](../main.command.watch.board.observations/benchmark.verify-v2.log.txt)
