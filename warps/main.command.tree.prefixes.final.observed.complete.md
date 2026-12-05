<!-- recur-trace-v1
defines: main.command.tree.prefixes.final_observation
consumer: main.command.tree.prefixes
consumer: main.command.tree.prefixes.acceptance
consumer: main.command.tree.prefixes.final_prediction
-->
# Condensed prefix inventory: final observed Eventness

date = 2026-12-05
warp.id = main.command.tree.prefixes
observed.state = complete; 5/5 covered; no blocked/conflicting/stale slices
source.branch = recur-lang
source.status = uncommitted implementation and evidence

The predicted feature is implemented. Bare `recur tree`, `--prefixes`, and `--pre`
share their root inventory. Literal-BASE prefix views show immediate children,
full segment chains, unique counts/shares, optional folder groups, and parsing
provenance. Human output offers scoped examples for frequent prefixes. Existing
exact-ending selections compose through stdin. Normal literal-BASE recursive
queries retain their previous output.

Observed verification: 356 Rust tests passed; 60 Julia ordinary assertions passed;
the two pre-existing expected-broken depth assertions remained unchanged. Six
legacy queries were byte-identical against the preserved old executable. The
installed `recur` binary matches the tested candidate. No demo suite was selected.

All four implementation layers have checked gate evidence with 39 named input
files and a 31-assertion retained-observation verifier. The normalized verifier
count is distinct from the underlying runner counts. The original declared
baseline layer remains byte-preserved, so aggregate evidence qualification still
reports declared; inspect individual gates to see checked implementation evidence.
Neither a filename nor this summary substitutes for the live query.

The accepted target changed before implementation acceptance through recorded
planning refinements: folder/chain detail in v2 and user-requested bare-tree
equivalence in v3. Earlier drafts and the initial baseline remain addressable.

Read `warps/main.command.tree.prefixes.verification.md` and the retained raw runs.
Recheck with `recur warp show main.command.tree.prefixes -d . --json` and
`recur warp evidence warps/main.command.tree.prefixes.verification.evidence.json -d . --json`.

Remaining limitations: no new generated-directory exclusions or hostile-writer
isolation; counts are filename observations within the selected scope. Linux and
other platforms were not run locally. Existing hierarchy-depth/init orientation
bubbles remain separate future work. No commit, push, or branch fast-forward was
performed for this request.
