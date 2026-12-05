<!-- recur-trace-v1
defines: main.command.tree.prefixes.refinement
consumer: main.command.tree.prefixes
consumer: main.command.tree.prefixes.segment_chain
consumer: main.command.tree.prefixes.locations
consumer: main.command.tree.prefixes.suffix_selection
-->
# Prefix-view planning refinement v2

date = 2026-12-05
warp.id = main.command.tree.prefixes
status = refined prediction; implementation still pending

The user clarified three questions the condensed view should answer:

1. What is the root prefix and complete segment chain at this point?
2. Which folders contain the selected files, and what separator interpreted each?
3. Can a selection focus on filenames ending in `complete` or `completed`?

The pending contract now includes unambiguous segment arrays and optional
`--show-dirs` folder groups. `--show-sep` reports parsing provenance; `--sep`
selects an override. Default output stays short. Existing exact-ending `files`
queries select the paths for a prefix-view stdin query; no new suffix flag is needed.

The four still-pending implementation slice contract identities advance to v2.
No implementation evidence existed for them. The accepted slice-0 v1 identity,
layer, baseline JSON and initial observation remain byte-preserved. Their claim
is still limited to the missing-feature baseline. Original draft artifacts and
protected-baseline digests are retained in
`warps/main.command.tree.prefixes.observations/refinement-v2.previous-draft.json`.
The earlier planning progress/snapshot remains a historical observation.

Checked existing behavior using an isolated five-file fixture: `**.complete`
matches only `main.task.complete.md`, and `**.completed` matches only
`main.task.completed.md`. Lookalike and nonterminal endings are excluded.
A current dot-separated `warps` query returned 73 files for `**.complete` and
zero for `**.completed`; a JSON-to-path stdin round trip retained all 73.
These are selection observations, not implementation tests for the prefix view.

Next slice remains `prefix-inventory`. Verify live progress and lineage after
the planning refinement. Feature acceptance still requires the declared checked
gates and source-bound evidence.

## Refinement v3: bare tree is the prefix view

The user explicitly requested `recur tree` to list roots exactly like
`recur tree --pre`. This replaces the earlier conditional-BASE constraint for
bare invocation only. Existing literal-BASE recursive queries remain unchanged.
Both root entry points share their full rows/schema; there is no separate
ranked or truncated overview mode. Human output adds examples for up to three
frequent prefixes, preserving the actual query directory. Transient stdin
selections omit filesystem examples that would lose that selection.

The four pending implementation contracts advance to v3; the accepted baseline
remains v1. The previous planning contract/map are archived in
`warps/main.command.tree.prefixes.observations/refinement-v3.previous-draft.json`.
