<!-- recur-trace-v1
defines: main.recur.eventness.suggestion
defines: main.recur.eventness.suggestion.prefix_inventory
consumer: main.command.tree.prefixes
consumer: main.improvement.36
-->
# Surface recurring workarounds as Eventness suggestions

Recorded on 2026-12-05. Try this convention in Recur's own workflow using the
existing filename and trace-ID queries.

When a human or agent has to derive the same missing answer manually, capture
the workaround while the task is still fresh. Use a short
`TOPIC.suggestion.todo.current.md` note under the affected capability. Keep one
stable trace ID for the need and add dated observations to the same note as they
occur. A suggestion can point to a CLI feature, clearer help or a skill, an
Eventness convention, or an existing tool that already solves the problem.

Record the question someone was trying to answer, the command or steps they
used, what extra work remained, and a source that another session can check.
Record dates and affected projects when known. Separate a documented workaround
from an actual observed repeat. Note impact in terms the evidence supports, such
as manually reading an expanded tree to recover a one-level answer.

At handoff or roadmap review, inspect the open suggestions for the current lane.
When separate observations reveal the same missing answer, link them and decide
whether a command recipe, a documentation change, or a Warp is warranted. Keep
the deciding evidence and outcome under the same trace ID. A suggestion can stay
as a small note until there is a concrete change worth implementing.

## First case from Recur's own history

On November 9, commit `f0c9745` already taught Recur Expert to run
`recur tree BASE -d ROOT --json` and summarize its immediate children. That shows
the workaround was documented at least 26 days before the prefix view shipped
on December 5 in `7055492`. The number of sessions that actually needed the
workaround is unknown.

The underlying question was where to start in a project and which branches are
one level down. The saved baseline shows a full tree plus PowerShell was needed
to answer the child question, while `tree '**'` returned an empty root rather
than a root-prefix inventory. An earlier suggestion could have surfaced both
gaps during project orientation. Bare `recur tree` and `--pre` now provide that
view directly. The completed prefix Warp supplies the observed result.

- [Prefix Warp baseline](../warps/main.command.tree.prefixes.initial.current.md)
- [Prefix Warp final observation](../warps/main.command.tree.prefixes.final.observed.complete.md)
- [Improvement 36 project experience proposal](../README.CORE.IMPROVEMENT36.md)

## Find and review suggestions

From the Recur repository root:

```powershell
recur files '**.suggestion.todo.current' -d docs
recur trace-id 'main.recur.eventness.suggestion.**' --scope 'main.recur.eventness.suggestion.**' -d docs --declared
```

Use the file list to spot open suggestions during orientation or handoff. Open
the matching note and follow its trace ID when the same issue appears under
another filename or in another lane. Append a dated observation to the existing
note when it matches the same need. This keeps the original question and later
evidence available to the next session through ordinary Recur queries.
