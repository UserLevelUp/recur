<!-- recur-trace-v1
defines: main.command.usability.quick_fixes.acceptance
consumer: main.command.usability.quick_fixes
consumer: main.command.usability.quick_fixes.baseline
-->
# Recur usability fixes verification

Date: 2026-12-05. Source base: `7055492` with local changes. Windows verification.

- `files --paths` fed a real OS pipe and a PowerShell pipe into `tree --pre`.
  The fixture separated active TODO, all TODO, `complete` and `completed`
  filenames. Tests covered spaces, Unicode, empty selection, mode conflicts,
  and duplicate input across more than one separator. The live `docs` selection
  found nine `todo.current` files under `main` with complete coverage.
- Root and tree help now route to bare-tree orientation and a working stdin
  example. Six legacy tree invocations remained byte-identical against the
  retained earlier executable.
- The snapshot JSON and text cases distinguished an unknown worktree from
  successful clean and dirty Git results. An unborn HEAD remained independently
  unknown. JSON carries the lane and receipt data from the same collection path.
- Complete Warps omit the warning for valid historical slice selections.
  Tests retained the warning for an invalid selection and for unfinished work
  with an unready slice. The Warp reads left the fixture maps byte-identical.

The final Rust library, binary and integration run passed 361 tests. Eight
selected core Julia suites passed 330 ordinary assertions, with six existing
expected-broken assertions. The selected runs include the legacy pipeline,
checkpoint, files, stdin, tree and Warp cases. No demo suite was selected.

The machine-readable gate result records assertions about the retained runner
results and live CLI observations. Its count is distinct from the underlying
test counts. The manifest fingerprints the named inputs and result at the
observed scope. The original gap baseline and earlier accepted prefix layers
remain available for reinspection.
