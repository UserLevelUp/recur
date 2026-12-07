<!-- recur-trace-v1
defines: main.command.watch.board.baseline
consumer: main.command.watch.board.contract
consumer: main.command.watch.board.verification
-->
# Watch board initial Eventness

Recorded 2026-12-05 in `C:/src/recur`, on `recur-lang` at
`705549263328b2fb6ee3dfa33df6c559c6320c61`. The worktree also contains earlier
local changes. These are baseline observations from the local `release-safe`
executables. They establish the starting point for this Warp.

| Existing Julia suite | Passed | Failed | Skipped |
| --- | ---: | ---: | ---: |
| `main.command.watch.test.jl` | 28 | 0 | 0 |
| `main.command.watch.eventness.test.jl` | 25 | 0 | 0 |

Each suite ran with `julia --startup-file=no julia-tests/<suite>`, using the
local build selected by the test setup. SHA-256 fingerprints for those binaries:

| Binary | SHA-256 |
| --- | --- |
| `target/release-safe/recur.exe` | `626f7d0db292612d8d1fbd9ddf54e84a5cfdd04afb4e82a4072262e81790689e` |
| `target/release-safe/recur-watch.exe` | `141a88bf668b85542891ac0bd190f844c1400c51dafc6af5a570a8298073be81` |

The [earlier board probe](../docs/main.command.watch.board.suggestion.todo.current.md#local-probe)
manually bound three inboxes per board and drove four handoffs through the
existing CLI. All four notifications contained only trace IDs, resolved to one
producer, replayed identically, and left an empty next drain. A foreign board
publication placed in the first inbox produced zero wake-ups there. The idle
median was 15.55 ms with 64 matching files and 82.19 ms with 1,024 unrelated
files also present. Each figure summarizes seven local Windows CLI runs,
including process startup. The probe used the same Watch executable fingerprint
shown above.

Current CLI primitives manage individual topics and subscribers. Board identity,
tree registration, automatic routing, coordinator recovery, and the larger
comparison remain implementation and verification targets. The baseline is
declared in the Warp. It supports starting the identity slice and carries no
implementation acceptance.
