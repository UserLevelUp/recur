# main.command.files.readme

Command overview for `files`.

Use `recur files --marker todo -d docs` to list paths whose hierarchical filename ends in the Eventness marker `todo` before the extension. Add a pattern such as `'CreateWizard3.Tab.**'` to narrow the subject. `--count` counts matching paths, and `--paths` emits one original path per line for another command. Marker spelling is exact. A configured compound marker such as `needs_open` can be selected as one ending.

Use `--paths` to output one selected file path per line, including when stdout
is piped. From the same working directory, feed those paths to a prefix view:

```powershell
recur files '**.todo.**' -d docs --paths | recur tree --stdin --pre --count --show-dirs
recur files '**.todo.current' -d docs --paths | recur tree --stdin --pre --count --show-dirs
recur files '**.complete' -d docs --paths | recur tree --stdin --pre --count --show-dirs
```

The first example selects the TODO family, including plain TODO files and
qualified names such as `todo.current`. The second selects the exact active
ending. Select `**.completed` separately when that spelling is relevant.
Use compatible separator rules for both stages. Folder counts reflect selected
filenames. When passing paths returned with `-d docs`, keep the consumer at the
same working directory so `docs/...` resolves once.

`--paths` sorts and deduplicates the original paths, ignores color, and reports
paths that cannot round-trip as UTF-8 lines. It conflicts with `--json`, `--count`,
`--show-sep` and `--sep-replace-default`. Put `--show-sep` on `tree` for provenance.
An empty selection has empty stdout and exit status `1`. Without `--paths`, piped
output continues to use the existing JSON format.
