<!-- recur-trace-v1
defines: main.command.status.orientation
defines: main.command.status.orientation.vocabulary
defines: main.command.status.orientation.inventory
defines: main.command.status.orientation.cli
defines: main.command.status.orientation.review
consumer: main.improvement.37.status
consumer: main.improvement.37.status_warp
consumer: main.improvement.37.validation
consumer: main.improvement.37.replay
-->
# Recorded status as an entry point for change review

Help humans and agents review complex changes from the perspective they choose. A maintainer can follow a subject to code and tests. A reviewer can follow it to the reported status, acceptance criteria and evidence. Subject, marker and directory select the view. Counts and evidence for a given selection must be reproducible regardless of who asks. Personal priorities and role-specific ranking belong in optional companion guidance.

This first Warp delivers the present-day status query and explains how to follow its results using the existing trace and merge commands. A historical frame selector, live Watch checks and process controls are separate proposals. The [improvement design](../README.CORE.IMPROVEMENT37.md) describes those follow-ons. The Game of Life replay is an optional teaching example.

## Slice contracts

| Slice | Gate | Required observation |
| --- | --- | --- |
| `slice-0` | `baseline` | Record the current status invocation and exit, an existing successful query in an unconfigured project, and the fixture, expected counts, schema and next command below. Declared initial Eventness is sufficient. |
| `scope-vocabulary` | `scope-vocabulary-tests` | Rust checks the effective status lane or unconfigured fallback, explicit directory boundaries, custom separators, longest compound suffix, ambiguous mappings, and observed endings. Count each eligible path once. |
| `bounded-inventory` | `inventory-tests` | Rust verifies subject and marker selection before counting, stable ordering, six-row omissions, unchanged results with excluded noise, zero artifact-body reads, and honest partial coverage even for zero matches. |
| `cli-navigation` | `cli-tests` | Julia exercises the public bare, scoped and filtered forms in text and JSON. Run the returned drill-down, open its sample path, compare counts, and verify identical fixture bytes before and after querying. Existing tree, files and patterned queries keep their behavior. |
| `slice-final` | `regression-tests`, `expert-guidance` | Re-run affected regressions and exercise the published skill against the feature binary. Follow one selected change from the overview to a real source path. Reproduce the code/test and design/receipt views below. Record the final observation and the status of any human review. |

The four implementation slices use checked test evidence bound to their tested inputs. Each new gate needs executed assertions, zero failures and zero skips. Report existing suite skips separately. A participant exercise may remain unobserved and must be labeled as such. It is a separate observation from CLI checks.

## Baseline fixture and output contract

Use an unconfigured root containing `status/main.sound.a.current.md`, `status/main.sound.b.current.md`, `status/main.sound.c.complete.md`, `status/main.art.x.todo.md` and `status/README.md`. The bare summary counts four records in two subjects. Sound has two current and one complete, with representative `status/main.sound.a.current.md`. Its subject drill-down returns exactly the three sound paths. Add `main.soundtrack.x.current.md` to test the segment boundary. `main.sound --marker current` still returns only the original two current sound paths. A complete `main.sound --marker todo` query returns zero.

For `recur-status-overview-v1`, return scope, units, ordered rows, presentation counts, scan coverage and diagnostics. Each subject row carries subject segments, record count, per-marker counts and sources, a root-relative sample path, evidence kind `recorded_marker`, and argv for the next query. From the fixture root, the sound row under `--marker current` leads to `recur status main.sound --marker current`. Preserve any explicit directory or scan budget. Counts refer to observed paths and an empty partial scan reports the remaining uncertainty.

## Two review views from one set of records

The release check starts from the [expert playbook](../julia-expert/references/recur-playbook.md#trace-and-merge-a-warp). A reviewer uses the replay design trace to locate the design, its consumers and their source lines. A maintainer uses the demo trace to locate the implementation and its test; the [demo](../demos/game-of-life/demo.life.replay.jl) and [test](../julia-tests/main.demo.game-of-life.test.jl) are inspectable teaching inputs. Use an ordinary core fixture for mandatory regression checks. Running the demo suite remains opt-in.

For a Warp claim, inspect the matching map with `recur warp merge` and identify the slice, gate, evidence reference and whether it is declared or checked. A changed filter or preferred view must leave the underlying coverage and evidence untouched. When two perspectives disagree, preserve their exact scopes and references so another person or agent can reproduce the difference.
