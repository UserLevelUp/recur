<!-- recur-trace-v1
defines: main.release.security_029
defines: main.release.security_029.dependencies
defines: main.release.security_029.paths
defines: main.release.security_029.automation
consumer: main.release.security_029.baseline
consumer: main.release.security_029.prediction
-->
# Harden Recur before the 0.2.9 release

Review one development branch. Keep the public 0.2.8 packages immutable.
Separate dependency advisories, local filesystem behavior, hosted CI and
antivirus detections. This Warp can finish with unresolved vendor alerts.
It cannot approve or publish a release.

| Ordered slice | Acceptance criteria |
| --- | --- |
| dependencies | Strict RustSec audit rejects the original locked graph, accepts the candidate and reports zero advisories or warnings. No ignored IDs. |
| paths | The Linux release-safe safety suite passes including real link tests. The Windows CLI fixtures pass for piped output and read-only relative status. Record Windows privilege limits separately. |
| automation | Validate the three workflows with actionlint and the audit script with Bash. Check the CI image and release publication paths require the audit. |

Compare the recorded result with the current checkout using
`recur warp show main.release.security-029 --json`. The gate fingerprints
identify the scoped inputs. They do not authenticate the producer or replace
independent review. New findings require a new observation.
