<!-- recur-trace-v1
defines: main.command.tree.prefixes
defines: main.command.tree.prefixes.segment_chain
defines: main.command.tree.prefixes.locations
defines: main.command.tree.prefixes.suffix_selection
consumer: main.command.tree.prefixes.baseline
consumer: main.command.tree.prefixes.verification
-->
# Condensed prefix discovery and drill-down

artifact.type = contract
warp.id = main.command.tree.prefixes
status = prediction; implementation acceptance requires observed evidence
date = 2026-12-05
source.baseline = 340c00a
planning.revision = v3; only pending implementation slices revised

## Human outcome

Show a short inventory of how filenames are organized: what they start with,
which prefix holds most files in the selected scope, and which separator rules
produce that interpretation. Include the full selected segment chain so a reader
can distinguish the root prefix from later segments. Optional folder detail shows
where matching files live. A human can expand one branch without reading every
descendant filename. File organization is distinct from trace-ID content discovery.

Proposed commands (not implemented by creating this bubble):

```powershell
recur tree
recur tree --prefixes
recur tree --pre --count --show-sep -d docs
recur tree main --pre --count
recur tree main.command --prefixes
recur tree main.command --pre --count --show-dirs --show-sep
git ls-files | recur tree --pre --stdin --count --show-sep
```

The observation that docs mostly starts with `main` is scope-specific: the current
docs inventory has 373 of 408 files under that dot-separated prefix. Do not hardcode
`main`, treat it as a required namespace, or promise the same share for the project.

## Behavior and boundaries

1. `--prefixes` is canonical; `--pre` is a visible, equivalent long-option alias.
   Bare `recur tree` is exactly equivalent to `recur tree --pre`, including its
   JSON schema and rows. No BASE means all observed first hierarchy segments. A literal BASE means its immediate children. The command
   never prints recursively expanded leaf paths in the condensed view.
2. Match a BASE by complete hierarchy segments: `main` excludes `mainly`; a file
   whose stem is exactly `main` contributes to the base-file count and does not
   invent an empty child. Single-segment stems are valid root entries. Empty
   results, including an empty directory or absent literal BASE, return a valid
   empty prefix inventory with exit 0. An invalid query/configuration exits 2.
3. Prefix mode accepts literal BASE values only in v1; wildcard BASE patterns
   return a clear input error with guidance to omit BASE for roots. Legacy tree
   wildcard behavior, including the current bare-root wildcard gap, is unchanged.
4. Use the nearest project configuration and most specific per-directory separator
   rule, as ordinary configured tree does. Explicit single/multiple `--sep` and
   display normalization retain their existing precedence. Preserve case and
   punctuation according to the existing hierarchy policy; do not split hyphens
   or underscores unless the effective separator says to do so.
5. `--show-sep` exposes each prefix's effective separators and their origins:
   configured lane and declaring config path, explicit CLI override, or default.
   A merged prefix can legitimately have several separator sources. Distinguish
   a display separator from the separators used to parse files. Do not claim one
   separator for a whole project containing differently configured lanes.
6. Always provide counts in JSON. `--count` adds per-prefix descendant file counts
   and percentages in human output. A prefix row counts distinct matching physical
   file paths under that prefix, including files directly at it and below it.
   Two files with the same hierarchy stem but different extensions/locations both
   count. Repeated stdin paths or separator interpretations do not inflate one
   row. Multiple explicit separator interpretations may create overlapping rows;
   the unique total remains distinct and row shares need not sum to 100% in that
   case. Keep this visible in the output contract.
7. Shares use the unique eligible, valid files in the selected BASE/root scope,
   including exact-base files. Report exact-base files separately when drilling
   down so percentages do not imply they vanished. Show the requested root, BASE,
   and traversal limit. Sort rows by name deterministically; file share expresses
   concentration, not significance or correctness.
8. An empty hierarchy segment is malformed for this view. Report a diagnostic
   identifying the file and effective separator, count the affected file as
   invalid, and never render a blank prefix row. Omit that interpretation from
   valid grouping; with multiple interpretations, retain any valid interpretation.
   Diagnostics make clear this is an incomplete classification. No automatic rename.
9. Honor `-d`, `--stdin`, and the existing filesystem `--depth` policy. Scope includes
   whatever eligible files the caller selected, including fixtures or generated
   files when present. No heuristic exclusions or Git dependency are introduced.
   Failed traversal/reads and any new scan/output limits must be reported as
   incomplete, never a confident project-wide absence or majority. An inaccessible
   requested root fails; partial inventories may remain useful with diagnostics.
10. Preserve existing literal-BASE recursive tree outputs when prefix flags are
    absent. The newly useful no-BASE behavior is explicitly user-requested.
    Core queries write nothing and execute no source instructions. `--ascii` and
    Unicode affect human presentation only; explicit `--json` and existing piped
    machine output remain supported.
11. Each prefix row has an unambiguous `segments` array including its root prefix:
    beneath BASE `main.command`, a `tree` row represents
    `["main", "command", "tree"]`. Include the selected BASE segments separately.
    `prefix` is a human display string; if a segment itself contains the display
    separator, consumers must use `segments`, not split that display string.
12. Add opt-in `--show-dirs` in prefix mode (also available with no BASE). It exposes grouped actual parent
    directories beneath each row, unique matching file counts, and effective
    separator origins, rather than expanding individual filenames. Use normalized
    paths relative to `-d` and `.` for its root. Keep directory detail absent from
    the default condensed view. Multiple configured lanes can share a prefix but
    retain distinct locations and separator policies. `--show-sep` without this
    flag reports parsing provenance; it need not enumerate every physical folder.
    Directory counts cover the selected files, not every file in those folders.
