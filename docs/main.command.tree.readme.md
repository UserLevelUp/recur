# main.command.tree.readme

Command overview for `tree`.

## Compare layers of recorded work

`recur tree --marker todo --count` groups files marked `todo` by root prefix. Drill into a subject with `recur tree CreateWizard3.Tab --marker todo -d docs`. A marker selects the ending before the extension. The `todo` in `main.todo.notes.md` is an interior segment.

To combine two layers from the same revision, run these commands from a project containing both markers under `main`.

```powershell
$todo = recur tree main --marker todo --json | Out-String
$complete = recur tree main --marker complete --json | Out-String
@($todo, $complete) | recur merge --stdin --base main --sep . --sep . --json
```

To see change over time, keep the two inputs and the revision for each capture. Compare the paths in each marker layer across revisions. With two checkouts, you can also compare the slices covered by their Warp receipts. In PowerShell, set `$olderRoot` and `$newerRoot` to the checkout directories, then run the same projection in both.

```powershell
$warp = 'main.command.status.orientation'
$before = recur warp merge $warp -d $olderRoot --json | ConvertFrom-Json
$after  = recur warp merge $warp -d $newerRoot --json | ConvertFrom-Json
Compare-Object -ReferenceObject @($before.covered) -DifferenceObject @($after.covered)
```

`=>` identifies slices covered only in the newer checkout. Inspect `$after.gate_evidence` for their gates and receipt references. In the status Warp, the design checkpoint `6c881c9` covered the baseline slice, and the implemented Warp covered all five.

## Condensed prefix inventory

```powershell
recur tree
recur tree --pre --count --show-sep -d docs
recur tree main --prefixes --count
recur tree main.command --pre --show-dirs --show-sep
git ls-files | recur tree --pre --stdin --count
```

Bare `recur tree` is exactly equivalent to `recur tree --pre`: it lists all root
prefixes. `--prefixes` (visible alias `--pre`) lists one level at a time. Provide
a literal BASE with the flag to list its immediate children. Human output also
suggests full-tree and next-prefix commands for up to three most frequent roots
or children, using the actual query directory. These examples do not truncate
the prefix inventory. With selected stdin input, no fresh filesystem examples
are emitted because they would lose that selection.
There is no required project prefix: `main`, `graph`, or any other name can be
a root. Wildcard BASE values are rejected only in this mode; omit BASE for roots.
`--depth` controls filesystem traversal, not the displayed hierarchy level.

`--count` shows distinct selected-file counts and shares. A root row includes
files at that root and below it. When drilling down, exact-base files are counted
separately; child shares use all valid scoped files, including exact-base files.
Different extensions/locations count separately, repeated stdin paths do not.
Multiple explicit separators can produce overlapping rows; the report says when
their shares can sum above 100%. Counts express naming concentration, not accepted
work or test success.

`--show-dirs` adds grouped actual parent folders and counts, without listing every
file. It requires prefix mode (omit BASE or add `--pre`). `--show-sep` reports effective separators and their
origins: a configured lane/config path, explicit CLI setting, or dot default.
`--sep` changes parsing; `--sep-replace-default` changes display. Root queries merge
configured lanes; a prefix can be shared by dot-named docs and underscore-named
source. BASE uses the first explicit separator, or dots when authored with dots;
otherwise it uses the selected directory's configured separator/default.

JSON/piped output uses the opt-in `recur-tree-prefixes-v1` schema. It includes
`base_segments`, per-row full `segments` (including the root prefix), `prefix`,
`file_count`, `share_percent`, `has_children`, and separator origins. The segment
array preserves identity when an authored segment contains the display separator.
`locations` appears only with `--show-dirs`. `counts` exposes `valid_files`,
`base_files`, and `invalid_files`. `coverage.complete` and `diagnostics` expose
empty segments, unavailable/out-of-root inputs and traversal failures. Partial
inventories exit 0 with explicit incomplete coverage; invalid input/config exits 2.
Empty directories and missing literal bases return an empty inventory, exit 0.

Selection remains read-only and does not introduce cache/build exclusions.
Like legacy tree discovery, it skips hidden filenames but visits hidden directories;
a root inventory can therefore include `.recur/config.toml` and retained outputs.
Use `-d` or selected stdin paths to choose the area you mean. Directory-depth
limits also apply to prefix stdin paths relative to the selected root. Paths must
remain within that root; aliases to the same canonical file path count once.

To count exact final hierarchy segments before the final extension, or see
where matching files cluster:

```powershell
recur files '**.complete' -d docs --sep . --count
recur files '**.complete' -d docs --sep . --paths |
    recur tree --pre --stdin --sep . --count --show-dirs --show-sep
recur files '**.todo.**' -d docs --sep . --paths |
    recur tree --pre --stdin --sep . --count --show-dirs
```

Run both stages at the project root so returned `docs/...` paths resolve once.
`complete` and `completed` are separate literals. `incomplete` and
`task.complete.notes.md` do not match the exact `**.complete` ending. For mixed
lanes, select with each lane's separator (e.g. `**_completed` under underscore
source) before unioning. These are filename queries; configured Eventness
completion vocabulary is separately inspected with `recur warp config`.

defines: main.command.tree.prefixes.documentation
consumer: main.command.tree.prefixes

## Recursive trees

`tree` accepts either a literal hierarchy base or a full wildcard pattern. When
the query has a literal prefix before its first wildcard, that prefix anchors
the rendered tree. For example, this renders every `current` state under
`main`, including a leaf that ends at `current`:

```powershell
recur tree "main.**.current.**" -d docs/
```

Use `**` as a complete hierarchy segment for zero or more segments. `****` is
only a wildcard within one segment and is not a recursive hierarchy operator.

## Configured directory lanes

After `recur init` records directory separator mappings in `.recur/config.toml`,
`recur tree main` from the project root interprets each file using its most
specific configured directory mapping. For example, underscore-named source
`src/main_command_watch_impl.rs` and dot-named documentation
`docs/main.command.watch.readme.md` appear together under `main.command.watch`.
JSON paths retain the actual filenames, not normalized synthetic source paths.

The nearest config to `-d` applies throughout the query; descendant configs
are not merged. Unmapped directories default to dots. Subdirectory and stdin
queries use the same per-file lane policy. Malformed configuration fails
explicitly rather than silently dropping a lane.

An explicit `--sep` overrides automatic lane selection and retains the existing
single/multi-separator behavior. Without configuration, the default remains
the dot separator. `--show-sep` marks configured origins in text output;
`--sep-replace-default` selects the display separator without renaming files.
Queries never initialize or update configuration.

defines: recur.tree.configured-lanes.root root queries honor descendant lane separator mappings
consumes: recur.separator.lane-policy nearest configuration and most specific directory mapping
produces: recur.tree.configured-lanes.acceptance tests/tree_configured_lanes.rs
