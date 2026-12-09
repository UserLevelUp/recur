<!-- recur-trace-v1
defines: main.command.status.orientation.observed
consumer: main.command.status.orientation.prediction
consumer: main.command.status.orientation.review
consumer: main.improvement.37.replay
-->
# Observed status orientation

The implementation at `b857b9dee08a98915338b54752a7895a44d7b77f` reached the predicted CLI behavior on Windows. In the unconfigured contract fixture, bare `recur status` returned four records in two subjects. Sound had two current records and one complete record. Running the returned subject command opened the path inventory. The combined subject and current-marker query selected exactly the two sound paths even with a neighboring `main.soundtrack` subject. A metadata budget too small to finish the first sibling set gave zero observed paths and explicitly partial coverage.

## Slice evidence

The baseline remains a declared observation. The following gates have structured test results and source fingerprints. Use `recur warp merge main.command.status.orientation --json` to recheck them in this checkout. Each linked manifest names the command, result, transcript and tested files.

| Gate | Passed in its selected run |
| --- | ---: |
| [scope-vocabulary-tests](main.command.status.orientation.observations/scope-vocabulary-tests.evidence.json) | 3 |
| [inventory-tests](main.command.status.orientation.observations/inventory-tests.evidence.json) | 4 |
| [cli-tests](main.command.status.orientation.observations/cli-tests.evidence.json) | 43 |
| [regression-tests](main.command.status.orientation.observations/regression-tests.evidence.json) | 21 |
| [expert-guidance](main.command.status.orientation.observations/expert-guidance.evidence.json) | 20 |

The five checked gates cover 91 selected tests or assertions with zero failures or skips. The Julia expert exercise followed the status overview into the initial Eventness file and its declared baseline receipt. Scoped trace queries and a merge recovered the four design and guidance paths, then the two demo implementation and test paths. The complete and partial fixture maps exposed their own individual gates and evidence references. A first-time human participant has yet to try this workflow.

## Compatibility checks

| Suite | Before implementation | Feature checkout |
| --- | --- | --- |
| `cargo test --locked` | 361 passed, 7 ignored doctests | 368 passed, 7 ignored doctests |
| `julia --startup-file=no julia-tests/runtests.jl` | 4781 passed, 73 broken | 4824 passed, 73 broken |
| Optional `--demo game-of-life` | Separate demo selection | 9 passed |

All three feature runs exited successfully. The public CLI compatibility fixture compared nine invocations across tree, files, stats, trace-ID, Reveal and Warp status. Exit codes, stdout and stderr matched for every pair. [Comparison and executable hashes](main.command.status.orientation.observations/compatibility.json)

The read-only HOA cross-check counted 154 records in 12 subjects on December 9, 2026. Independent enumeration of Markdown filenames found 68 current, 64 complete, 19 future-plan and three recurring records. The filtered `main.sound` query found nine current paths. HOA remains outside the mandatory test fixtures.

Earlier Warps that fingerprint shared command or guidance files can report stale evidence in this revision. Their original receipts retain the inputs they assessed. The new checked results apply to this status Warp.
