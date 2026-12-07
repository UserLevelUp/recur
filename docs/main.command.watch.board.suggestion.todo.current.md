<!-- recur-trace-v1
defines: main.command.watch.board
defines: main.command.watch.board.routing
defines: main.command.watch.board.verification
consumer: main.command.watch.eventness.native
consumer: main.improvement.35.watch_recovery
consumer: main.improvement.36.recursive_coordination
-->
# Watch boards for asynchronous coordination

Recorded 2026-12-05. A proposal with a local probe of the existing Watch primitives.

The [Watch board Warp](../warps/main.command.watch.board.recur.md) carries this
proposal into slices with explicit evidence gates.

A Watch board would give one coordinated run a place to put assignments, replies,
review decisions and evidence pointers. A coordinator can delegate to a manager,
the manager can delegate to workers, and results can move back to the root at
each participant's pace. A human can recover the state from the same board. Recur
already provides the basic transport through [Eventness topics](main.command.watch.eventness.readme.md).
The proposal adds shared routing and review rules around those primitives.

## Identity and routing

Have `recur-watch` mint a stable board root when a new run is created. Use a short
readable name for people and the full machine prefix for filtering. One candidate
is `watch.b<uuid7hex>`, where `b` starts an ordinary trace segment and the UUID's
hex omits hyphens. A short hash or UUID prefix can be a display alias if it
resolves uniquely within the selected board inventory. The routable ID retains
the full identity and readable route segments. It is independent of message
content, which Watch already fingerprints separately for publication identity.

The same board ID survives a restart. A new run gets a new ID and a new root,
even if it serves the same Warp and reuses every role name. An optional Warp
link records the exact Warp UUID and revision when relevant. The Watch board
route and the Warp slice dependency graph answer different questions. A manager
owns a branch of work, while the Warp declares any gates that must be satisfied
before other work can proceed.

An example with `BOARD` standing for the full minted prefix:

| Handoff | Destination inbox | Example publication trace ID |
| --- | --- | --- |
| Coordinator assigns a branch to the data manager | `nodes/root/data/inbox/` | `BOARD.root.data.inbox.e1` |
| Data manager assigns a check to the `clean` worker | `nodes/root/data/clean/inbox/` | `BOARD.root.data.clean.inbox.e2` |
| Worker sends evidence to its manager | `nodes/root/data/inbox/` | `BOARD.root.data.inbox.e3` |
| Manager sends a reviewed summary to the coordinator | `nodes/root/inbox/` | `BOARD.root.inbox.e4` |

The example uses short event labels for readability. Real publishers mint
distinct event IDs so concurrent writers never depend on a shared counter.
Each inbox has its own physical directory, a topic bound to that directory and
its exact trace prefix family, and a durable subscriber ID. Place descendants
beside an inbox in the directory hierarchy so polling a parent inbox stays
within that inbox. Persist a board manifest with the root ID, human label,
node and parent relationships, inbox routes, and optional Warp link. Creating a
board and creating a child are explicit companion actions. The manifest tells
the owner where to put work and where to send a reply.

Use the board directory as the explicitly selected Watch root. The board owner
can open a board summary and then drill into a manager or an exact event. A
project-level list can point to board directories. Existing `recur watch topics`
inspects topic bindings for the selected root, while `recur-watch topic drain`
and `replay` handle notifications. Use `recur trace-id` to resolve a notification
in the named inbox. `recur trace` serves the separate call-graph use case.
The coordinator can start with the current poll and drain commands.

## Eventness records and recovery

An assignment records the intended result, relevant inputs, verification and the
parent to report to. A reply references the exact assignment and attempt and
may point to logs, a test result, a source revision or a blocked decision. Keep
these details in Eventness files. A Watch notification carries the publication's
trace IDs. Prefer one immutable producer file per event, publish it only after
its attachments are available, and preserve original replies with their evidence.
Later observations or corrections get new events linked to their predecessors.

Before treating a reply as current, check the selected board, destination,
producer, assignment, attempt and evidence. Enforce board-contained attachment
references and require a unique matching publication for application decisions.
Multiple candidate producers or conflicting board metadata become reviewable
findings. A manager can send back one concise summary with trace IDs that let the
root coordinator inspect individual results, disagreements and failed checks.

