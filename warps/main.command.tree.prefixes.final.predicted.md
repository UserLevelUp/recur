<!-- recur-trace-v1
defines: main.command.tree.prefixes.final_prediction
consumer: main.command.tree.prefixes
consumer: main.command.tree.prefixes.verification
-->
# Prefix-view predicted final Eventness

artifact.type = eventness
warp.id = main.command.tree.prefixes
status = prediction; not an observed completion

A human or LLM asks for bare `recur tree` (the same root view as `--pre`), or
adds `--count --show-sep` and receives a short
root inventory with distinct file counts, shares and effective separator origins.
It is immediately apparent whether the selected files concentrate under `main`
or another prefix. The query names its scope and reports incomplete classification.

The reader drills down with `recur tree main --pre`, then
`recur tree main.command --pre`. Each query shows only the next branches.
Configured dot/underscore lanes compose accurately; explicit separator overrides
are visible. Malformed names produce actionable diagnostics instead of blank rows.
Full segment arrays retain the root prefix and each subsequent segment.
Optional `--show-dirs` reveals folder groups and their counts; `--show-sep` explains
their effective separators. A reader can select files ending in exact `complete`
or `completed` segments with `files`, then summarize their organization via stdin.

The alias, counts, source paths, read-only behavior, presentation and regression
checks pass according to the unchanged accepted contract. Evidence binds those
results to their tested inputs. Existing tree output without the new flags remains
compatible; unrelated demos remain optional.

Future implementation writes a distinct final observed assessment, linking checked
receipts and outstanding findings. Preserve this prediction if the attempt fails;
use the reason to inform a successor rather than editing history to match a result.
