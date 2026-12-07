<!-- recur-trace-v1
defines: main.command.usability.quick_fixes.baseline
consumer: main.command.usability.quick_fixes
consumer: main.recur.eventness.suggestion
-->
# Current observations for Recur usability fixes

Date: 2026-12-05. Status: baseline observed. Warp ID:
`main.command.usability.quick-fixes`.

- An isolated file fixture had four TODO-family files. Three ended in
  `todo.current`. Decoding today's `files` JSON to plain paths gave two selected
  files under `graph` and one under `main`. `--show-dirs` located the selected
  paths under `support` and `planning space`. Passing the JSON directly produced
  zero valid paths and explicit incomplete coverage. `files --paths` is absent.
- Root help leaves the prefix view out of first-use guidance, and the published
  wildcard tree stdin example returned an empty tree with exit code zero.
- A snapshot in a non-Git temporary directory said `git.worktree: clean` even
  though the branch and HEAD were unknown. An initialized Git fixture with one
  untracked file correctly reported `dirty=1`. Snapshot `--json` is absent.
- A complete Warp with a valid old `current_slice` still warned about readiness.
  A complete fixture with an invalid ID also warned. The planned fix needs to
  distinguish those two cases.

The [14 baseline probes](main.command.usability.quick-fixes.observations/baseline.json)
record commands, outputs, fixture descriptions and executable fingerprints. The
first [implementation slice](main.command.usability.quick-fixes.contract.md)
adds the plain-path producer and tests the actual TODO pipeline. The open
[Eventness suggestion](../docs/main.recur.eventness.suggestion.todo.current.md)
records the general practice of capturing these workarounds early.

Test feasibility checked on the local binaries. Julia's existing real pipeline
suite passed 44 assertions and the checkpoint lane suite passed nine. These
suites provide working harnesses for the new cases. The baseline probes also
exercised the existing complete-Warp fixture and live help output.
