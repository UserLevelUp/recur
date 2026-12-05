<!-- recur-trace-v1
defines: main.command.tree.prefixes.verification
consumer: main.command.tree.prefixes
consumer: main.command.tree.prefixes.segment_chain
consumer: main.command.tree.prefixes.locations
consumer: main.command.tree.prefixes.suffix_selection
-->
# Prefix-view acceptance plan

status = planned checks; no green implementation evidence claimed
warp.id = main.command.tree.prefixes
planning.revision = v3; accepted baseline remains v1

The baseline observer records current behavior only. Implement the following as
Rust/CLI tests and a standalone Julia core suite before accepting their slices.
Do not add an intentionally red suite to the normal runner until implementation
passes. Integration into the core runner then becomes part of acceptance.

## Deterministic fixture

Nine root files, dot separator unless a test overrides it:

```text
main.md
main.command.tree.readme.md
main.command.tree.readme.jl
main.command.trace.readme.md
main.lang.query.readme.md
demo.blackjack.current.md
skippy.persona.current.md
mainly.other.md
main..fixture.md
```

Expected root groups: `demo=1`, `main=5`, `mainly=1`, `skippy=1`. Eight valid
files and one invalid file. Root `main` share is 62.5% of the eight valid files.
For BASE `main`: `command=3`, `lang=1`, exact-base files=1, valid scoped files=5.
Shares: command=60%, lang=20%; the remaining 20% is the exact-base file. The
malformed path is diagnostic, not an empty row. For BASE `main.command`:
`trace=1`, `tree=2`, no exact-base file. Real duplicate stems count as two files.

## Required cases

| Area | Checks |
| --- | --- |
| Entry points | Bare tree/canonical flag/alias return identical JSON; omitted BASE allows folder detail; most-frequent human examples preserve scope without truncating rows; `main` and `main.command` immediate children; no expanded leaf list. |
| Boundaries | `mainly` excluded under `main`; empty directory; missing literal BASE; exact-base-only file; single-segment stems; wildcard BASE rejected only in prefix mode. |
| Segment chains | Root, multi-segment BASE and immediate child retain full segment arrays, including root prefix. A literal separator inside one authored segment cannot be recovered by splitting a normalized display string; arrays and origins remain unambiguous. |
| Counts | Fixture counts/shares above; two distinct locations/extensions; duplicate stdin paths; row overlap under explicit multiple separators; stable lexical order; no integer truncation of shares. |
| Separators | Configured dot docs and underscore source merge under main; nested lane overrides; hyphens preserved under dot policy; CLI override beats config; display normalization is separate; `--show-sep` names each origin. |
| Folder groups | `--show-dirs` opt-in only; normalized actual parent paths and `.` root; counts for two files sharing a stem in different directories; mixed-separator origins inside a shared prefix; duplicate stdin paths do not inflate location counts. No descendant filename dump. |
| Ending selection | Distinguish `task.complete.md` and `task.completed.md` from `incomplete`, `completedness`, and `task.complete.notes.md`. Deduplicated union flows through JSON-to-path stdin to prefix counts/folders. No-match selection yields an empty inventory; selected paths resolve once. Explicit underscore and mixed-lane recipes use matching parsing rules. |
| Scope | Nested folders under `-d`; sibling projects excluded; stdin restricts candidates; filesystem `--depth` reduces walked scope without changing logical display depth; relevant hidden-file behavior matches existing selection policy. |
| Diagnostics | Leading/interior/trailing empty segments; path/sep in diagnostic; no blank prefix; malformed config; missing/unreadable root; injected walk error or an exhausted implemented limit is explicit incomplete coverage. |
| Presentation | Unicode and ASCII human modes; per-row count/share under `--count`; explicit JSON; valid piped JSON; human stdout does not expand paths; stderr handling and exit codes agree with contract. |
| Read-only | Compare fixture file inventory/content before and after all queries. No config initialization, cache writes, watchers, or model calls. |
| Compatibility | Without prefix flags, compare representative legacy JSON/text/count outputs; preserve configured-lane and wildcard-current cases and existing depth behavior. |
| Guidance | Help advertises both names and conditional BASE; docs explain scopes, concentration and provenance; expert skill gives root-to-child recipe using a tested command. |

## Planned commands and evidence

New files below are implementation targets, not files asserted to exist today:

```powershell
cargo test --locked --test tree_prefixes
cargo test --locked --test tree_configured_lanes
julia --startup-file=no julia-tests/main.command.tree.prefixes.test.jl
julia --startup-file=no julia-tests/runtests.tree.jl
julia --startup-file=no julia-tests/main.command.tree.wildcard-current.test.jl
```

Use a matching candidate executable explicitly for Julia, following
`julia-tests/runtests.setup.jl`; record its path and digest. Test interactive text
using the existing harness or a focused Rust rendering test; piped JSON alone
does not establish interactive formatting. Broaden normal core checks when shared
code changes warrant it. Do not select unrelated demos.

Retain argv, runner/version identity, exit status, suite counts including known
legacy broken assertions, and stdout/stderr. Bind evidence to the implemented
source, CLI definition, separator/config helpers, fixtures, runners, tests and
documentation checked by the gate. Explicit file scope is a claim to review,
not an automatically inferred dependency closure. Use `recur warp evidence` and
confirmed companion completion only after observing the required result.

Each counterexample must fail the appropriate claim: malformed coverage cannot
prove a whole-project majority; a declared count cannot replace an executed test;
a notification/trace-ID occurrence cannot accept a slice. Keep baseline, prediction,
implementation results and final assessment separately addressable.
