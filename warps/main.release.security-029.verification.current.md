<!-- recur-trace-v1
defines: main.release.security_029.review
consumer: main.release.security_029
consumer: main.release.security_029.baseline
consumer: main.release.security_029.prediction
consumer: main.release.security_029.dependencies
consumer: main.release.security_029.paths
consumer: main.release.security_029.automation
-->
# Security review for the 0.2.9 development branch

Reviewed 2026-12-14 at source revision `9a7f84a`. All three slices met
their local acceptance criteria. **Vendor detections on 0.2.8 remain
unexplained.** See the [baseline](main.release.security-029.initial.current.md)
for hashes, detections and the full advisory inventory. No package was
published or uploaded for rescanning. Release metadata still says 0.2.8.

## What changed

* **Dependencies.** Replaced the four stdout checks with Rust's
  `IsTerminal`. Redirected Tree and Files still emit JSON. Interactive
  output stayed readable in a Windows terminal. Moved YAML to
  `yaml_serde` 0.10.7 and `libyaml-rs` 0.3.0. Updated quick-xml to 0.41.0,
  serde_json to 1.0.157, crossbeam-epoch to 0.9.20, anyhow to 1.0.105
  and the affected rustix to 1.1.6. The declared Rust minimum now matches
  the tested release toolchain, 1.85. The previous 1.70 claim was already
  below requirements of locked crates including indexmap, which requires Rust 1.82.
* **XML.** Flatten joins character references without inserting spaces
  and keeps CDATA literal. Invalid attributes, unsupported entities,
  unclosed elements and nesting beyond 256 levels now fail explicitly.
  The parser bound applies even when the output depth is limited.
* **Watch.** Named watchers and dispatch check status directories and
  replace records atomically. A hard-linked file keeps its original bytes.
  Watch ignores its own staging and status writes. Broken local state
  cannot select a parent for status. Queries preserve project-relative
  paths. The companion checks config paths before reading separator and
  dispatch settings.
* **Reveal.** The selected project config is checked before TOML is read.
  Initialization preserves valid local links and rechecks the target
  before replacement. Packet reads recheck discovered paths and require
  regular files. Parent profiles stay outside a child's explicit inventory.
* **Automation.** CI and Release call the same read-only GitHub Actions
  audit. The Docker and release publication jobs depend on it. The scanner
  archive is SHA-256 pinned. Each run fetches current advisories. Weekly
  checks apply once the workflow is on the default branch. Local tests
  covered the script and workflow structure. Hosted execution is pending.

## Verification

The [gate summary](main.release.security-029.observations/checks-v1.txt)
records the exact acceptance checks. Each evidence manifest identifies the
files it checks. The dirty flag accounts for generated observations and
temporary test fixtures. The application source matched the commit.

| Check | Observed outcome |
| --- | --- |
| RustSec, 1,645 entries | Baseline failed with six vulnerability advisories and five warnings. Candidate passed with zero of either across 164 dependencies and no ignores. |
| Rust 1.85.0, locked, debug | Windows 384 passed, Ubuntu 24.04 WSL 374 passed. Each platform ignored seven doctests. |
| CI release-safe selection | Windows 239 reported passed, Ubuntu 243 passed. The two dedicated Windows CLI tests passed separately. |
| Julia 1.12.7, release-safe, core only | 4,824 passed, 73 marked broken, zero failures. Demo selection was empty. |
| Focused Julia Watch and Reveal | 443 passed across seven suites. |
| Status evidence refresh | 97 passed across five original checks. New receipts extend the original contract and preserve earlier results. |
| Workflow checks | Bash syntax and three actionlint checks passed. Clippy completed with warnings. |

Windows lacked permission to create symlinks. One Windows test returns
early in that case. The Linux gate ran the link assertions. A separate
Windows directory-junction check rejected both a Watch query and Reveal
initialization with no writes to the external target. A live named watcher
reported the test file and settled without emitting its own status updates.

Julia 1.12.0 passed the debug core run but crashed inside LLVM while
compiling the Watch Eventness suite on a later run. The full release-safe
run succeeded with the installed 1.12.7 runtime. A concurrent Cargo rerun
encountered a Windows executable lock while Julia was using Recur. It
passed after Julia exited.

## Recheck before release

Run from the project root with binaries built from the branch.

```text
recur reveal main.release.security-029 -d .
recur warp show main.release.security-029 --json
recur warp merge main.release.security-029 --json
recur trace-id 'main.release.security_029.**' --scope 'main.release.security-029.**' -d warps --declared --unique-defines --json
cargo test --locked
bash scripts/audit_dependencies.sh
```

The script targets Linux x86_64. Use `cargo audit --deny warnings` with
cargo-audit installed on other platforms. Warp queries verify recorded
evidence without rerunning the underlying producers.

Remaining review includes the actual release archives, their hashes,
current scanner results and any vendor responses. Path checks assume a
cooperative filesystem. They cannot rule out simultaneous path swaps or
protect every other companion write. Review the separate core initialization
and checkpoint paths in a future pass. Keep previews and packet contents
local until reviewed. See [SECURITY.md](../SECURITY.md) for reporting.
