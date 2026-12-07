<!-- recur-trace-v1
defines: main.command.watch.board.contract
defines: main.command.watch.board.slice.identity
defines: main.command.watch.board.slice.routing
defines: main.command.watch.board.slice.recovery
defines: main.command.watch.board.slice.operator_view
defines: main.command.watch.board.slice.benchmarks
defines: main.command.watch.board.slice.integration
consumer: main.command.watch.board
consumer: main.command.watch.board.routing
consumer: main.command.watch.board.verification
-->
# Watch board Warp contract

`main.command.watch.board` takes the existing local Eventness topics through one
recoverable, human-inspectable coordinator → manager → worker run. The
[proposal](../docs/main.command.watch.board.suggestion.todo.current.md) records
the rationale and preliminary measurements. The [initial Eventness](main.command.watch.board.initial.current.md)
records the observed baseline. The [final prediction](main.command.watch.board.final.predicted.md)
describes the target for this Warp.

## Ownership and behavior

- `recur-watch` owns the opt-in board lifecycle and local runtime. Reuse its
  Eventness topic and subscription primitives. Core `recur` stays read-only.
  Board setup, Watch use and Warp links remain optional. A Lang description may
  document the example later using existing syntax.
- Mint one canonical `watch.b<uuid7hex>` prefix per board, with the full UUID
  rendered as a single segment. Persist it with the board before publishing or
  subscribing. A human label and any uniquely resolved short alias are separate
  from the routable ID. Resume uses the persisted ID. Starting a new run creates
  a distinct root and ID. An optional link records the Warp UUID and scoped
  revision. A link does not confer gate acceptance or dispatch authority.
- The manifest records rooted nodes, their parents, inbox directories and topic
  bindings. Give every node its own physical inbox and `PREFIX.inbox.**` filter
  under the explicitly selected board root. Keep child directories outside the
  parent's inbox. Reject ambiguous names and paths, cross-board routes and
  attempts to change the parent of an existing node in this version. Preserve
  identities and subscriber cursors across retries and detect conflicting setup.
- Assignment and reply instructions, results, receipts and references live in
  Eventness. Use one immutable producer publication per event, with its own
  unique `e<uuid7hex>` segment. A result references its assignment and exact
  attempt. Write attachments before atomically making the publication visible.
  Watch emits its existing trace-ID-only notifications. A recipient resolves an
  exact ID in its routed inbox and checks board, route, producer, assignment,
  attempt, and required root-bounded evidence. Duplicate producers, missing
  attachments and old attempts remain visible as findings without acceptance.
- Track published, processed and reviewed outcomes separately. Replay must be
  safe at the coordinator's processing boundary as well as the Watch cursor.
  Deduplicate acceptance by board, recipient, publication and attempt and
  reconcile interrupted effects using known results. Any effect that cannot be
  reconciled stays unresolved. Manager summaries retain failed gates and
  blockers with exact evidence references. Only the existing Warp review and
  acceptance flow covers a Warp gate.

The first implementation uses local deterministic CLI workers and a small test
driver over existing topics. Provider choice, persistent background services,
remote boards, executable Eventness content, new Lang syntax and automatic
model launch belong outside this contract. Board state is scoped to the local
project, with the same filesystem access assumptions as the existing topics.

## Slices and required evidence

| Slice | Depends on | Gate | Evidence required |
| --- | --- | --- | --- |
| `slice-0` | — | `baseline-observed` | Record the existing Watch tests, two-board probe and its limits. This is a declaration about the initial state. |
| `identity` | `slice-0` | `board-identity-tests` | Create and reopen a board through the companion. Verify a stable ID on reopen, distinct IDs for subsequent or simultaneous boards with identical labels, nonoverlapping paths, and explicit handling of interrupted or conflicting setup. |
| `routing` | `identity` | `hierarchical-routing-tests` | Exercise asynchronous CLI processes on two three-level boards and a fresh later board with the same roles and task labels. Prove each intended handoff, zero wrong-inbox or foreign notifications, exact producer resolution, no downward scan from a parent inbox, and no acceptance of wrong attempts, duplicate producers or invalid references. |
| `recovery` | `routing` | `restart-reconciliation-tests` | Interrupt at publication, after Watch journal commit, and on either side of the processing receipt. Restart only the affected node. Prove that valid work remains discoverable, each eligible result is accepted once, and failures, stale attempts and unresolved effects stay visible. |
| `operator-view` | `recovery` | `board-inspection-tests` | From the root, locate a manager and distinguish waiting, delivered, reviewed, accepted and blocked work using a concise Eventness summary and existing `recur` queries. Follow a trace ID to an exact receipt or blocker. Include no-write query controls and isolation of the view from another board. |
| `benchmarks` | `recovery` | `benchmark-reproducibility-tests` | Run the deterministic fixture at 1, 4 and 16 branches and validate the result manifest, matched workloads, correctness checks and metric collection. Retain raw timings and setup details. |
| `slice-final` | `operator-view`, `benchmarks` | `watch-board-integration-tests` | Run the scoped Julia CLI suite for identity through human inspection and affected existing Watch regressions. Review exact observed outcomes against the prediction and bind results to the implementation, fixture, configuration and tested binaries. Record reviewed limitations and any deviations separately. |

All gates after `slice-0` use checked test evidence with at least one executed
assertion and no skipped or failing assertions. Include negative controls for
missing inputs and stale source fingerprints. The benchmark gate checks that
the fixture produces complete, comparable observations. Local latency is a
measurement and gets no fixed pass threshold. Preserve the first meaningful
expected-red result for new behavior, even if setup fails before downstream
checks run. Run the existing `main.command.watch.test.jl` and
`main.command.watch.eventness.test.jl` core suites against the selected binaries.
Demo tests run only when their demo is selected.

## Benchmark protocol

Use the same task inputs, expected outputs, review gates and budgets for the
serial/direct baseline, a shared inbox with trace filters, and separate node
inboxes. Use the same topology for the two inbox layouts. Include a clean run,
unrelated-file backlog and a bounded restart scenario. Repeat each case, record
the host, binary fingerprints, workload, fail points and measurement units, and
retain outcomes alongside timing. Report sample counts, median and spread, and
p95 where the number of observations supports it. Record publish-to-observe,
publish-to-accepted, empty drain and replay time, plus process count and measured
I/O where available. Flag censored timings and budget or lock errors.

Compare accepted-task counts and correctness first. Also report missing or
repeated work, wrong-attempt actions and coordinator interventions. A later
model run can use the same work and gates to measure tool calls and tokens per
accepted task, with the same providers, models and budgets across cases. Token
efficiency remains unmeasured in the deterministic fixture. Use its results to
decide what deserves a live comparison and whether to add a dedicated
read-only board command.
