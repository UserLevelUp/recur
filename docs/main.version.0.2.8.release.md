# Recur 0.2.8

Open a project directory and try these commands before configuring anything.

```text
recur tree
recur status
recur reveal
```

- **Find a starting point.** `recur tree` lists filename prefixes. Add `--count --show-dirs --show-sep` to see where each naming pattern is used.
- **Find work to review.** `recur status` groups recorded filenames by subject and lifecycle marker. Use `recur files "**" --marker todo --paths` to list pending paths. A marker describes a filename. Check the underlying evidence for test results.
- **Follow a topic.** `recur trace-id "main.**"` finds matching paths. Substitute your own prefix and add `--scope "**" --list-ids` for an inventory. `recur reveal` lists project guidance where available.
- **Review a workflow.** `recur warp` lists remaining work. Inspect recorded watcher activity with `recur watch` and review language fragments with `recur lang`.

The package contains the core `recur` command and seven optional workflow companions. For example, `recur trace-id` runs a query and `recur-trace-id init --dry-run` previews project preferences.

Watches started with `recur-watch --id` now ignore runtime records under `.recur/watch/recur-watch.*.status.current.md` to prevent feedback loops. Use `recur watch` to read those records or omit `--id` to observe their changes without writing a status record.

## Installation

- **Windows x64** — Extract the Windows ZIP into a directory on your PATH. Once the community package is approved, use `choco install recur --version=0.2.8` for a new installation or `choco upgrade recur --version=0.2.8` for an existing Chocolatey install.
- **Ubuntu 24.04 amd64** — Download the Debian package and run `sudo apt install ./recur_0.2.8-1_amd64.deb` from the download directory. The Linux x86-64 GNU tarball is also available for manual installation.

Compare your download with `SHA256SUMS` and confirm `recur --version` prints `recur 0.2.8`.
