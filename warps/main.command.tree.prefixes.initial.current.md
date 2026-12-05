<!-- recur-trace-v1
defines: main.command.tree.prefixes.baseline
consumer: main.command.tree.prefixes
-->
# Prefix-view initial Eventness

artifact.type = eventness
warp.id = main.command.tree.prefixes
date = 2026-12-05
source.baseline = 340c00a
status = feature absent; missing-feature baseline observed

The user wants a short list showing how filenames start, which naming prefix
dominates a selected area, and the separator/configuration on which that grouping
is based. Full recursive trees obscure this first orientation step.

Current `tree --help` requires BASE and exposes none of `--prefixes`, `--pre`, or
the separately planned `--levels`. On the current local binary, `tree '**' -d docs
--json` returns an empty `**` node, exit 0. It is not an inventory of project roots.
Existing `tree main --json` plus PowerShell can list immediate children; that
workaround builds the full tree first and can display empty test-fixture segments.

Observed docs-only inventory from the prior orientation: 408 files, 373 starting
with dot-separated `main` (about 91%). That is a scoped observation, not a global
majority claim or a promised future count. Whole-project selection includes
fixtures, outputs and other standalone stems. Configured source lanes can use
underscores while docs uses dots; no universal separator should be inferred.

The new map was created through `recur-warp create` preview and confirmed creation.
Its unpublished starter slices were expanded into the attached five-slice contract
before any layer was accepted. Existing tree/init Warp contracts and their receipts
are untouched. This bubble is an independent opt-in condensed view.

Seven scoped observation checks confirmed missing canonical/alias flags, missing
help, the empty wildcard root, expected legacy branches, the empty-segment artifact,
and read-only fixture behavior. These checks establish the gap; no feature tests
were run and no implementation was accepted. The retained local executable digest
and reconstructable fixture are recorded, without claiming the build matches HEAD.

Baseline observations are stored in
`warps/main.command.tree.prefixes.observations/baseline.json`. Re-query Warp progress
for current acceptance; this filename is not proof of implementation.

Next: implement `prefix-inventory` using the contract and verification plan. Lang and Watch are
optional; no artificial dependency or new grammar is needed to express this work.
