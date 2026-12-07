<!-- recur-trace-v1
defines: main.command.usability.quick_fixes.orientation
consumer: main.command.usability.quick_fixes
consumer: main.command.usability.quick_fixes.baseline
consumer: main.command.usability.quick_fixes.final_prediction
-->
# Recur usability quick fixes

artifact.type = warp
warp.id = main.command.usability.quick-fixes
warp.uuid = 01a24752-ed3d-73b6-93f9-5fe6b97dfb95
warp.map = warps/main.command.usability.quick-fixes.warp-map.json
goals.now = Pipe selections into tree prefix summaries and remove small sources of confusion from help, snapshots and settled Warp views.
pull.first = read warps/main.command.usability.quick-fixes.contract.md
pull.then = read warps/main.command.usability.quick-fixes.initial.current.md
verify = recur warp show main.command.usability.quick-fixes -d . --json
ready.state = All six slices observed as covered. Read the final observation and query the live gate evidence.

Final observation: [Recur usability fixes](main.command.usability.quick-fixes.final.observed.complete.md).
