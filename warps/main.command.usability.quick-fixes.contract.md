<!-- recur-trace-v1
defines: main.command.usability.quick_fixes
defines: main.command.usability.quick_fixes.path_pipeline
defines: main.command.usability.quick_fixes.first_use_help
defines: main.command.usability.quick_fixes.git_snapshot
defines: main.command.usability.quick_fixes.settled_slice
consumer: main.command.usability.quick_fixes.baseline
consumer: main.command.tree.prefixes
-->
# Small improvements to everyday Recur commands

Date: 2026-12-05. Status: planned. Source baseline: `7055492` with existing local
skill and Eventness edits. Warp ID: `main.command.usability.quick-fixes`.

## Pipe a file selection into a prefix summary

Add `recur files PATTERN --paths` to print one real path per line. A user can
select files by their ending and ask where they cluster with one command:

```powershell
recur files '**.todo.**' -d docs --paths | recur tree --stdin --pre --count --show-dirs
recur files '**.todo.current' -d docs --paths | recur tree --stdin --pre --count --show-dirs
recur files '**.complete' -d docs --paths | recur tree --stdin --pre --count --show-dirs
```

Run both stages from the same working directory. The first pattern includes
plain `todo` and qualified names such as `todo.current`. The second selects only
the active ending. Use `**.completed` separately when the project uses that spelling.
These are filename queries. Apply the selected lane's separator, including an
explicit `--sep` in both stages when needed. Use `--show-sep` on `tree` to see
how the received filenames were parsed.

- Reuse the existing file selection, filtering and path resolution. Output the
  selected paths in deterministic order, once per path, including under multiple
  separators. Validate each emitted path before writing any of the list. Report
  unsupported UTF-8 or line-breaking/edge-whitespace paths explicitly because
  the existing stdin reader cannot round-trip them. Interior spaces and Unicode
  must work. Empty matches yield empty stdout and the existing `files` no-match
  exit code `1`; a real pipeline test checks each stage's exit code.
- `--paths` overrides automatic JSON on redirected stdout. Reject combinations
  with explicit `--json`, `--count`, `--show-sep`, or `--sep-replace-default`.
  Those modes produce competing output or display names. Color should yield no
  decoration in path mode. Leave default piped JSON and current human output intact.
- Reuse the existing stdin reader. Plain paths belong in this mode, while Recur
  JSON queries continue to serve their documented consumers. No change to the
  tree view or to Eventness vocabulary is needed.

## Teach tree in first-use help

Add bare `recur tree` beside Reveal in root help. Show `recur tree BASE --pre`
for the next level and a known working stdin example using bare tree. Remove the
help example that passes `"**"` as the tree base. This slice changes help and docs.
The pending [hierarchy-depth contract](main.command.tree.hierarchy-depth.contract.md)
owns any separate wildcard runtime guidance and `--levels` behavior.

## Make snapshots explicit about what Git observed

Distinguish a successful clean Git status, a successful dirty status and an
unknown status when Git fails. Legacy snapshot text must still work for known
clean and dirty cases. Outside a Git repository print `git.worktree: unknown`.
Add `recur-git checkpoint --snapshot --json` with a versioned JSON object for
Git state, active lane files, separators and test receipt references. Represent
unknown values explicitly and counts as numbers. Keep collection read-only;
JSON applies to snapshot-only invocation so stdout remains one document. Keep
the existing actions and their output for callers that omit `--json`.

## Make settled Warp output quieter

When all required slices are covered and the map names a real slice that is no
longer current, emit no readiness warning. Keep the projected `current_slice`
null and preserve the saved map bytes. Continue warning for an invalid slice ID
and for a valid but unready selection in an incomplete Warp. Reuse the existing
projection and evidence rules.

## Slice and test plan

| Slice | Depends on | Expected test work and evidence gate |
| --- | --- | --- |
| `slice-0` | — | Declared `quick-fixes-baseline`. Record present behavior and the successful plain-path control in isolated fixtures. |
| `file-path-pipe` | `slice-0` | Checked `path-pipeline`. Extend the existing Julia real-process pipe harness and Rust filename/CLI fixtures. Compare bare `todo`, active `todo.current`, `complete` and `completed`; inspect per-prefix counts and per-folder distribution. Cover an empty selection, malformed options, a folder containing a space, Unicode, and multiple separators with deduplication. Check both pipeline exits and unchanged legacy JSON. |
| `first-use-help` | `file-path-pipe` | Checked `help-orientation`. Use the existing help integration tests for root and tree help. Execute the published stdin example against a small fixture. Review the docs and the pipeline example together. |
| `git-snapshot` | `slice-0` | Checked `snapshot-git-observation`. Reuse the temporary fixture in `julia-tests/main.recur-git.checkpoint.lanes.test.jl`. Add a non-repository directory and a local Git repo with clean and untracked states. Compare text and JSON fields, verify no writes, and exercise a missing HEAD separately from failed status. |
| `settled-warp` | `slice-0` | Checked `settled-warp-projection`. Copy the existing complete and partial Warp fixtures, changing only `current_slice`. Compare valid settled, invalid settled, valid pending-but-unready, and ready cases. Check old counts, slice states and map bytes. |
| `slice-final` | All four implementation slices | Checked `quick-fixes-regressions`. Run the affected Rust and core Julia suites plus the new tests. Verify the executable help and read-only workflows, then bind current test results to the named sources and fixtures. |

The test layout already exists. The pipeline needs the most care because it
composes real processes and handles several output modes. The help and Warp
checks have tiny fixtures, and the Git checks need only local temporary folders
and Git itself. No model, provider, daemon, or demo suite is required.

Start with `file-path-pipe`. The snapshot and Warp fixes can be implemented
independently once the baseline is accepted. Existing evidence layers, tree
contracts and historical test expectations remain intact. The live Warp
projection owns acceptance; baseline observations only demonstrate the issues.
