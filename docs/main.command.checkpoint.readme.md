# main.command.checkpoint.readme

Workflow overview for checkpointing lane state via `recur-git`.

Purpose:
- capture a repeatable lane snapshot (git + active todo leaves + separator policy)
- optionally append a parallel-lane checkpoint entry

Common usage:
- `recur-git checkpoint --snapshot`
- `recur-git checkpoint --emit-parallel --checkpoint-id ck-<id>`
- `recur-git checkpoint --append-parallel --checkpoint-id ck-<id>`
- `recur-git checkpoint --append-parallel --checkpoint-id ck-<id> -f <path>`
- `powershell -ExecutionPolicy Bypass -File scripts/dogfooding_checkpoint.ps1 -AppendParallelEntry -CheckpointId ck-<id>`

Config behavior:
- If `.recur/config.toml` exists, checkpoint discovery uses configured lanes plus:
  - `[checkpoint].root_pattern`
  - `[status].current_suffix`
- `--append-parallel` writes to `--file` when provided; otherwise it uses `[checkpoint].file` from config.

## Choosing a checkpoint destination

A configured log belongs to the project that owns the selected config.
Use a project-relative path such as `.recur/checkpoints.md` or an absolute path
inside that project. Parent traversal and paths that resolve outside the
project are rejected. A configured link to a local regular file is preserved.
For a log outside the project, explicitly pass `--file` with a regular file path.
Relative CLI paths start at the calling directory. The active config cannot
serve as the checkpoint log. A snapshot never opens a log for writing.

Writers wait up to five seconds for a sibling `.recur-append.lock` file. A
successful append streams the old bytes and new entry into a temporary
file and replaces the destination. Other hard links keep their old bytes.
This requires read and write access to the log, a writable directory, and
temporary space for one copy of the log. Rotate large histories as needed.
If a writer crashes, verify that it and any other writers have stopped
before removing only the abandoned lock named in the timeout message.

Design note:
- `recur` remains pure hierarchy semantics.
- `recur-git` is the extension that runs git/test workflow commands.
