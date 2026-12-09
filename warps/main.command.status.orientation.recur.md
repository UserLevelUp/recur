<!-- recur-trace-v1
defines: main.command.status.orientation.guide
consumer: main.command.status.orientation
consumer: main.command.status.orientation.baseline
consumer: main.command.status.orientation.prediction
-->
# Status orientation Warp

artifact.type = warp
warp.id = main.command.status.orientation
warp.uuid = 01a25c17-c6eb-7b60-894e-b8566fb53ac4
warp.map = warps/main.command.status.orientation.warp-map.json
pull.first = read warps/main.command.status.orientation.contract.md
pull.then = compare warps/main.command.status.orientation.initial.current.md with warps/main.command.status.orientation.final.predicted.md
verify = recur warp slices main.command.status.orientation -d . --json

For live coverage and gate references run `recur warp merge main.command.status.orientation --json` from the repository root. Use the [design](../README.CORE.IMPROVEMENT37.md) for the broader improvement and the [map](main.command.status.orientation.warp-map.json) for this implementation.

The map's contract hash and the declared baseline result hash use SHA-256 of their respective Markdown files as UTF-8 with LF line endings.
