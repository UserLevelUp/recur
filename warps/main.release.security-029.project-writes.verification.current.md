<!-- recur-trace-v1
defines: main.release.security_029.project_writes.outcome
consumer: main.release.security_029.project_writes.review
consumer: main.release.security_029.project_writes.prediction
consumer: main.release.security_029.review
-->
# Initialization and checkpoint review

On 2026-12-14, source `8d47250` met the three local criteria for
`main.release.security-029.project-writes`. This work builds on the
security PR at `615693f` on a separate branch.

## Observations

* Core init and Reveal share a staged config writer. Init validates both
  destinations before changing either. Initialization preserves existing
  checkpoint history, even under `--force`. Analysis is read-only.
* Configured logs must resolve within the project. An explicit `--file`
  can select an external regular log. Neither form may overwrite the active
  config. Configured local log links are preserved.
* The first Windows implementation locked the log being replaced, and
  Windows refused the replacement. A sibling lock now serializes writers.
  The concurrent test preserved five entries, the non-UTF-8 history and
  the untouched hard-link alias. A Linux test originally assumed comment
  position after TOML editing. It now checks the actual settings and
  registration table.

## Checks

| Selection | Windows | Ubuntu 24.04 WSL |
| --- | --- | --- |
| Rust 1.85 locked | 391 passed, 7 ignored doctests | 385 passed, 7 ignored doctests |
| Release-safe CI selection | 246 reported passed | 254 passed |
| Init CLI cases | 3 passed | 5 passed |
| Checkpoint CLI cases | 4 passed | 6 passed |

Selections overlap. Unix includes real symlinks. The existing Windows Watch
link test can return early without symbolic link privileges. The Julia
1.12.7 core run on the first release-safe build had 4,824 passes and 73
marked broken. The final build passed 151 focused Julia assertions for
init, snapshot behavior and Reveal. The separate Status reruns passed
97 assertions. No optional demos were selected.

The Status review accumulated more than 128 distinct inputs. Only its
map opts into 192 files. The global default, byte ceilings, acceptance
rules and old observations are unchanged. Rechecking the revised map
passed all 20 guidance assertions. Earlier security and Status evidence
has new same-contract receipts. The [check summary](main.release.security-029.project-writes.observations/checks-v1.txt)
and manifests bind the tested inputs.

## Remaining limits

The checks assume stable filesystem parents. Each append copies the full
log and needs spare disk space. An interrupted writer can leave a lock.
See [checkpoint handling](../docs/main.command.checkpoint.readme.md) before
recovering. There is no transaction spanning config and checkpoint creation.
Hosted PR checks cover the base branch, while this follow-up was tested locally.

## Linux packaging observation

The existing 0.2.8 amd64 download has SHA-256
`8801e5f147fc5e5e357fc67299833fdb0fd9b3d78146e599ba1ebc86efa0576b`.
Offline Docker runs installed the local file on Ubuntu 24.04, Ubuntu 26.04
and Debian 13, checked all eight help commands, tested Tree, Status and Files,
then purged the package. Ubuntu 22.04 and Debian 12 rejected the libc6
requirement. Four binaries reference GLIBC_2.39. A future packaging Warp
can build against an older compatible runtime and repeat those tests.
These observations cover the released file only. No repository publication,
signing changes or host APT changes were performed.
