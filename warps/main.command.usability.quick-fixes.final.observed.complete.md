<!-- recur-trace-v1
defines: main.command.usability.quick_fixes.final_observation
consumer: main.command.usability.quick_fixes
consumer: main.command.usability.quick_fixes.final_prediction
consumer: main.command.usability.quick_fixes.acceptance
-->
# Observed outcome for Recur usability fixes

Date: 2026-12-05. Warp ID: `main.command.usability.quick-fixes`.

All six slices are covered. The five implementation gates have checked evidence.
The original baseline records the command behavior that existed before the work.

`recur files '**.todo.current' -d docs --paths | recur tree --stdin --pre --count --show-dirs`
now works as written. The observed local choice found nine active TODO files in
`docs` under `main`. Use `**.todo.**` for the whole TODO family or `**.complete`
for exact terminal completion filenames. The counts describe the selected paths.

Root help shows `recur tree` as an orientation command. Snapshot JSON reports
unknown worktree state explicitly when Git fails. Completed Warp projections
settle valid historical slice selections while continuing to flag invalid ones.

The full Rust run passed 361 ordinary tests. Seven pre-existing ignored Rust
doctests remain ignored. The full core Julia run passed 4,664 ordinary
assertions and reported 73 existing expected-broken cases. No demos ran. The
scoped [verification report](main.command.usability.quick-fixes.verification.md)
records the checks bound to the gates. Six existing tree invocations stayed
byte-identical in the legacy comparison. The previous prefix Warp remains 5/5
with a same-contract evidence refresh.

The installed `recur` and `recur-git` executables match the tested Windows builds.
The local installation record contains their fingerprints and rollback paths.
The source and evidence changes are in the `recur-lang` working tree.