13. Exact final-segment selection composes with the existing `files` query and
    `--stdin`. `**.complete` selects stems ending in segment `complete` before the
    final extension; `completed` is a distinct spelling. It excludes `incomplete`,
    `completedness`, and `task.complete.notes.md`. Union two file selections with
    path deduplication, then condense the selected paths. No new suffix-query flag
    or hardcoded Eventness state vocabulary is required. Selection and grouping
    must use compatible effective separator rules. `--sep` is an override;
    `--show-sep` is a report of how parsing actually happened.

## Selecting an ending, then inspecting organization

The selection commands below work today; the final prefix view is proposed.
This dot-separated docs example uses explicit parsing on both sides:

```powershell
$paths = @(
    recur files '**.complete' -d docs --sep . --json | ConvertFrom-Json
    recur files '**.completed' -d docs --sep . --json | ConvertFrom-Json
)
$paths | Sort-Object -Unique |
    recur tree --pre --stdin --sep . --count --show-dirs --show-sep
```

For counts alone, use `recur files '**.complete' -d docs --sep . --count`.
`-d docs` selects files, while the final stdin query above runs at the project
root so emitted `docs/...` paths resolve once. Do not rebase them to `docs/docs`.
For mixed configured lanes, derive each lane's selection with its effective
separator before union/grouping; do not silently treat all names as dotted.
Literal endings and project-configured Eventness completion vocabulary are separate
questions. Counts describe filenames and do not prove accepted work or passing tests.

Human output offers up to three full-hierarchy and next-prefix examples for the
most frequent rows, sorted by file count then identity. The prefix inventory
itself remains complete and lexically sorted. Suggestions retain the requested
root; stdin views omit fresh filesystem suggestions that would lose selection.

## Prefix JSON contract

Use a `recur-tree-prefixes-v1` result for bare tree and explicit prefix mode; do not change the legacy tree schema.
Before implementing, freeze exact field types in the standalone acceptance suite:

- `schema`, requested `root`, nullable normalized `base`, `base_segments`, query/display separators, and
  effective directory-depth limit.
- `prefixes`: sorted rows with `name`, qualified `prefix`, `segments`, unique `file_count`,
  numeric `share_percent`, `has_children`, and separator/provenance records.
- With `--show-dirs`, each row adds `locations`: parent-directory groups with
  `directory`, unique `file_count`, and separator/provenance records. Any output
  truncation is explicit; absent directory detail is not evidence of no locations.
- `counts`: unique valid scoped files, exact-base files, and invalid files.
- `coverage`: `complete` plus omission/overlap classification where applicable.
- `diagnostics`: structured codes, affected paths, and applicable separator.

No unrelated descendant file list or file bodies in normal rows. Directory detail
is opt-in and aggregated. Separator
provenance may name configured directories/config sources; malformed-name
diagnostics intentionally identify offending files. Byte identity proves source
binding, not test adequacy. New receipts cannot promote a predicted result to fact.

## Ownership and related work

Primary implementation: `src/main.rs` (Tree CLI),
`src/main_command_tree_impl.rs`, `src/tree.rs`, and focused tests.
Use existing separator/lane and stdin policy. A shared traversal helper change
needs its own regression coverage, particularly if exposing previously silent
walk errors. Record any added file in evidence scope.

`main.command.tree.hierarchy-depth` separately plans `--levels` / `--tree-depth`.
This bubble needs no implementation from it and does not revise that contract.
Serialize overlapping source edits. A future combined invocation must have a
documented rule: prefix mode already displays exactly one level; a later conflict
rule belongs to the bubble that first ships both features. Init orientation can
teach the implemented command later. Lang, Watch, and structured trace declarations
remain optional for using the feature.

## Slices

| Slice | Depends on | Gate and acceptance |
| --- | --- | --- |
| `slice-0` | None | Declared `prefixes-red-baseline`: record missing flags, root-wildcard gap, legacy configured tree, fixture inputs and executable identity. This accepts discovery of the gap only. |
| `prefix-inventory` | `slice-0` | Checked `prefix-inventory-acceptance`: root mode, literal-base children, alias, matching boundaries, full segment chains, empty cases, read-only behavior and opted-in schema; focused Rust/CLI fixtures. |
| `counts-and-diagnostics` | `prefix-inventory` | Checked `prefix-counts-and-diagnostics-acceptance`: counts/shares, optional folder groups, collisions, malformed names, separator origins/overrides, configured lanes, stdin and depth; incomplete discovery is visible. |
| `cli-docs-and-tests` | `counts-and-diagnostics` | Checked `prefix-cli-and-julia-acceptance`: standalone Julia suite, exact-ending selection-to-stdin recipe, text/ASCII/piped JSON, help examples, and normal core test routing. |
| `slice-final` | `cli-docs-and-tests` | Checked `prefix-compatibility-regressions` and `prefix-guidance-sync`: legacy Rust/Julia regressions and focused documentation/skill changes verified against the live CLI. |

All new checked gates require executed checks with zero failures/skips. Legacy
tree suites retain their existing known broken-depth assertions; record those
separately without altering them to manufacture a green result. Demo suites run
only when explicitly selected; this core feature introduces no demo requirement.
Tests may be developed across the implementation slices, but no checked slice is
accepted before its declared evidence exists. See the verification plan for cases.

## Predicted final Eventness

A first-time user runs `recur tree --pre --count --show-sep`, sees a compact set of
roots and their file shares/separator origins, and drills into `main`, then
`main.command`, without a recursive file dump. Counts and diagnostics honestly
describe the selected scope. Optional directory detail locates each group without
an individual-file dump. Exact `complete`/`completed` selections can be counted or
fed into the same view. Existing callers remain compatible. If the prediction
cannot be achieved, preserve the failed observation and plan a successor bubble.
