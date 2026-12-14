<!-- recur-trace-v1
defines: main.release.security_029.baseline
consumer: main.release.security_029
-->
# Recur 0.2.8 security baseline

Review date 2026-12-14. The base for `a.0.2.9` is
`7552bff295d0d3461b6f1682c76e088fe7090d4e` (0.2.8).
The worktree is separate from ongoing APT work.

## Dependency inventory

cargo-audit 0.23.0 examined 166 locked dependencies with 1,645 RustSec
advisories at [65a1036](https://github.com/RustSec/advisory-db/commit/65a1036c9f9dd0462391d097dc7c0933d33e7e65).
There were six vulnerability advisories and five warnings. These matches
describe dependency versions. Reachability in a specific command requires
separate review.

| Component | Old version | RustSec findings | Class |
| --- | --- | --- | --- |
| crossbeam-epoch | 0.9.18 | 2026-0204 | vulnerability |
| quick-xml | 0.37.5 | 2026-0194, 2026-0195 | vulnerabilities |
| serde_json | 1.0.149 | 2026-0649, 2026-0650, 2026-0659 | vulnerabilities |
| atty | 0.2.14 | 2021-0145, 2024-0375 | unsound, unmaintained |
| unsafe-libyaml | 0.2.11 | 2024-0449 | unmaintained |
| anyhow | 1.0.100 | 2026-0190 | unsound |
| rustix | 1.1.3 | 2026-0486 | unsound |

Look up a row using its RustSec ID, for example
[RUSTSEC-2021-0145](https://rustsec.org/advisories/RUSTSEC-2021-0145.html).
The four direct uses of `atty` query stdout in core Files and Tree.
[Issue 6](https://github.com/UserLevelUp/recur/issues/6) tracks that dependency.

## Published Windows artifacts

These are historical observations linked from the
[0.2.8 Chocolatey scan](https://community.chocolatey.org/packages/recur/0.2.8#virus).
Counts can change. SHA-256 identifies the bytes reviewed.

| Artifact | Observed report | SHA-256 |
| --- | --- | --- |
| Windows MSVC ZIP | [Ikarus, 1/67](https://www.virustotal.com/gui/file/513c0de34e0e1de6ef112726d82c9f795bf73dfff1e5f00cfdfc5f9611f1a126) | `513c0de34e0e1de6ef112726d82c9f795bf73dfff1e5f00cfdfc5f9611f1a126` |
| recur-reveal.exe | [Ikarus, 1/65](https://www.virustotal.com/gui/file/41343011fd7aaaf427d0ca5efb6d468d0ae0728760b9f19693af8e7872a7f0c4) | `41343011fd7aaaf427d0ca5efb6d468d0ae0728760b9f19693af8e7872a7f0c4` |
| recur-watch.exe | [SecureAge, 1/69](https://www.virustotal.com/gui/file/5af911bca917ae98863e9a4a386a2e074dd69fb14abc6c238f572533c3f356bf) | `5af911bca917ae98863e9a4a386a2e074dd69fb14abc6c238f572533c3f356bf` |

The cached release ZIP and both extracted byte streams match these hashes.
The scanner labels were `PUA.HackTool.Rustregion` (Ikarus) and
`Malicious` (SecureAge). The cause is unresolved. No evidence connects
those labels to the RustSec findings or to a particular source line.
