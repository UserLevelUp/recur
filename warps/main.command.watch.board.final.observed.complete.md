<!-- recur-trace-v1
defines: main.command.watch.board.outcome
consumer: main.command.watch.board.final_prediction
consumer: main.command.watch.board.contract
consumer: main.command.watch.board.cli
consumer: main.command.watch.board.tests
-->
# Watch board observed outcome

On December 6, 2026, the local `recur-lang` checkout completed all seven
slices. The baseline is a declared observation. The six implementation gates
have checked external evidence. The [original prediction](main.command.watch.board.final.predicted.md)
and [initial Eventness](main.command.watch.board.initial.current.md) retain
their original contents.

## What the operator can do

Create a board or reopen its persisted identity, register child inboxes, issue
assignments, return evidence, record decisions, and inspect pending or disputed
work from the root. Delivery signals contain trace IDs. Eventness files hold
the instructions, results and review reasons. A separate run can reuse every
role name. CLI previews and inspection have no side effects. Each board uses
a local filesystem and a lock for changes to board records. Separate
subscriptions can drain independently. A caller starts the workers and chooses
when to poll. [PowerShell walkthrough](../docs/main.command.watch.board.readme.md)

The initial CLI rejected the board subcommand. An intermediate build exposed
a setup collision when a regular file occupied a proposed inbox. The failed
registration also prevented inspection of the existing board. The final
implementation checks the route, provisions the topic and subscriber, and
then commits the new node to the manifest. Tests cover a conflict and a
process exit between provisioning and registration, including recovery after
the configured producer keywords change. [Earlier failures](main.command.watch.board.observations/expected-red.json)

## Verified outcomes

| Check | Observed result |
| --- | --- |
| Board CLI | 151 passing Julia assertions, including 45 for interrupted processes. Tested two boards with identical role names, a later board, competing reviews, evidence changes, missing receipts, replay and recovery. |
| Existing Watch commands | 28 query and 25 native Eventness assertions passed against the retained executables. |
| Evidence integrity | Original fixture checked, modified and missing sources reported stale, and a missing result failed verification. |
| Broad regressions | Cargo passed 361 tests with 7 ignored doctests. Core Julia passed 4,770 assertions with 73 expected-broken assertions. The default run selected no demos. |
| Transport comparison | 81 matched runs at 1, 4 and 16 branches validated 567 tasks, 2,268 handoffs and 27 recovered responses. In the noisy 16-branch case, median empty drains were 18.54 ms with separate inboxes and 32.04 ms with a shared inbox. |
| Concurrent board runs | Nine fresh boards ran 63 specialist worker processes, up to four concurrently. All 63 outputs and nine manager summaries were accepted. The benchmark verifier passed 15 tests. |

The timing measurements include process overhead and come from one Windows
machine. The direct serial baseline had the lowest median work time in the
16-branch noisy case. The comparison establishes routing, recovery and overhead
at the tested scale. Model token efficiency and cross-provider performance
remain open. [Benchmark results and reproduction](watch-board/README.md)

## Live engineering and product review

Two Codex agents used the companion independently to drain their assignments,
read the source material and return simulated engineering and product
perspectives. From assignment publication to reply publication, engineering
took 29.1 seconds and product took 32.5 seconds, including scheduling. Both
positions received reviews. The manager cited both immutable receipts in its
reply. The coordinator left the product decision unresolved pending a human
usability test. These observations show the handoff mechanics in a real agent
run. Customer preferences still require direct research.
[Handoffs and evidence](main.command.watch.board.observations/design-review.json)

The verification manifests bind source, logs, structured results and exact
locally retained executable bytes in `.recur/evidence-binaries/watch-board-v2/`.
This directory is Git-ignored. A new checkout needs those bytes for the original
evidence to check, or a fresh run with its own recorded evidence. The focused
gate counts exclude the broad suites' pre-existing ignored or expected-broken
cases. [Conformance](main.command.watch.board.conformance.evidence.json) ·
[Benchmark](main.command.watch.board.benchmark.evidence.json) ·
[Integration](main.command.watch.board.integration.evidence.json)
