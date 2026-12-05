<!-- recur-trace-v1
defines: main.command.tree.prefixes.acceptance
consumer: main.command.tree.prefixes
consumer: main.command.tree.prefixes.verification
-->
# Prefix view verification

Date: 2026-12-05. Branch: recur-lang. Source base: 340c00a plus the current
uncommitted feature. The observed implementation satisfies planning revision v3.

## Observed behavior

- Bare `recur tree`, `--prefixes` and `--pre` return identical complete root rows
  and schema. Human output includes scoped examples for frequent prefixes.
- A literal BASE with prefix mode lists immediate children, full segment arrays,
  counts/shares and separator provenance. `--show-dirs` adds folder groups.
- Exact-base files, duplicate stems/locations, multiple separator interpretations,
  malformed names, stdin selection, empty results and partial coverage have tests.
- Literal-BASE recursive output remains unchanged in six byte-for-byte queries
  against the preserved prior installed executable.
- The installed `C:/Users/marcn/.cargo/bin/recur.exe` is byte-identical to the
  tested `target/release-safe/recur.exe`. The previous executable is preserved
  privately under `.recur/evidence-binaries/tree-prefixes-pre-v3/`.
- Interactive docs inventory: main has 373 of 408 valid files (91.4%), parsed
  with the docs lane's dot separator. The displayed commands retain that root.

## Executed checks

| Selection | Observed result |
| --- | --- |
| `cargo test --locked --profile release-safe --tests --lib --bins` | 356 passed, 0 failed, 0 ignored; includes seven prefix integration cases and two rendering/walk tests |
| New Julia prefix suite | 37 ordinary assertions passed, no failure/error/broken |
| Legacy Julia tree suite | 16 passed, two existing expected-broken depth assertions, no failures/errors |
| Julia wildcard-current suite | Seven passed, no failures/errors |
| Previous executable comparisons | Six byte-identical legacy queries |
| Installed root aliases | Bare/canonical/short alias JSON identical |

Julia suites run in temporary workspaces. No demos were selected. The new suite is
registered in the core runner. An earlier broad Cargo run also observed the seven
existing ignored doctests; the final ordinary-test command explicitly excludes
doctests. The two Julia `@test_broken` assertions remain recorded as expected-broken,
not relabeled as ordinary passes or silently dropped.

`observations/verification.final-runs.json` records argv, versions, executable
digests, raw logs and counters. Historical red/iteration logs are retained.

## Gate adapter and scope

Run `python warps/main.command.tree.prefixes.verify.py` to verify the retained
runner observations and normalize a result. It asserts all nine new Rust cases
executed, validates counters and exact Julia suite/broken-count policy, checks
the six legacy comparisons, alias/install identity, and baseline preservation.
Its normalized test count is the number of those verifier assertions, distinct
from the underlying 356 Rust tests and 60 Julia ordinary assertions above.

The checked gate manifest binds this result, adapter, runner logs, relevant
implementation/dependency code, tests, routing, docs/skills and the v3 contract/map.
All four implementation slices use checked evidence. The accepted v1 baseline
remains declared evidence of the gap; it is not promoted to an implementation test.

Core evidence checks scoped artifact consistency and current file bytes. It does
not rerun or authenticate this producer. Full Rust results are additional regression
observations; the named input scope does not claim the entire repository's runtime
fixture/dependency closure. No independent protected verifier is claimed here.

## Limits retained intentionally

Tree discovery still visits hidden directories and has no new generated-directory
exclusions. Use `-d` or a selected stdin file set for the area of interest. Shares
describe valid selected filenames; incomplete/overlapping classification is explicit.
The legacy bare-wildcard recursive gap is separate from the new useful bare-tree
invocation. `--depth` retains filesystem depth semantics. Optional Lang and Watch
are unnecessary for this feature. Windows was verified locally; cross-platform
builds are not claimed by this observation.
