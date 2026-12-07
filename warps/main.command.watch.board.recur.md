<!-- recur-trace-v1
defines: main.command.watch.board.orientation
consumer: main.command.watch.board.contract
consumer: main.command.watch.board.baseline
consumer: main.command.watch.board.final_prediction
consumer: main.command.watch.board.outcome
-->
# Watch board Warp

artifact.type = warp
warp.id = main.command.watch.board
warp.uuid = 01a2477d-acf4-7d64-82cc-83e71c5d4bcb
warp.map = warps/main.command.watch.board.warp-map.json
goals.now = Inspect the verified local Watch board workflow and its coordination measurements.
pull.first = read warps/main.command.watch.board.contract.md
pull.then = read warps/main.command.watch.board.initial.current.md and warps/main.command.watch.board.final.predicted.md
verify = recur warp show main.command.watch.board -d . --json
observed.state = complete
readiness.slice = none
ready.state = All seven slices covered. Inspect current evidence with recur warp show main.command.watch.board -d .

[Final observed Eventness](main.command.watch.board.final.observed.complete.md) ·
[Run a board](../docs/main.command.watch.board.readme.md)

The [contract](main.command.watch.board.contract.md) describes the slice gates.
The [initial observation](main.command.watch.board.initial.current.md) and
[predicted final Eventness](main.command.watch.board.final.predicted.md) are
separate artifacts.
