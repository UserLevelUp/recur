<!-- recur-trace-v1
defines: main.command.watch.board.final_prediction
consumer: main.command.watch.board.contract
consumer: main.command.watch.board.baseline
-->
# Watch board predicted final Eventness

A first-time operator creates a board with `recur-watch`, sees its readable
label and stable trace prefix, and can resume it after a restart. A later run of
the same Warp uses a different prefix and root. A coordinator creates a manager
branch with a worker below it. Assignments flow down, and results, unresolved
work and reviewed evidence flow up the same tree. The notification itself
contains only trace IDs. The operator can resolve them in the selected inbox
and follow the manager's summary back to individual attempts or checks.

The scoped Julia fixture demonstrates that a second board with identical role
names receives only its own work, and that replay after an interruption keeps
eligible work discoverable and yields a single acceptance decision per result.
The fixture exercises blocked and stale results alongside passing ones. The
operator can see those outcomes from the root without reading every transcript.

The deterministic benchmark yields comparable results at 1, 4 and 16 branches.
Its observations include completion quality, overhead, repeated work and
interventions across serial and both inbox layouts. Separate inboxes are
expected to reduce drain work in the unrelated-file case. End-to-end timing and
model token efficiency remain questions for measurement.

Keep this prediction as written. At review, record achieved, missed and open
outcomes in a separate final observed artifact with its exact source-bound
evidence. A material mismatch gives the next Warp a concrete starting point.
