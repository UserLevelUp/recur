<!-- recur-trace-v1
defines: main.release.security_029.project_writes
defines: main.release.security_029.project_writes.init
defines: main.release.security_029.project_writes.checkpoint
defines: main.release.security_029.project_writes.review
consumer: main.release.security_029.project_writes.baseline
consumer: main.release.security_029.project_writes.prediction
-->
# Protect initialization and checkpoint history

1. Exercise core init and analyze against regular files, invalid paths
   and linked destinations. Verify no mutation on rejected inputs.
2. Check configured checkpoint destinations and explicit file selection.
   Preserve existing data, read-only queries and concurrent history.
3. Run compatibility tests on Windows and Ubuntu. Compare the measured
   behavior with the prediction and verify affected prior evidence.

Each slice requires checked test evidence. Scope is limited to the core
initializer and Git checkpoint paths. The checks assume stable filesystem
parents and do not promise an atomic transaction across multiple files.