Keep delivery, processing and acceptance as distinct observations in the board.
The subscriber journal can replay a committed notification after a lost response.
A coordinator additionally records progress against a stable action identity,
such as board, recipient, immutable publication and attempt, so duplicate replay
can resume work without accepting it twice. External effects need their own
idempotency or reconciliation. A report travels up the board after review. A
Warp gate advances only through its existing checked acceptance rules.

## Local probe

Using the current Windows `release-safe` binaries, create two separate temporary
boards with the same three roles and distinct full UUID-based prefixes. Bind
three topics per board. Publish the four handoffs above in order. Each returned
trace IDs only, resolved to one producer in its inbox, replayed correctly, and
left the next drain empty. A valid publication from the second board copied into
the first coordinator's inbox was ignored by the first board's trace filter.
The second board delivered its own publication to its coordinator.

The probe was a manually driven sequence of CLI commands with synthetic messages.
It establishes that the current primitives can route and replay the four signals.
Automated delegation, concurrent decisions, crash-safe processing and end-to-end
verification are outcomes for a future implementation and test fixture.

For a preliminary scan comparison, drain 64 tiny matching Markdown publications
with `--max-events 100`. Repeat with the same count and size of matching files
and 1,024 unrelated Markdown files in the same inbox. After both cursors catch
up, time seven confirmed empty drains per case. These are end-to-end command
times including process startup on one Windows machine. The first drain has
one sample per case. Idle medians are descriptive measurements.

| Files in inbox | First drain | Median empty drain | Empty drain range |
| --- | ---: | ---: | ---: |
| 64 matching | 256 ms | 15.55 ms | 15.39–16.53 ms |
| 64 matching plus 1,024 unrelated | 664 ms | 82.19 ms | 81.29–88.13 ms |

The current watcher validates the bounded directory before emitting a batch.
A root trace filter keeps messages from another board out of the result, and a
small physical inbox also keeps unrelated files out of the scan. Partition by
inbox first. Benchmark long-lived indexes or incremental scanning later if the
measured coordination cost warrants them.

## Acceptance and benchmark plan

Start with deterministic CLI workers on a three-level tree and a known answer.
For a larger fixture, use the same reproducible tasks across one, four and
sixteen branches, with a fixed coordinator prompt or deterministic responses.
Compare direct serial execution, a shared inbox with trace filters, and the
same hierarchy with separate inboxes. Use the same tasks, expected outputs and
budgets in each case. Add actual model runs after the fixture is stable and use
the same model, test gates and task set when comparing them.

| Area | What to prove or measure |
| --- | --- |
| Isolation and routing | Reuse role names and task labels across two concurrent boards and a later board. Route every planned edge with zero foreign or wrong-inbox deliveries. Check exact trace resolution, out-of-order replies, conflicting producers, superseded attempts, and reparenting behavior. |
| Restart and replay | Stop after durable publication, after the Watch journal commit, and before or after the coordinator records processing. Restart only the affected role. Confirm no lost accepted work and no duplicate acceptance. Treat unresolved external effects as unresolved. |
| Test and evidence gates | Include passing, failing, blocked and stale attempts. A successful notification cannot cover a missing test or stale revision. The parent summary preserves blockers and links to the exact evidence. |
| Scale and recovery cost | Vary publication count, active inboxes, idle polling, backlog, retained history, attachment bytes, and process restarts. Record p50/p95 publish-to-observe and publish-to-accepted times with sufficient samples. Report drain/replay latency, bytes read and written where available, subprocess count, and budget/lock failures. |
| Coordination quality | Track missing work, repeated work, wrong-attempt actions, coordinator interventions, completeness of the reviewed result, and in model runs tool calls and token use per accepted task. Compare these with the direct execution baseline. |

The first implementation target is a companion-owned board manifest and a small
test driver over existing Eventness topics. Carry the trace ID in every hop and
require an explicit review result before recording an accepted answer. Use test
results to decide whether a first-class board command and a read-only board view
are worth adding.
