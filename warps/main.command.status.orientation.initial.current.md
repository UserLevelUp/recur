<!-- recur-trace-v1
defines: main.command.status.orientation.baseline
consumer: main.command.status.orientation
consumer: main.improvement.37.replay
-->
# Initial Eventness for status orientation

Observed on 2026-12-09 in the working checkout on `recur-lang`, based on `9bf0902ae1d2cdf5d894067e64d5720faa5d43de`. The checkout includes uncommitted documentation, skill and demo changes. The installed `recur 0.2.8` executable had SHA-256 `626f7d0db292612d8d1fbd9ddf54e84a5cfdd04afb4e82a4072262e81790689e`.

I created the five-file [contract fixture](main.command.status.orientation.contract.md#baseline-fixture-and-output-contract) in a temporary directory and ran these commands from its root.

| Command | Exit | Observed result |
| --- | --- | --- |
| `recur status` | 2 | Unrecognized subcommand `status`. |
| `recur status main.sound --marker current` | 2 | Same missing-command diagnostic. |
| `recur files 'main.sound.**' -d status --json` | 0 | The three sound paths, two marked current and one marked complete. |
| `recur tree` | 0 | Five valid files, including the ordinary README. Prefix inventory reported complete coverage. |

The fixture still had no `.recur` directory after the queries. The contract freezes which four filenames the proposed status query should count.

The working checkout already has the expert skill, its Reveal capsule and the trace/merge playbook. `recur reveal recur-expert -d docs --json` returned a found skill. The explicitly selected Game of Life suite ran nine checks with nine passes. These observations support the starting point and the teaching example. The status implementation and the final review gate still need their own evidence.
