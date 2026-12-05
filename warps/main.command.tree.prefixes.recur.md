<!-- recur-trace-v1
defines: main.command.tree.prefixes.orientation
consumer: main.command.tree.prefixes
consumer: main.command.tree.prefixes.baseline
consumer: main.command.tree.prefixes.verification
consumer: main.command.tree.prefixes.final_prediction
consumer: main.command.tree.prefixes.refinement
-->
# Condensed tree prefix discovery

artifact.type = warp
warp.id = main.command.tree.prefixes
warp.uuid = 01a24716-fc10-76d7-b4ad-db88c226bb63
warp.map = warps/main.command.tree.prefixes.warp-map.json
status = implementation observed; query live checked gates for acceptance
goals.now = See filename roots, their concentration, and effective separator provenance; drill down one level at a time.
pull.first = read warps/main.command.tree.prefixes.contract.md
pull.then = read warps/main.command.tree.prefixes.initial.current.md; read warps/main.command.tree.prefixes.verification.plan.md
verify = recur warp show main.command.tree.prefixes -d . --json
ready.state = Implementation gates require checked results; baseline acceptance only establishes the feature gap.

Bare `recur tree` is the root prefix view, exactly like `--prefixes` / `--pre`. No BASE lists root
segments; a literal BASE lists immediate children. `--count` summarizes file
concentration, while `--show-sep` explains configured/explicit parsing origins.
Full segment chains include the root prefix. Optional `--show-dirs` shows matching
folder groups/counts. Ending-based selections use existing `files` patterns and
stdin composition; `complete` and `completed` remain separate literal spellings.
These commands are implemented in the tested local and installed binary.

Planning refinements v2/v3 advance only pending implementation slice contracts.
Read `warps/main.command.tree.prefixes.refinement.current.md` for scope and retained
history. The accepted v1 baseline layer and its observation remain unchanged.

Use trace ID `main.command.tree.prefixes` to find the domain, then inspect
`main.command.tree.prefixes.baseline`, `.verification`, and `.final_prediction`.
Use explicit `-d .` at the project root so the map's `evidence_root = '..'`
can resolve. Snapshot with `recur-git checkpoint --snapshot` before handoff.
